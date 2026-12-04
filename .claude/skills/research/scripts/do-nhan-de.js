// Dò nhãn bị đè trong hình nến — chạy trong trình duyệt, trên bản xem trước (./sb mo, cổng 4321).
// Cách dùng: mở http://localhost:4321/ rồi dán cả đoạn này vào javascript_tool (hoặc Console).
// Sửa danh sách SLUGS cho chủ đề đang làm. Kết quả: số hình, số khung lỗi, và từng hình có
// nhãn chạm thân/bóng nến, bị đường ngang gạch qua, tràn mép, hoặc đè lên chữ khác.
const SLUGS = ['price-action', 'xu-huong-gia', 'ho-tro-va-khang-cu', 'bieu-do-nen-nhat', 'mau-hinh-nen', 'mau-hinh-gia-co-dien',
  'cac-loai-lenh-giao-dich', 'quy-trinh-giao-dich-price-action', 'quan-ly-rui-ro-giao-dich', 'so-sanh-cac-truong-phai-price-action',
  'ket-hop-price-action-voi-phuong-phap-khac', 'kiem-chung-phuong-phap-giao-dich', 'cau-truc-wyckoff', 'phan-tich-ky-thuat',
  'doc-khoi-luong', 'chi-bao-ky-thuat'];
(async () => {
  const host = document.createElement('div');
  host.style.cssText = 'position:absolute;left:0;top:0;width:900px;visibility:hidden';
  document.body.appendChild(host);
  const inter = (a, b, pad = 0) => a.x < b.x + b.width - pad && b.x < a.x + a.width - pad && a.y < b.y + b.height - pad && b.y < a.y + a.height - pad;
  const out = []; let total = 0, errs = 0;
  for (const s of SLUGS) {
    const d = new DOMParser().parseFromString(await (await fetch('/notes/' + s + '/')).text(), 'text/html');
    errs += d.querySelectorAll('.callout-bad').length;
    for (const fig of d.querySelectorAll('figure.hinh-nen')) {
      total++;
      host.innerHTML = fig.outerHTML;
      const svg = host.querySelector('svg');
      const texts = [...svg.querySelectorAll('text.nen-nhan,text.nen-chu,text.nen-pha-chu')].map(t => ({ t: t.textContent, b: t.getBBox(), cls: t.getAttribute('class') }));
      const bodies = [...svg.querySelectorAll('rect.nen-than,line.nen-bong')].map(e => e.getBBox());
      const lines = [...svg.querySelectorAll('line.nen-ngang')].map(e => e.getBBox());
      const W = +svg.getAttribute('width'); const probs = [];
      for (const a of texts) {
        if (a.cls !== 'nen-nhan') continue;
        if (bodies.some(b => inter(a.b, { x: b.x - 0.5, y: b.y, width: b.width + 1, height: b.height }, 1))) probs.push(`"${a.t}" chạm nến`);
        if (lines.some(l => l.y > a.b.y + 2 && l.y < a.b.y + a.b.height - 2 && a.b.x < l.x + l.width && a.b.x + a.b.width > l.x)) probs.push(`"${a.t}" bị đường ngang gạch`);
        if (a.b.x < 0 || a.b.x + a.b.width > W + 1) probs.push(`"${a.t}" tràn mép`);
      }
      for (let i = 0; i < texts.length; i++) for (let j = i + 1; j < texts.length; j++) if (inter(texts[i].b, texts[j].b, 1)) probs.push(`"${texts[i].t}" đè "${texts[j].t}"`);
      if (probs.length) out.push(s + ' | ' + fig.querySelector('figcaption').textContent.slice(0, 45) + ' → ' + probs.join('; '));
    }
  }
  host.remove();
  console.log({ total, errs, out });
  return { total, errs, out };
})();
