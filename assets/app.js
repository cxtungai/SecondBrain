// Tiện ích chung: nút sao chép, và (khi xem trên máy) tự tải lại trang khi file thay đổi.
document.querySelectorAll('[data-copy]').forEach((btn) => {
  btn.addEventListener('click', async () => {
    const el = document.querySelector(btn.dataset.copy);
    if (!el) return;
    const original = btn.textContent;
    try {
      await navigator.clipboard.writeText(el.textContent || '');
      btn.textContent = 'Đã chép';
    } catch {
      btn.textContent = 'Không chép được';
    }
    setTimeout(() => (btn.textContent = original), 1500);
  });
});

if (document.body.dataset.dev && !document.body.dataset.noReload) {
  let version = null;
  const poll = async () => {
    try {
      const r = await fetch('/__version', { cache: 'no-store' });
      const v = await r.text();
      if (version !== null && v !== version && !window.__dirty) location.reload();
      version = v;
    } catch {
      /* chương trình đã tắt — thử lại sau */
    }
    setTimeout(poll, 1200);
  };
  poll();
}

// Nút chép một đoạn chữ có sẵn (vd. lời nhờ Claude sửa bản nháp).
document.querySelectorAll('[data-copy-text]').forEach((btn) => {
  btn.addEventListener('click', async () => {
    const original = btn.textContent;
    try {
      await navigator.clipboard.writeText(btn.dataset.copyText);
      btn.textContent = btn.dataset.copied || 'Đã chép';
    } catch {
      window.prompt('Chép đoạn này rồi dán vào Claude:', btn.dataset.copyText);
    }
    setTimeout(() => (btn.textContent = original), 2500);
  });
});

// Khu duyệt bài: ai đã mở /duyet/ trên trình duyệt này thì thấy nút "Chờ duyệt" trên mọi trang.
try {
  if (location.pathname.includes('/duyet/')) localStorage.setItem('sb-reviewer', '1');
  if (localStorage.getItem('sb-reviewer') === '1') {
    document.querySelectorAll('[data-reviewer-link]').forEach((el) => (el.hidden = false));
  }
} catch {
  /* trình duyệt chặn bộ nhớ — nút vẫn có ở chân trang */
}

// Bấm "Hướng dẫn chi tiết" thì mở phần hướng dẫn đang thu gọn.
document.querySelectorAll('a[href="#cach-duyet"]').forEach((a) =>
  a.addEventListener('click', () => {
    const d = document.getElementById('cach-duyet');
    if (d) d.open = true;
  })
);

// Số nguồn nhỏ trong bài ("[2]"): bấm để xem nguồn ngay tại chỗ, không phải kéo xuống cuối trang.
// Không có JavaScript thì liên kết vẫn nhảy tới mục "Nguồn tham khảo".
(() => {
  const cites = document.querySelectorAll('.cite a[data-cite]');
  if (!cites.length) return;
  const sourceOf = (n) => document.getElementById('nguon-' + n);
  cites.forEach((a) => {
    const name = sourceOf(a.dataset.cite)?.querySelector('a, strong')?.textContent?.trim();
    if (name) a.title = name + (a.dataset.loc ? ' — ' + a.dataset.loc : '');
    a.setAttribute('aria-expanded', 'false');
  });
  let box = null;
  let owner = null;
  const close = () => {
    if (box) box.remove();
    if (owner) owner.setAttribute('aria-expanded', 'false');
    box = owner = null;
  };
  document.addEventListener('click', (e) => {
    const a = e.target.closest('.cite a[data-cite]');
    if (!a) {
      // Bấm ra ngoài, hoặc bấm một liên kết trong hộp (tới mục trong bài, tới nguồn): đóng hộp.
      if (box && (!box.contains(e.target) || e.target.closest('a'))) close();
      return;
    }
    const li = sourceOf(a.dataset.cite);
    if (!li) return;
    e.preventDefault();
    const same = owner === a;
    close();
    if (same) return;
    box = document.createElement('div');
    box.className = 'cite-pop';
    box.setAttribute('role', 'dialog');
    const head = document.createElement('div');
    head.className = 'cite-pop-head';
    head.textContent = 'Nguồn [' + a.dataset.cite + ']' + (a.dataset.loc ? ' · ' + a.dataset.loc : '');
    const body = document.createElement('div');
    body.className = 'cite-pop-body';
    body.innerHTML = li.innerHTML;
    const more = document.createElement('a');
    more.className = 'cite-pop-more';
    more.href = '#nguon-' + a.dataset.cite;
    more.textContent = 'Xem trong danh sách nguồn ↓';
    more.addEventListener('click', close);
    box.append(head, body, more);
    document.body.append(box);
    const r = a.getBoundingClientRect();
    const w = Math.min(360, document.documentElement.clientWidth - 32);
    box.style.width = w + 'px';
    const left = Math.max(16, Math.min(r.left + r.width / 2 - w / 2, document.documentElement.clientWidth - w - 16));
    box.style.left = left + window.scrollX + 'px';
    box.style.top = r.bottom + window.scrollY + 6 + 'px';
    a.setAttribute('aria-expanded', 'true');
    owner = a;
  });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') close();
  });
  window.addEventListener('resize', close);
})();
