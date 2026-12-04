//! Vẽ hình nến minh hoạ (SVG) từ khối ```nen — chỉ dùng cho trang web, không lưu ảnh.
//!
//! Cú pháp, mỗi dòng một lệnh:
//! - `ten: Tiêu đề hình`                  chú thích dưới hình
//! - `mở cao thấp đóng`                   một cây nến, vd. `100 108 97 105`
//! - `mở cao thấp đóng khốilượng`         thêm số thứ 5 là khối lượng: hiện dải cột khối lượng dưới biểu đồ
//! - `mở cao thấp đóng | nhãn`            nến được tô nổi, kèm nhãn (tự đặt trên hoặc dưới nến;
//!                                        `| ^nhãn` buộc đặt trên, `| _nhãn` buộc đặt dưới)
//! - `-`                                  một chỗ trống giữa các nến
//! - `ngang giá nhãn`                     đường ngang nét đứt, vd. `ngang 98 Hỗ trợ`
//! - `vung giá1 giá2 nhãn`                vùng giá tô nhạt (cả chiều ngang)
//! - `vung giá1 giá2 nhãn @3-8`           vùng giá chỉ từ cây nến thứ 3 tới thứ 8, nhãn đặt dưới vùng
//! - `pha 3-8 nhãn`                       dải dọc đánh dấu một pha / giai đoạn từ cây nến 3 tới 8, nhãn ở mép trên
//! - `tb 20 [nhãn]`, `tbm 20 [nhãn]`       đường trung bình cộng / trung bình mũ 20 phiên của giá đóng cửa, vẽ đè lên giá
//! - `rsi 14`                             RSI 14 phiên (cách tính của Wilder) ở khung dưới, có mức 70 và 30; thay cho khối lượng
//! - `bb 20 2`                            dải Bollinger: trung bình cộng 20 phiên ± 2 độ lệch chuẩn của giá đóng cửa
//! - `giai-phau`                          ghi tên các phần (thân, bóng, giá mở/đóng/cao/thấp) cho nến đầu tiên
//!
//! Hình nhiều nến (trên 22 chỗ) tự thu hẹp nến và cao hơn, để khi thu nhỏ cho vừa trang vẫn đọc được.
//!
//! Giá là số thường (`57300`, `97.5`); hiển thị theo kiểu Việt Nam (`57.300`, `97,5`).

use crate::text::escape_html;

#[derive(Debug, Clone, PartialEq)]
struct Candle {
    o: f64,
    h: f64,
    l: f64,
    c: f64,
    /// Khối lượng (số thứ 5, tuỳ chọn) — vẽ thành cột dưới biểu đồ giá.
    v: Option<f64>,
    label: Option<String>,
    /// `Some(true)`: buộc đặt nhãn trên nến; `Some(false)`: buộc đặt dưới; `None`: tự chọn.
    above: Option<bool>,
}

/// Dải dọc đánh dấu một pha / giai đoạn, từ cây nến thứ i tới thứ j (đếm từ 1).
#[derive(Debug)]
struct Phase {
    span: (usize, usize),
    label: String,
}

#[derive(Debug)]
struct Zone {
    lo: f64,
    hi: f64,
    label: String,
    /// Khoảng cây nến (đếm từ 1), `None` = cả chiều ngang.
    span: Option<(usize, usize)>,
}

#[derive(Debug, Default)]
struct Figure {
    title: Option<String>,
    slots: Vec<Option<Candle>>,
    lines: Vec<(f64, String)>,
    zones: Vec<Zone>,
    phases: Vec<Phase>,
    /// Đường trung bình vẽ đè lên giá: (số phiên, có phải trung bình mũ không, nhãn).
    mas: Vec<(usize, bool, String)>,
    /// RSI tính từ giá đóng cửa, vẽ ở khung dưới (thay cho khối lượng).
    rsi: Option<usize>,
    /// Dải Bollinger: (số phiên, số lần độ lệch chuẩn).
    bb: Option<(usize, f64)>,
    anatomy: bool,
}

/// Trung bình cộng (`ema = false`) hoặc trung bình mũ của giá đóng cửa; chỗ trống làm đứt chuỗi.
fn moving_average(closes: &[Option<f64>], n: usize, ema: bool) -> Vec<Option<f64>> {
    let mut out = vec![None; closes.len()];
    let mut run: Vec<f64> = Vec::new();
    let mut prev: Option<f64> = None;
    for (i, c) in closes.iter().enumerate() {
        let Some(c) = *c else {
            run.clear();
            prev = None;
            continue;
        };
        run.push(c);
        if run.len() < n {
            continue;
        }
        let v = match (ema, prev) {
            (true, Some(p)) => {
                let k = 2.0 / (n as f64 + 1.0);
                c * k + p * (1.0 - k)
            }
            _ => run[run.len() - n..].iter().sum::<f64>() / n as f64,
        };
        prev = Some(v);
        out[i] = Some(v);
    }
    out
}

/// RSI của Wilder: trung bình mức tăng so với trung bình mức giảm của n phiên, làm trơn kiểu Wilder.
fn rsi_series(closes: &[Option<f64>], n: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; closes.len()];
    let (mut last, mut count, mut g, mut l) = (None::<f64>, 0usize, 0.0, 0.0);
    for (i, c) in closes.iter().enumerate() {
        let Some(c) = *c else {
            (last, count, g, l) = (None, 0, 0.0, 0.0);
            continue;
        };
        if let Some(p) = last {
            let (up, down) = ((c - p).max(0.0), (p - c).max(0.0));
            count += 1;
            if count <= n {
                g += up / n as f64;
                l += down / n as f64;
            } else {
                g = (g * (n as f64 - 1.0) + up) / n as f64;
                l = (l * (n as f64 - 1.0) + down) / n as f64;
            }
            if count >= n {
                out[i] = Some(if l == 0.0 { 100.0 } else { 100.0 - 100.0 / (1.0 + g / l) });
            }
        }
        last = Some(c);
    }
    out
}

fn num(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
}

fn parse(src: &str) -> Result<Figure, String> {
    let mut f = Figure::default();
    for (i, raw) in src.lines().enumerate() {
        let line = raw.trim();
        let at = |msg: &str| format!("dòng {}: {msg} (\"{line}\")", i + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(t) = line.strip_prefix("ten:").or_else(|| line.strip_prefix("tên:")) {
            f.title = Some(t.trim().to_string());
            continue;
        }
        if line == "giai-phau" || line == "giải-phẫu" {
            f.anatomy = true;
            continue;
        }
        if line == "-" {
            f.slots.push(None);
            continue;
        }
        let mut words = line.split_whitespace();
        let first = words.next().unwrap_or("");
        if first == "ngang" {
            let p = words.next().and_then(num).ok_or_else(|| at("thiếu giá cho đường ngang"))?;
            f.lines.push((p, words.collect::<Vec<_>>().join(" ")));
            continue;
        }
        if first == "tb" || first == "tbm" {
            let n = words.next().and_then(|w| w.parse::<usize>().ok()).filter(|n| *n >= 2).ok_or_else(|| at("thiếu số phiên của đường trung bình, vd. tb 5"))?;
            let ema = first == "tbm";
            let label = words.collect::<Vec<_>>().join(" ");
            let label = if label.is_empty() { format!("{} {n}", if ema { "Trung bình mũ" } else { "Trung bình" }) } else { label };
            f.mas.push((n, ema, label));
            continue;
        }
        if first == "bb" {
            let n = words.next().and_then(|w| w.parse::<usize>().ok()).filter(|n| *n >= 2).ok_or_else(|| at("thiếu số phiên của dải Bollinger, vd. bb 20 2"))?;
            let k = words.next().and_then(num).filter(|k| *k > 0.0).unwrap_or(2.0);
            f.bb = Some((n, k));
            continue;
        }
        if first == "rsi" {
            let n = words.next().and_then(|w| w.parse::<usize>().ok()).filter(|n| *n >= 2).ok_or_else(|| at("thiếu số phiên của RSI, vd. rsi 9"))?;
            f.rsi = Some(n);
            continue;
        }
        if first == "pha" {
            let r = words.next().map(|w| w.trim_start_matches('@')).ok_or_else(|| at("thiếu khoảng nến, vd. pha 3-8 Pha A"))?;
            let (i, j) = r.split_once('-').unwrap_or((r, r));
            let (i, j) = match (i.parse::<usize>(), j.parse::<usize>()) {
                (Ok(i), Ok(j)) if i > 0 && j >= i => (i, j),
                _ => return Err(at("khoảng nến của pha phải dạng 3-8, đếm từ 1")),
            };
            f.phases.push(Phase { span: (i, j), label: words.collect::<Vec<_>>().join(" ") });
            continue;
        }
        if first == "vung" || first == "vùng" {
            let a = words.next().and_then(num).ok_or_else(|| at("thiếu giá thứ nhất của vùng"))?;
            let b = words.next().and_then(num).ok_or_else(|| at("thiếu giá thứ hai của vùng"))?;
            let mut rest: Vec<&str> = words.collect();
            let span = match rest.last().and_then(|w| w.strip_prefix('@')) {
                Some(r) => {
                    let (i, j) = r.split_once('-').unwrap_or((r, r));
                    let (i, j) = (i.parse::<usize>().map_err(|_| at("khoảng nến phải dạng @3-8"))?, j.parse::<usize>().map_err(|_| at("khoảng nến phải dạng @3-8"))?);
                    if i == 0 || j < i {
                        return Err(at("khoảng nến phải dạng @3-8, đếm từ 1"));
                    }
                    rest.pop();
                    Some((i, j))
                }
                None => None,
            };
            f.zones.push(Zone { lo: a.min(b), hi: a.max(b), label: rest.join(" "), span });
            continue;
        }
        let (nums, label) = match line.split_once('|') {
            Some((n, l)) => (n, Some(l.trim().to_string())),
            None => (line, None),
        };
        let v: Vec<f64> = nums.split_whitespace().map(num).collect::<Option<Vec<_>>>().ok_or_else(|| at("không đọc được số"))?;
        let (o, h, l, c, vol) = match v[..] {
            [o, h, l, c] => (o, h, l, c, None),
            [o, h, l, c, k] if k >= 0.0 => (o, h, l, c, Some(k)),
            _ => return Err(at("một cây nến cần 4 số: mở cao thấp đóng (thêm số thứ 5 không âm là khối lượng)")),
        };
        if h < o.max(c) || l > o.min(c) || h < l {
            return Err(at("giá cao nhất phải ≥ giá mở và đóng, giá thấp nhất phải ≤ giá mở và đóng"));
        }
        let (label, above) = match label {
            Some(l) if l.starts_with('^') => (Some(l[1..].trim().to_string()), Some(true)),
            Some(l) if l.starts_with('_') => (Some(l[1..].trim().to_string()), Some(false)),
            other => (other, None),
        };
        f.slots.push(Some(Candle { o, h, l, c, v: vol, label: label.filter(|s| !s.is_empty()), above }));
    }
    if f.slots.iter().all(|s| s.is_none()) {
        return Err("khối nến không có cây nến nào".into());
    }
    Ok(f)
}

/// Hiển thị giá kiểu Việt Nam: 57300 → "57.300", 97.5 → "97,5".
pub fn fmt_price(v: f64) -> String {
    let neg = v < 0.0;
    let v = v.abs();
    let int = v.trunc() as u64;
    let frac = ((v - v.trunc()) * 100.0).round() as u64;
    let digits = int.to_string();
    let mut grouped = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    let mut s = if neg { format!("-{grouped}") } else { grouped };
    if frac > 0 {
        let f = format!("{frac:02}");
        s.push(',');
        s.push_str(f.trim_end_matches('0'));
    }
    s
}

/// Độ rộng ước tính (px) của chữ cỡ 11.
fn text_w(s: &str) -> f64 {
    s.chars().count() as f64 * 6.2
}

/// Vẽ khối ```nen thành `<figure>` chứa SVG. Lỗi cú pháp trả về `Err` để báo cho người viết.
pub fn render(src: &str) -> Result<String, String> {
    let f = parse(src)?;
    // Hình nhiều nến: nến hẹp lại để cả hình không quá rộng, và cao hơn để giữ tỷ lệ khi thu nhỏ vừa trang.
    let n = f.slots.len();
    let long = !f.anatomy && n > 22;
    let slot = if f.anatomy { 64.0 } else if long { (26.0 * 22.0 / n as f64).max(15.0) } else { 26.0 };
    let body_w = if f.anatomy { 30.0 } else if long { (slot * 0.55).round() } else { 13.0 };
    let plot_h = if f.anatomy { 210.0 } else if long { 230.0 } else { 170.0 };
    let (top, bottom) = (if f.phases.is_empty() { 24.0 } else { 50.0 }, 26.0);

    let candles: Vec<&Candle> = f.slots.iter().flatten().collect();
    let mut hi = candles.iter().map(|c| c.h).fold(f64::MIN, f64::max);
    let mut lo = candles.iter().map(|c| c.l).fold(f64::MAX, f64::min);
    for (p, _) in &f.lines {
        hi = hi.max(*p);
        lo = lo.min(*p);
    }
    for z in &f.zones {
        hi = hi.max(z.hi);
        lo = lo.min(z.lo);
    }
    // Đường trung bình và RSI tính từ giá đóng cửa (chỗ trống làm đứt chuỗi).
    let closes: Vec<Option<f64>> = f.slots.iter().map(|s| s.as_ref().map(|c| c.c)).collect();
    let ma_series: Vec<Vec<Option<f64>>> = f.mas.iter().map(|(n, ema, _)| moving_average(&closes, *n, *ema)).collect();
    for v in ma_series.iter().flatten().flatten() {
        hi = hi.max(*v);
        lo = lo.min(*v);
    }
    // Dải Bollinger: trung bình cộng n phiên ± k độ lệch chuẩn của cùng n giá đóng cửa.
    let bands: Option<(Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>)> = f.bb.map(|(n, k)| {
        let mid = moving_average(&closes, n, false);
        let sd: Vec<Option<f64>> = (0..closes.len())
            .map(|i| {
                let m = mid[i]?;
                let w: Vec<f64> = closes[i + 1 - n..=i].iter().map(|c| c.unwrap_or(m)).collect();
                Some((w.iter().map(|c| (c - m).powi(2)).sum::<f64>() / n as f64).sqrt())
            })
            .collect();
        let up = mid.iter().zip(&sd).map(|(m, s)| Some((*m)? + k * (*s)?)).collect();
        let dn = mid.iter().zip(&sd).map(|(m, s)| Some((*m)? - k * (*s)?)).collect();
        (mid, up, dn)
    });
    if let Some((_, up, dn)) = &bands {
        for v in up.iter().chain(dn).flatten() {
            hi = hi.max(*v);
            lo = lo.min(*v);
        }
    }
    let bb_label = f.bb.map(|(n, k)| format!("Bollinger {n}, {}", fmt_price(k)));
    let rsi = f.rsi.filter(|_| !f.anatomy).map(|n| rsi_series(&closes, n));
    let pad = if hi > lo { (hi - lo) * 0.06 } else { 1.0 };
    let (hi, lo) = (hi + pad, lo - pad);

    let side_labels: Vec<String> = f
        .lines
        .iter()
        .map(|(p, t)| format!("{t} {}", fmt_price(*p)))
        .chain(f.zones.iter().filter(|z| z.span.is_none()).map(|z| z.label.clone()))
        .chain(f.mas.iter().map(|(_, _, t)| t.clone()))
        .chain(bb_label.clone())
        .collect();
    // Khung dưới: RSI (nếu có lệnh `rsi`), không thì khối lượng khi có nến ghi số thứ 5.
    let vmax = candles.iter().filter_map(|c| c.v).fold(0.0, f64::max);
    let vol_h = if f.anatomy { 0.0 } else if rsi.is_some() { 90.0 } else if vmax > 0.0 { 48.0 } else { 0.0 };
    let vol_base = top + plot_h + bottom + vol_h;
    let panel_name = match f.rsi {
        Some(n) if rsi.is_some() => format!("RSI {n}"),
        _ => "Khối lượng".to_string(),
    };
    let right = if f.anatomy { 150.0 } else { 10.0 + side_labels.iter().map(|s| text_w(s)).fold(if vol_h > 0.0 { text_w(&panel_name) } else { 0.0 }, f64::max) };
    let left = if f.anatomy { 78.0 } else { 10.0 };
    let plot_w = (f.slots.len() as f64 * slot).max(if f.anatomy { slot } else { 120.0 });
    let width = left + plot_w + right;
    let height = top + plot_h + bottom + if vol_h > 0.0 { vol_h + 6.0 } else { 0.0 };
    let band_bottom = if vol_h > 0.0 { vol_base } else { top + plot_h };
    let y = |p: f64| top + (hi - p) / (hi - lo) * plot_h;
    let x0 = left + (plot_w - f.slots.len() as f64 * slot) / 2.0;
    let cx = |i: usize| x0 + slot * (i as f64 + 0.5);

    let mut svg = String::new();
    // Dải pha (phía sau cùng): tô xen kẽ, vạch ranh giới nét đứt, nhãn ở mép trên.
    for (k, p) in f.phases.iter().enumerate() {
        let (i, j) = (p.span.0.min(n), p.span.1.min(n));
        let (px, pw) = (x0 + slot * (i - 1) as f64, slot * (j + 1 - i) as f64);
        if k % 2 == 0 {
            svg += &format!(r#"<rect class="nen-pha" x="{px:.1}" y="{:.1}" width="{pw:.1}" height="{:.1}"/>"#, top - 26.0, band_bottom - top + 26.0);
        }
        for xx in [px, px + pw] {
            svg += &format!(r#"<line class="nen-pha-ranh" x1="{xx:.1}" y1="{:.1}" x2="{xx:.1}" y2="{band_bottom:.1}"/>"#, top - 26.0);
        }
        if !p.label.is_empty() {
            svg += &format!(r#"<text class="nen-pha-chu" x="{:.1}" y="{:.1}" text-anchor="middle">{}</text>"#, px + pw / 2.0, top - 14.0, escape_html(&p.label));
        }
    }
    // Vùng giá.
    for z in &f.zones {
        let (zx, zw) = match z.span {
            Some((i, j)) => (x0 + slot * (i - 1) as f64, slot * (j.min(f.slots.len()) + 1 - i.min(j)) as f64),
            None => (left, plot_w),
        };
        svg += &format!(r#"<rect class="nen-vung" x="{zx:.1}" y="{:.1}" width="{zw:.1}" height="{:.1}"/>"#, y(z.hi), (y(z.lo) - y(z.hi)).max(1.0));
        if !z.label.is_empty() {
            let t = escape_html(&z.label);
            svg += &match z.span {
                Some(_) => format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}" text-anchor="middle">{t}</text>"#, zx + zw / 2.0, y(z.lo) + 14.0),
                None => format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">{t}</text>"#, left + plot_w + 6.0, (y(z.lo) + y(z.hi)) / 2.0 + 4.0),
            };
        }
    }
    // Nền tô nổi cho nến có nhãn.
    for (i, s) in f.slots.iter().enumerate() {
        if let Some(c) = s.as_ref().filter(|c| c.label.is_some() && !f.anatomy) {
            svg += &format!(r#"<rect class="nen-noi" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="4"/>"#, cx(i) - slot / 2.0 + 1.0, y(c.h) - 5.0, slot - 2.0, y(c.l) - y(c.h) + 10.0);
        }
    }
    // Đường ngang.
    for (p, t) in &f.lines {
        let yy = y(*p);
        svg += &format!(r#"<line class="nen-ngang" x1="{left:.1}" y1="{yy:.1}" x2="{:.1}" y2="{yy:.1}"/>"#, left + plot_w);
        svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">{} <tspan class="nen-gia">{}</tspan></text>"#, left + plot_w + 6.0, yy + 4.0, escape_html(t), fmt_price(*p));
    }
    // Đường trung bình: đường liền đè lên giá, nhãn ở mép phải ngang điểm cuối.
    for (k, ((_, _, label), series)) in f.mas.iter().zip(&ma_series).enumerate() {
        let class = if k == 0 { "nen-tb" } else { "nen-tb nen-tb2" };
        svg += &polyline(series.iter().enumerate().map(|(i, v)| v.map(|v| (cx(i), y(v)))), class);
        if let Some(last) = series.iter().rev().flatten().next() {
            svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">{}</text>"#, left + plot_w + 6.0, y(*last) + 4.0, escape_html(label));
        }
    }
    // Dải Bollinger: đường giữa nét đứt, hai dải liền; nhãn ở mép phải ngang dải trên.
    if let (Some((mid, up, dn)), Some(label)) = (&bands, &bb_label) {
        for (series, class) in [(mid, "nen-tb nen-tb2"), (up, "nen-bb"), (dn, "nen-bb")] {
            svg += &polyline(series.iter().enumerate().map(|(i, v)| v.map(|v| (cx(i), y(v)))), class);
        }
        if let Some(last) = up.iter().rev().flatten().next() {
            svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">{}</text>"#, left + plot_w + 6.0, y(*last) + 4.0, escape_html(label));
        }
    }
    // RSI: đường RSI trong khung 0–100, hai mức 70 và 30 nét đứt.
    if let (Some(series), true) = (rsi.as_ref(), vol_h > 0.0) {
        let ry = |v: f64| vol_base - v / 100.0 * vol_h;
        svg += &format!(r#"<line class="nen-chi" x1="{left:.1}" y1="{vol_base:.1}" x2="{:.1}" y2="{vol_base:.1}"/>"#, left + plot_w);
        for lv in [70.0, 30.0] {
            svg += &format!(r#"<line class="nen-ngang" x1="{left:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}"/>"#, ry(lv), left + plot_w, ry(lv));
            svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">{lv:.0}</text>"#, left + plot_w + 6.0, ry(lv) + 4.0);
        }
        svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">{}</text>"#, left + plot_w + 6.0, vol_base - vol_h + 10.0, escape_html(&panel_name));
        svg += &polyline(series.iter().enumerate().map(|(i, v)| v.map(|v| (cx(i), ry(v)))), "nen-cb");
    }
    // Khối lượng: đường đáy, chữ "Khối lượng", cột cùng màu nến.
    if vol_h > 0.0 && rsi.is_none() {
        svg += &format!(r#"<line class="nen-chi" x1="{left:.1}" y1="{vol_base:.1}" x2="{:.1}" y2="{vol_base:.1}"/>"#, left + plot_w);
        svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">Khối lượng</text>"#, left + plot_w + 6.0, vol_base - 4.0);
        for (i, s) in f.slots.iter().enumerate() {
            let Some((c, v)) = s.as_ref().and_then(|c| c.v.map(|v| (c, v))) else { continue };
            let kind = if c.c > c.o { "nen-tang" } else if c.c < c.o { "nen-giam" } else { "nen-doji" };
            let bh = (v / vmax * vol_h).max(if v > 0.0 { 1.0 } else { 0.0 });
            svg += &format!(r#"<rect class="nen-kl {kind}" x="{:.1}" y="{:.1}" width="{body_w:.1}" height="{bh:.1}"/>"#, cx(i) - body_w / 2.0, vol_base - bh);
        }
    }
    // Nến.
    for (i, s) in f.slots.iter().enumerate() {
        let Some(c) = s else { continue };
        let kind = if c.c > c.o { "nen-tang" } else if c.c < c.o { "nen-giam" } else { "nen-doji" };
        let x = cx(i);
        svg += &format!(r#"<line class="nen-bong {kind}" x1="{x:.1}" y1="{:.1}" x2="{x:.1}" y2="{:.1}"/>"#, y(c.h), y(c.l));
        let (bt, bb) = (y(c.o.max(c.c)), y(c.o.min(c.c)));
        let bh = (bb - bt).max(2.0);
        svg += &format!(r#"<rect class="nen-than {kind}" x="{:.1}" y="{:.1}" width="{body_w:.1}" height="{bh:.1}"/>"#, x - body_w / 2.0, bt - if bb - bt < 2.0 { 1.0 } else { 0.0 });
        if let Some(t) = c.label.as_ref().filter(|_| !f.anatomy) {
            let below = match c.above {
                Some(a) => !a,
                None => (c.h + c.l) / 2.0 < (hi + lo) / 2.0,
            };
            let ty = if below { y(c.l) + 18.0 } else { y(c.h) - 9.0 };
            let half = text_w(t) / 2.0;
            let (tx, anchor) = if x - half < 2.0 { (x - slot / 2.0 + 2.0, "start") } else if x + half > width - 2.0 { (x + slot / 2.0 - 2.0, "end") } else { (x, "middle") };
            svg += &format!(r#"<text class="nen-nhan" x="{tx:.1}" y="{ty:.1}" text-anchor="{anchor}">{}</text>"#, escape_html(t));
        }
    }
    // Giải phẫu: ghi tên các phần của nến đầu tiên.
    if f.anatomy {
        if let Some((i, c)) = f.slots.iter().enumerate().find_map(|(i, s)| s.as_ref().map(|c| (i, c))) {
            let x = cx(i);
            let up = c.c >= c.o;
            let (top_name, bot_name) = if up { ("Giá đóng cửa", "Giá mở cửa") } else { ("Giá mở cửa", "Giá đóng cửa") };
            let rx = x + body_w / 2.0 + 10.0;
            for (p, name) in [(c.h, "Giá cao nhất"), (c.o.max(c.c), top_name), (c.o.min(c.c), bot_name), (c.l, "Giá thấp nhất")] {
                let yy = y(p);
                svg += &format!(r#"<line class="nen-chi" x1="{:.1}" y1="{yy:.1}" x2="{rx:.1}" y2="{yy:.1}"/>"#, x + 2.0);
                svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}">{name} <tspan class="nen-gia">{}</tspan></text>"#, rx + 4.0, yy + 4.0, fmt_price(p));
            }
            let lx = x - body_w / 2.0 - 12.0;
            let parts = [(c.h, c.o.max(c.c), "Bóng trên"), (c.o.max(c.c), c.o.min(c.c), "Thân"), (c.o.min(c.c), c.l, "Bóng dưới")];
            for (a, b, name) in parts {
                let (ya, yb) = (y(a), y(b));
                if yb - ya < 3.0 {
                    continue;
                }
                svg += &format!(r#"<path class="nen-chi" d="M{:.1} {ya:.1} H{lx:.1} V{yb:.1} H{:.1}"/>"#, lx + 5.0, lx + 5.0);
                svg += &format!(r#"<text class="nen-chu" x="{:.1}" y="{:.1}" text-anchor="end">{name}</text>"#, lx - 4.0, (ya + yb) / 2.0 + 4.0);
            }
        }
    }

    let title = f.title.clone().unwrap_or_else(|| "Hình nến minh hoạ".into());
    let desc = describe(&f);
    Ok(format!(
        r#"<figure class="hinh-nen"><svg viewBox="0 0 {width:.0} {height:.0}" width="{width:.0}" height="{height:.0}" style="--w:{width:.0}px" role="img" aria-label="{}"><title>{}</title>{svg}</svg><figcaption>{}</figcaption></figure>"#,
        escape_html(&format!("{title}. {desc}")),
        escape_html(&title),
        escape_html(&title)
    ))
}

/// Vẽ một đường gấp khúc qua các điểm; `None` làm đứt đường.
fn polyline(points: impl Iterator<Item = Option<(f64, f64)>>, class: &str) -> String {
    let mut out = String::new();
    let mut cur: Vec<String> = Vec::new();
    let flush = |cur: &mut Vec<String>, out: &mut String| {
        if cur.len() >= 2 {
            *out += &format!(r#"<polyline class="{class}" points="{}"/>"#, cur.join(" "));
        }
        cur.clear();
    };
    for p in points {
        match p {
            Some((x, y)) => cur.push(format!("{x:.1},{y:.1}")),
            None => flush(&mut cur, &mut out),
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// Mô tả ngắn bằng chữ cho trình đọc màn hình.
fn describe(f: &Figure) -> String {
    let n = f.slots.iter().flatten().count();
    let marked: Vec<&str> = f.slots.iter().flatten().filter_map(|c| c.label.as_deref()).collect();
    let mut s = format!("{n} cây nến");
    let phases: Vec<&str> = f.phases.iter().map(|p| p.label.as_str()).filter(|l| !l.is_empty()).collect();
    if !phases.is_empty() {
        s += &format!(", chia theo: {}", phases.join(", "));
    }
    for (_, _, label) in &f.mas {
        s += &format!(", đường {label}");
    }
    if let Some(n) = f.rsi {
        s += &format!(", kèm RSI {n}");
    } else if f.slots.iter().flatten().any(|c| c.v.is_some()) {
        s += ", kèm cột khối lượng";
    }
    if !marked.is_empty() {
        s += &format!(", đánh dấu: {}", marked.join(", "));
    }
    for (p, t) in &f.lines {
        s += &format!("; đường {t} ở {}", fmt_price(*p));
    }
    s
}

/// Khung báo lỗi hiện thay cho hình khi khối ```nen viết sai.
pub fn error_box(msg: &str) -> String {
    format!(r#"<p class="callout callout-bad">Hình nến bị lỗi: {}</p>"#, escape_html(msg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ve_nen_va_bao_loi() {
        let svg = render("ten: Búa\n110 111 103 104\n104 105 98 99\n96 97.5 90 97 | Búa\nngang 90 Hỗ trợ").unwrap();
        assert!(svg.starts_with("<figure class=\"hinh-nen\"><svg"));
        assert_eq!(svg.matches("nen-than").count(), 3);
        assert!(svg.contains("nen-giam") && svg.contains("nen-tang"));
        assert!(svg.contains(">Búa</text>") && svg.contains("Hỗ trợ <tspan class=\"nen-gia\">90</tspan>"));
        assert!(render("100 90 95 98").unwrap_err().contains("giá cao nhất"));
        assert!(render("100 108 97").unwrap_err().contains("4 số"));
        assert!(render("ten: trống").is_err());
        let z = render("55 58 52 53
53 57 50 56
56 70 55 69
vung 50 60 Gom hàng @1-2").unwrap();
        assert!(z.contains("text-anchor=\"middle\">Gom hàng</text>"));
        assert!(render("55 58 52 53
vung 50 60 X @3-1").unwrap_err().contains("@3-8"));
        let p = render("pha 1-2 Pha A\npha 3-3 Pha B\n100 108 97 105 | ^Đỉnh\n105 106 90 92 | _Đáy\n92 99 91 98").unwrap();
        assert!(p.contains(">Pha A</text>") && p.contains(">Pha B</text>"));
        assert_eq!(p.matches("class=\"nen-pha\"").count(), 1);
        assert!(p.contains(">Đỉnh</text>") && p.contains(">Đáy</text>") && p.contains("chia theo: Pha A, Pha B"));
        assert!(render("pha 3-1 X\n100 108 97 105").unwrap_err().contains("3-8"));
        let ngan = render(&"100 101 99 100\n".repeat(10)).unwrap();
        let dai = render(&"100 101 99 100\n".repeat(40)).unwrap();
        assert!(ngan.contains("width=\"13.0\"") && !dai.contains("width=\"13.0\""));
        let kl = render("100 108 97 105 300\n105 106 90 92 100\n92 99 91 98").unwrap();
        assert_eq!(kl.matches("class=\"nen-kl ").count(), 2);
        assert!(kl.contains(">Khối lượng</text>") && kl.contains("kèm cột khối lượng"));
        assert!(!ngan.contains("nen-kl") && render("100 108 97 105 -5").is_err());
        let cb = render("100 101 99 100 50\n100 103 99 102\n102 105 101 104\n104 107 103 106\ntb 2\ntbm 3 TBM\nrsi 2").unwrap();
        assert!(cb.contains("class=\"nen-tb\"") && cb.contains("nen-tb2") && cb.contains("class=\"nen-cb\"") && cb.contains(">RSI 2</text>") && cb.contains(">TBM</text>"));
        assert!(!cb.contains("nen-kl") && cb.contains("kèm RSI 2"));
        assert!(render("100 101 99 100\ntb x").is_err() && render("100 101 99 100\nrsi 1").is_err());
        let bb = render("100 101 99 100\n100 103 99 102\n102 105 101 104\nbb 2 2").unwrap();
        assert_eq!(bb.matches("class=\"nen-bb\"").count(), 2);
        assert!(bb.contains(">Bollinger 2, 2</text>"));
        let g = render("giai-phau\n100 108 97 105").unwrap();
        assert!(g.contains("Giá đóng cửa <tspan class=\"nen-gia\">105</tspan>") && g.contains(">Bóng dưới</text>"));
    }

    #[test]
    fn trung_binh_va_rsi() {
        let c: Vec<Option<f64>> = [1.0, 2.0, 3.0, 4.0].iter().map(|v| Some(*v)).collect();
        assert_eq!(moving_average(&c, 2, false), vec![None, Some(1.5), Some(2.5), Some(3.5)]);
        let e = moving_average(&c, 2, true);
        assert_eq!(e[1], Some(1.5));
        assert!((e[2].unwrap() - (3.0 * 2.0 / 3.0 + 1.5 / 3.0)).abs() < 1e-9);
        assert_eq!(rsi_series(&c, 2), vec![None, None, Some(100.0), Some(100.0)]);
        let d: Vec<Option<f64>> = [10.0, 11.0, 10.0, 11.0, 10.0].iter().map(|v| Some(*v)).collect();
        let r = rsi_series(&d, 2);
        assert!(r[2].is_some_and(|v| (v - 50.0).abs() < 1e-9));
        let gap = vec![Some(1.0), Some(2.0), None, Some(3.0), Some(4.0)];
        assert_eq!(moving_average(&gap, 2, false)[3], None);
    }

    #[test]
    fn gia_kieu_viet_nam() {
        assert_eq!(fmt_price(57300.0), "57.300");
        assert_eq!(fmt_price(1250000.0), "1.250.000");
        assert_eq!(fmt_price(97.5), "97,5");
        assert_eq!(fmt_price(105.0), "105");
        assert_eq!(fmt_price(2000.0), "2.000");
    }
}
