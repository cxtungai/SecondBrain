#!/usr/bin/env node
// Liệt kê các mục của ghi chú và số hình nến (minh-hoa/<slug>.md) ở mỗi mục, để biết mục nào còn thiếu hình.
//
// Cách dùng (chạy từ thư mục gốc repo):
//   node .claude/skills/research/scripts/kiem-hinh.mjs --chu-de price-action   # chủ đề + mọi bài trong "Lộ trình học"
//   node .claude/skills/research/scripts/kiem-hinh.mjs xu-huong-gia mau-hinh-nen
//
// Mỗi dòng: [số hình] cấp tiêu đề, tên mục. "  -  " là mục chưa có hình. Không tính các mục không cần hình
// (Mục tiêu bài học, Ý chính cần nhớ, Câu hỏi thường gặp, Câu hỏi còn mở, Liên quan, Tài liệu gốc, Hiểu sai thường gặp,
// tiêu đề "Bài tập"). Ghi chú fact và source thường không cần hình nến; vẫn liệt kê để biết.
import fs from 'node:fs';
import path from 'node:path';

const strip = (s) => s.split('\r').join('');
const BO_QUA = /^(Mục tiêu bài học|Ý chính cần nhớ|Câu hỏi thường gặp|Câu hỏi còn mở|Liên quan|Tài liệu gốc|Hiểu sai thường gặp|Bài tập|Lộ trình học)$/;
// Tiêu đề khung chỉ chứa mục con (hình đặt ở mục con).
const KHUNG = /^(Giải thích|Các bước \/ thành phần|Tổng quan)$/;

function timGhiChu(slug) {
  const stack = ['knowledge'];
  while (stack.length) {
    const dir = stack.pop();
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory() && e.name !== '_templates') stack.push(p);
      else if (e.name === `${slug}.md`) return p;
    }
  }
  return null;
}

function hinhTheoMuc(slug) {
  const f = path.join('minh-hoa', `${slug}.md`);
  const m = new Map();
  if (!fs.existsSync(f)) return m;
  let cur = null;
  for (const l of strip(fs.readFileSync(f, 'utf8')).split('\n')) {
    if (l.startsWith('## ')) { cur = l.slice(3).trim(); m.set(cur, m.get(cur) ?? 0); }
    else if (cur && l.trim().startsWith('```nen')) m.set(cur, m.get(cur) + 1);
  }
  return m;
}

function baoCao(slug) {
  const f = timGhiChu(slug);
  if (!f) { console.log(`\n== ${slug}: không tìm thấy ghi chú`); return { thieu: 0, hinh: 0 }; }
  const t = strip(fs.readFileSync(f, 'utf8'));
  const type = (t.match(/^type:\s*(\S+)/m) || [])[1] || '?';
  const body = t.replace(/^---\n[\s\S]*?\n---\n/, '');
  const hinh = hinhTheoMuc(slug);
  const tong = [...hinh.values()].reduce((a, b) => a + b, 0);
  console.log(`\n== ${slug} (${type}) — ${tong} hình${['fact', 'source'].includes(type) ? ' · thường không cần hình nến' : ''}`);
  let thieu = 0;
  let trongBaiTap = false;
  let boQuaCon = false;
  for (const m of body.matchAll(/^(#{2,4}) (.+)$/gm)) {
    const [cap, ten] = [m[1], m[2].trim()];
    if (cap === '##') {
      trongBaiTap = ten === 'Bài tập';
      boQuaCon = BO_QUA.test(ten) && !trongBaiTap && ten !== 'Lộ trình học';
    } else if (boQuaCon) continue;
    if (BO_QUA.test(ten) || KHUNG.test(ten)) continue;
    const n = hinh.get(ten) ?? 0;
    if (!n) thieu++;
    console.log(`  ${n ? `[${n}]` : ' - '} ${cap} ${ten}${trongBaiTap ? '  (bài tập)' : ''}`);
  }
  return { thieu, hinh: tong };
}

let slugs = process.argv.slice(2);
const i = slugs.indexOf('--chu-de');
if (i >= 0) {
  const chuDe = slugs[i + 1];
  const f = timGhiChu(chuDe);
  if (!f) { console.error(`Không tìm thấy chủ đề ${chuDe}`); process.exit(1); }
  const t = strip(fs.readFileSync(f, 'utf8'));
  const lt = (t.split(/^## Lộ trình học$/m)[1] || '').split(/^## (?!#)/m)[0];
  const con = [...lt.matchAll(/\[\[([^\]|#]+)/g)].map((m) => m[1].trim());
  slugs = [chuDe, ...new Set(con)];
}
if (!slugs.length) { console.error('Cách dùng: kiem-hinh.mjs --chu-de <slug> | <slug> [slug…]'); process.exit(1); }
let tongThieu = 0, tongHinh = 0;
for (const s of slugs) { const r = baoCao(s); tongThieu += r.thieu; tongHinh += r.hinh; }
console.log(`\nTổng: ${tongHinh} hình; ${tongThieu} mục chưa có hình (xem từng mục: cần hình không, hay chỉ là chữ/số liệu).`);
