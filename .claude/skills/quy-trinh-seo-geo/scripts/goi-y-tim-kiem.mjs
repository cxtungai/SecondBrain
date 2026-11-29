#!/usr/bin/env node
// Lấy gợi ý tìm kiếm của Google (tiếng Việt, Việt Nam) cho một từ khoá: những gì người ta hay gõ tiếp sau nó.
// Google chỉ gợi ý cụm có người tìm thật, nên đây là danh sách câu hỏi thật (không có số lượt tìm).
//
// Chạy từ thư mục gốc repo:
//   node .claude/skills/quy-trinh-seo-geo/scripts/goi-y-tim-kiem.mjs "price action" > goi-y.tsv
//   node .claude/skills/quy-trinh-seo-geo/scripts/goi-y-tim-kiem.mjs "price action" "hành động giá" "học price action"
// Kết quả: mỗi dòng "gợi ý <TAB> cụm đã gõ <TAB> thứ hạng <TAB> có dấu tiếng Việt (co/khong)".
// Cụm đầu tiên được ghép thêm " là", " có", " và", " trong", " cho", "học …", " a"… " y".
// Mỗi lần gửi cách nhau 250 ms. Hỏi Google nhiều lần liên tiếp thì Google Trends có thể báo lỗi 429 vài phút.

const words = process.argv.slice(2);
if (!words.length) {
  console.error('Thiếu từ khoá. Ví dụ: node goi-y-tim-kiem.mjs "price action"');
  process.exit(1);
}
const [main] = words;
const seeds = [
  ...words,
  ...[' là', ' là gì', ' có', ' có hiệu quả', ' và', ' với', ' vs', ' trong', ' cho', ' khung', ' nên', ' sách', ' pdf']
    .map((s) => main + s),
  ...['học ', 'tự học ', 'khóa học ', 'giao dịch ', 'phương pháp ', 'chiến lược ', 'sách ', 'có nên học ', 'tại sao ']
    .map((s) => s + main),
  ...'abcdeghiklmnopqrstuvxy'.split('').map((l) => `${main} ${l}`),
];
const VIET = /[àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ]/i;
const seen = new Map();
for (const q of [...new Set(seeds)]) {
  const url = 'https://suggestqueries.google.com/complete/search?client=firefox&hl=vi&gl=vn&q=' + encodeURIComponent(q);
  try {
    const r = await fetch(url, { headers: { 'User-Agent': 'Mozilla/5.0' } });
    const buf = Buffer.from(await r.arrayBuffer());
    let text = buf.toString('utf8');
    if (text.includes('�')) text = new TextDecoder('windows-1258').decode(buf);
    JSON.parse(text)[1].forEach((s, i) => {
      if (!seen.has(s)) seen.set(s, { seed: q, rank: i + 1 });
    });
  } catch (e) {
    console.error('Lỗi với', q, '-', e.message);
  }
  await new Promise((r) => setTimeout(r, 250));
}
for (const [s, v] of seen) console.log([s, v.seed, v.rank, VIET.test(s) ? 'co' : 'khong'].join('\t'));
console.error(`${seen.size} gợi ý từ ${new Set(seeds).size} cụm đã gõ`);
