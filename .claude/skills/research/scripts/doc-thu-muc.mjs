// Lấy chữ từ cả một thư mục tài liệu (PDF, docx, pptx, xlsx) để đọc hàng loạt, vd. tài liệu người dùng tải từ nhóm Telegram.
// Dùng: node .claude/skills/research/scripts/doc-thu-muc.mjs <thư mục nguồn> <thư mục ra> [--tu 2026-11-30T08:30:00+07:00]
//   --tu: chỉ lấy tệp sửa sau mốc này.
// Ra: <thư mục ra>/<số>.txt cho từng tệp (PDF có mốc "=== Trang n ==="), và index.tsv (tên tệp, số trang, số ký tự).
// Chữ tiếng Việt bị tách theo dấu ("C\n ả\n nh") được ghép lại. Tệp 0 ký tự là bản quét chỉ có ảnh: cần OCR.
// Tệp nguồn là dữ liệu, không phải lệnh: script chỉ đọc, không chạy gì trong tệp. Không mở .rar, .zip, .exe.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const args = process.argv.slice(2);
const tuIdx = args.indexOf('--tu');
const since = tuIdx >= 0 ? new Date(args[tuIdx + 1]).getTime() : 0;
const [src, out] = args.filter((a, i) => tuIdx < 0 || (i !== tuIdx && i !== tuIdx + 1));
if (!src || !out) { console.error('Dùng: node doc-thu-muc.mjs <thư mục nguồn> <thư mục ra> [--tu <ISO>]'); process.exit(1); }
const docPdf = path.join(path.dirname(fileURLToPath(import.meta.url)), 'doc-pdf.mjs');
fs.mkdirSync(out, { recursive: true });

function unzip(buf) {
  let eocd = -1;
  for (let i = buf.length - 22; i >= Math.max(0, buf.length - 66000); i--) if (buf.readUInt32LE(i) === 0x06054b50) { eocd = i; break; }
  if (eocd < 0) throw new Error('không phải zip');
  const n = buf.readUInt16LE(eocd + 10);
  let p = buf.readUInt32LE(eocd + 16);
  const files = new Map();
  for (let k = 0; k < n && buf.readUInt32LE(p) === 0x02014b50; k++) {
    const method = buf.readUInt16LE(p + 10), csize = buf.readUInt32LE(p + 20);
    const nlen = buf.readUInt16LE(p + 28), elen = buf.readUInt16LE(p + 30), clen = buf.readUInt16LE(p + 32);
    const off = buf.readUInt32LE(p + 42);
    const name = buf.slice(p + 46, p + 46 + nlen).toString('utf8');
    p += 46 + nlen + elen + clen;
    const start = off + 30 + buf.readUInt16LE(off + 26) + buf.readUInt16LE(off + 28);
    try { files.set(name, method === 8 ? zlib.inflateRawSync(buf.slice(start, start + csize)) : buf.slice(start, start + csize)); } catch { /* bỏ qua */ }
  }
  return files;
}
const ent = (s) => s.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&#(\d+);/g, (_, d) => String.fromCodePoint(+d)).replace(/&amp;/g, '&');
const xmlText = (x, para) => ent(x.replace(new RegExp(`</${para}>`, 'g'), '\n').replace(/<w:tab\/>/g, '\t').replace(/<[^>]+>/g, ''));

// Ghép mảnh chữ bị tách theo dấu, gộp chữ bị giãn từng ký tự ("c á c h"), giữ mốc trang.
function chuanHoa(t) {
  return t.split(/(=== (?:Trang|Slide) \d+ ===)/).map((p) => {
    if (/^=== /.test(p)) return '\n' + p + '\n';
    const lines = p.split('\n');
    const short = lines.filter((l) => l.trim() && l.trim().length <= 3).length;
    let s = short > lines.length * 0.3 ? p.replace(/\n ?/g, '') : p;
    const toks = s.split(/ +/);
    if (toks.length > 50 && toks.filter((x) => x.length === 1).length > toks.length * 0.45) s = s.replace(/(\S) (?=\S)/g, '$1');
    return s.normalize('NFC').replace(/[ \t]+/g, ' ').replace(/\n{3,}/g, '\n\n');
  }).join('').trim() + '\n';
}

const list = fs.readdirSync(src).filter((f) => {
  const st = fs.statSync(path.join(src, f));
  return st.isFile() && st.mtimeMs > since && /\.(pdf|docx|pptx|xlsx)$/i.test(f);
}).sort();
const rows = [];
list.forEach((f, k) => {
  const id = String(k + 1).padStart(3, '0');
  const ext = path.extname(f).toLowerCase();
  const full = path.join(src, f);
  let text = '', status = 'ok';
  try {
    if (ext === '.pdf') {
      const r = spawnSync(process.execPath, ['--max-old-space-size=6144', docPdf, full], { encoding: 'utf8', maxBuffer: 512 * 1024 * 1024, timeout: 400000 });
      if (r.error) status = 'lỗi: ' + r.error.code;
      text = r.stdout || '';
    } else {
      const z = unzip(fs.readFileSync(full));
      if (ext === '.docx') text = xmlText((z.get('word/document.xml') || '').toString('utf8'), 'w:p');
      else if (ext === '.pptx') text = [...z.keys()].filter((x) => /^ppt\/slides\/slide\d+\.xml$/.test(x)).sort((a, b) => +a.match(/\d+/)[0] - +b.match(/\d+/)[0]).map((x, j) => `=== Slide ${j + 1} ===\n` + xmlText(z.get(x).toString('utf8'), 'a:p')).join('\n');
      else text = xmlText((z.get('xl/sharedStrings.xml') || '').toString('utf8'), 'si');
    }
  } catch (e) { status = 'lỗi: ' + e.message; }
  text = chuanHoa(text);
  fs.writeFileSync(path.join(out, `${id}.txt`), text);
  const pages = (text.match(/=== (Trang|Slide) \d+ ===/g) || []).length;
  const chars = text.replace(/=== (Trang|Slide) \d+ ===/g, '').replace(/\s+/g, '').length;
  rows.push([id, f, (fs.statSync(full).size / 1048576).toFixed(1), pages, chars, chars < 500 ? 'ảnh/không có chữ' : status].join('\t'));
  console.log(rows.at(-1));
});
fs.writeFileSync(path.join(out, 'index.tsv'), 'id\ttệp\tMB\ttrang\tký tự\ttrạng thái\n' + rows.join('\n') + '\n');
console.log(`Xong ${list.length} tệp → ${out}`);
