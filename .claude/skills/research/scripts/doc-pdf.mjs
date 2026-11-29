// Đọc chữ từ file PDF (kể cả tiếng Việt, phông Type0/Identity-H) mà không cần cài thêm gì:
// giải nén FlateDecode, đọc object stream, dựng bảng ToUnicode cho từng phông, đọc cả Form XObject.
// Dùng: node .claude/skills/research/scripts/doc-pdf.mjs <file.pdf> > ra.txt   (mỗi trang mở đầu bằng "=== Trang n ===")
// Chữ tiếng Việt có thể bị tách dấu ("Ứ NG"); vẫn đọc được để trích ý, khi trích nguyên văn thì gõ lại cho đúng.
// Không đọc được PDF chỉ có ảnh (bản quét) — khi đó cần OCR.
import fs from 'node:fs';
import zlib from 'node:zlib';

const buf = fs.readFileSync(process.argv[2]);
const raw = buf.toString('latin1');
const objs = new Map(); // số object → { dict, stream(Buffer|null) }

function inflate(b) {
  try { return zlib.inflateSync(b); } catch { try { return zlib.inflateRawSync(b.subarray(2)); } catch { return null; } }
}
// 1. Object thường
const re = /(\d+)\s+(\d+)\s+obj\b/g;
let m;
while ((m = re.exec(raw))) {
  const start = m.index + m[0].length;
  const end = raw.indexOf('endobj', start);
  if (end < 0) continue;
  const body = raw.slice(start, end);
  const si = body.indexOf('stream');
  let dict = body, stream = null;
  if (si >= 0 && /^stream\r?\n/.test(body.slice(si))) {
    dict = body.slice(0, si);
    const dataStart = start + si + body.slice(si).match(/^stream\r?\n/)[0].length;
    const lenM = dict.match(/\/Length\s+(\d+)(\s+\d+\s+R)?/);
    let len = lenM && !lenM[2] ? +lenM[1] : raw.indexOf('endstream', dataStart) - dataStart;
    let data = buf.subarray(dataStart, dataStart + len);
    if (/FlateDecode/.test(dict)) data = inflate(data) || data;
    stream = data;
  }
  objs.set(+m[1], { dict, stream });
}
// 2. Object stream (PDF 1.5+)
for (const [, o] of [...objs]) {
  if (!o.stream || !/\/Type\s*\/ObjStm/.test(o.dict)) continue;
  const s = o.stream.toString('latin1');
  const first = +o.dict.match(/\/First\s+(\d+)/)[1];
  const nums = s.slice(0, first).trim().split(/\s+/).map(Number);
  for (let i = 0; i < nums.length; i += 2) {
    const a = first + nums[i + 1];
    const b = i + 3 < nums.length ? first + nums[i + 3] : s.length;
    if (!objs.has(nums[i])) objs.set(nums[i], { dict: s.slice(a, b), stream: null });
  }
}
const ref = (txt, key) => { const r = txt.match(new RegExp('/' + key + '\\s+(\\d+)\\s+0\\s+R')); return r ? +r[1] : null; };
const deref = (txt) => { const r = txt.trim().match(/^(\d+)\s+0\s+R$/); return r ? objs.get(+r[1])?.dict || '' : txt; };

// 3. Bảng ToUnicode
const cmapCache = new Map();
function cmapOf(fontObjNum) {
  if (cmapCache.has(fontObjNum)) return cmapCache.get(fontObjNum);
  const f = objs.get(fontObjNum);
  const map = { bytes: 1, m: new Map() };
  const tu = f && ref(f.dict, 'ToUnicode');
  if (/Type0|Identity-H/.test(f?.dict || '')) map.bytes = 2;
  const cm = tu && objs.get(tu)?.stream?.toString('latin1');
  if (cm) {
    const hex = (h) => String.fromCodePoint(...(h.match(/.{4}/g) || []).map((x) => parseInt(x, 16)));
    for (const blk of cm.matchAll(/beginbfchar([\s\S]*?)endbfchar/g))
      for (const p of blk[1].matchAll(/<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>/g)) map.m.set(parseInt(p[1], 16), hex(p[2]));
    for (const blk of cm.matchAll(/beginbfrange([\s\S]*?)endbfrange/g))
      for (const p of blk[1].matchAll(/<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*(<[0-9A-Fa-f]+>|\[[^\]]*\])/g)) {
        const a = parseInt(p[1], 16), b = parseInt(p[2], 16);
        if (p[3].startsWith('<')) { const base = parseInt(p[3].slice(1, -1), 16); for (let c = a; c <= b; c++) map.m.set(c, String.fromCodePoint(base + c - a)); }
        else [...p[3].matchAll(/<([0-9A-Fa-f]+)>/g)].forEach((x, i) => map.m.set(a + i, hex(x[1])));
      }
    // Phông đơn (TrueType, Type1) luôn 1 byte mỗi ký tự; chỉ phông Type0 mới theo codespacerange.
    const cs = cm.match(/begincodespacerange\s*<([0-9A-Fa-f]+)>/);
    if (!/\/Subtype\s*\/Type0/.test(f.dict)) map.bytes = 1;
    else if (cs) map.bytes = cs[1].length / 2;
    else map.bytes = 2;
  }
  cmapCache.set(fontObjNum, map);
  return map;
}
function decodeStr(bytes, map) {
  let out = '';
  for (let i = 0; i < bytes.length; i += map.bytes) {
    const code = map.bytes === 2 ? (bytes[i] << 8) | (bytes[i + 1] ?? 0) : bytes[i];
    out += map.m.has(code) ? map.m.get(code) : map.bytes === 1 ? String.fromCharCode(code) : '';
  }
  return out;
}
function litBytes(s) { // chuỗi (…) trong PDF → mảng byte
  const out = [];
  for (let i = 0; i < s.length; i++) {
    let c = s[i];
    if (c === '\\') {
      const n = s[++i];
      if (/[0-7]/.test(n)) { let o = n; while (o.length < 3 && /[0-7]/.test(s[i + 1])) o += s[++i]; out.push(parseInt(o, 8)); }
      else out.push({ n: 10, r: 13, t: 9, b: 8, f: 12 }[n] ?? n.charCodeAt(0));
    } else out.push(c.charCodeAt(0));
  }
  return out;
}
// 4. Trang theo thứ tự
function pagesOf(num, acc = []) {
  const d = objs.get(num)?.dict || '';
  if (/\/Type\s*\/Pages/.test(d)) {
    const kids = d.match(/\/Kids\s*\[([^\]]*)\]/)[1].match(/\d+\s+0\s+R/g).map((x) => +x.split(/\s/)[0]);
    kids.forEach((k) => pagesOf(k, acc));
  } else if (/\/Type\s*\/Page\b/.test(d)) acc.push(num);
  return acc;
}
const catalog = [...objs].find(([, o]) => /\/Type\s*\/Catalog/.test(o.dict));
const pages = pagesOf(ref(catalog[1].dict, 'Pages'));
// Tài nguyên của trang có thể kế thừa từ nút /Pages cha.
function resourcesOf(num) {
  let d = objs.get(num)?.dict || '';
  while (d && !/\/Resources/.test(d)) { const p = ref(d, 'Parent'); d = p ? objs.get(p)?.dict || '' : ''; }
  const r = d.match(/\/Resources\s*(\d+\s+0\s+R)/);
  return r ? deref(r[1]) : d;
}
function subDict(res, key) {
  const r = res.match(new RegExp('/' + key + '\\s*(\\d+\\s+0\\s+R)'));
  if (r) return deref(r[1]);
  const i = res.search(new RegExp('/' + key + '\\s*<<'));
  if (i < 0) return '';
  let s = res.indexOf('<<', i), depth = 0, j = s;
  for (; j < res.length; j++) { if (res.startsWith('<<', j)) { depth++; j++; } else if (res.startsWith('>>', j)) { depth--; j++; if (!depth) break; } }
  return res.slice(s + 2, j - 1);
}
function runStream(content, res, depth = 0) {
  const fonts = {}, xobjs = {};
  for (const f of subDict(res, 'Font').matchAll(/\/([\w.+#-]+)\s+(\d+)\s+0\s+R/g)) fonts[f[1]] = cmapOf(+f[2]);
  if (process.env.DEBUG) console.error('FONTS', Object.entries(fonts).map(([k, v]) => `${k}:${v.bytes}/${v.m.size}`).join(' '), '| RES', res.slice(0, 120).replace(/\s+/g, ' '));
  for (const f of subDict(res, 'XObject').matchAll(/\/([\w.+#-]+)\s+(\d+)\s+0\s+R/g)) xobjs[f[1]] = +f[2];
  let cur = { bytes: 1, m: new Map() }, out = '';
  const tok = /\/([\w.+#-]+)\s+[\d.]+\s+Tf|\[((?:\((?:[^)\\]|\\.)*\)|<[0-9A-Fa-f\s]*>|[^\]])*)\]\s*TJ|\(((?:[^)\\]|\\.)*)\)\s*(?:Tj|'|")|<([0-9A-Fa-f\s]*)>\s*Tj|(T\*|Td|TD|Tm|ET)\b|\/([\w.+#-]+)\s+Do\b/g;
  let t;
  while ((t = tok.exec(content))) {
    if (t[6]) {
      const xo = objs.get(xobjs[t[6]]);
      if (xo && /\/Subtype\s*\/Form/.test(xo.dict) && depth < 6) {
        const xr = /\/Resources/.test(xo.dict) ? (xo.dict.match(/\/Resources\s*(\d+\s+0\s+R)/) ? deref(xo.dict.match(/\/Resources\s*(\d+\s+0\s+R)/)[1]) : xo.dict) : res;
        out += '\n' + runStream(xo.stream?.toString('latin1') || '', xr, depth + 1) + '\n';
      }
      continue;
    }
    if (t[1]) cur = fonts[t[1]] || cur;
    else if (t[2] !== undefined) {
      for (const p of t[2].matchAll(/\(((?:[^)\\]|\\.)*)\)|<([0-9A-Fa-f\s]*)>|(-?[\d.]+)/g)) {
        if (p[1] !== undefined) out += decodeStr(litBytes(p[1]), cur);
        else if (p[2] !== undefined) out += decodeStr(Buffer.from(p[2].replace(/\s/g, ''), 'hex'), cur);
        else if (+p[3] < -200) out += ' ';
      }
    } else if (t[3] !== undefined) out += decodeStr(litBytes(t[3]), cur);
    else if (t[4] !== undefined) out += decodeStr(Buffer.from(t[4].replace(/\s/g, ''), 'hex'), cur);
    else if (t[5] === 'ET' || t[5] === 'T*') out += '\n';
    else if (t[5]) out += ' ';
  }
  return out;
}
pages.forEach((pn, idx) => {
  const pd = objs.get(pn).dict;
  const cont = (pd.match(/\/Contents\s*(\[[^\]]*\]|\d+\s+0\s+R)/)?.[1].match(/\d+\s+0\s+R/g) || []).map((x) => +x.split(/\s/)[0]);
  const content = cont.map((c) => objs.get(c)?.stream?.toString('latin1') || '').join('\n');
  const out = runStream(content, resourcesOf(pn));
  console.log(`=== Trang ${idx + 1} ===\n` + out.replace(/[ \t]+/g, ' ').replace(/\n\s*\n+/g, '\n'));
});
