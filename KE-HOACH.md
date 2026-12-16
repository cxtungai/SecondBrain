# Kế hoạch dự án Second Brain

**Đọc file này đầu mỗi phiên làm việc** (trên máy, trên cloud, agent khác), sau `CLAUDE.md` và `AGENTS.md`. Người dùng dặn (2026-12-04): kế hoạch phải ghi đủ các ý và mục tiêu của dự án, và **mọi việc bám theo kế hoạch để không đi lệch hướng**.

Cách dùng:

- **Trước khi làm một việc:** xem việc đó phục vụ mục tiêu nào ở mục 1–2. Nếu không thuộc mục tiêu nào, hoặc rơi vào mục 4 "Không làm", thì nói với người dùng và hỏi trước khi làm.
- **Khi người dùng đổi hướng hay đặt mục tiêu mới:** sửa file này ngay trong lần làm đó (mục tiêu, tiêu chí "xong", bước tiếp theo), rồi mới làm.
- **Xong một hạng mục:** đánh dấu `[x]` ở mục 2 hay mục 5, thêm một dòng vào mục 6, ngay trong lần làm đó.
- Chi tiết quy tắc nằm ở `AGENTS.md`; file này chỉ trỏ tới, không chép lại.

## 1. Mục tiêu của dự án

1. **Kho tri thức chuyên môn đã được người dùng đọc, hiểu và duyệt.** AI nghiên cứu và đề xuất, người dùng duyệt; chỉ tri thức đã duyệt mới lên web (`AGENTS.md`, đầu file).
2. **Website để người đọc học được**, không chỉ đọc: mỗi chủ đề dẫn người đọc theo lộ trình từ biết tới tự kết hợp; mỗi bài có mục tiêu, hình trực quan, bài tập, ý chính (`AGENTS.md`, "Lộ trình học", "Hình minh hoạ").
3. **Nguồn dữ liệu cho AI agent viết content**: `llms.txt`, `knowledge.json`, bản Markdown từng ghi chú (`AGENTS.md`, "Dùng kho để viết content").
4. **Kéo người đọc từ Google và AI search** bằng bài viết SEO/GEO dẫn xuất từ tri thức, không làm hại tri thức (`AGENTS.md`, "Bài viết SEO/GEO"; skill `quy-trinh-seo-geo`).
5. **Lĩnh vực trọng tâm: trading, cụ thể là phân tích kỹ thuật**: đọc biểu đồ nến là đọc tâm lý đám đông, dùng chung cho vàng, crypto, cổ phiếu (`AGENTS.md`, "Hướng nghiên cứu: phân tích kỹ thuật").

## 2. Mục tiêu giai đoạn hiện tại (cập nhật 2026-12-07)

**Tối ưu kho tri thức gọn nhẹ, tách rạch ròi Tri thức vs SEO/GEO, nâng cấp giao diện kiểu `tnd.vn` và kết nối hệ thống đa nguồn + phân phối video/social song song.**

Tiêu chí "xong" (giai đoạn 2026-12-07):

- [x] **Tách rạch ròi 2 lớp nội dung (không còn mâu thuẫn Tri thức vs SEO/GEO):**
  - **Lớp 1 — Tri thức nguyên tử (`knowledge/`):** Tinh gọn 4 mục cố định (Tóm tắt cốt lõi → Nguyên lý/dữ kiện có nguồn `[n]` → Ví dụ & Sai lầm thường gặp → Nguồn & `[[Liên kết]]`), không ép SEO/FAQ dài dòng vào từng ghi chú (`knowledge/_templates/atomic.md`).
  - **Lớp 2 — Bài Web SEO/GEO (`articles/`):** Sinh từ ghi chú `verified`, tối ưu trọn vẹn từ khóa, đoạn trả lời thẳng, bảng so sánh, FAQ & JSON-LD cho Google và AI Search.
- [x] **Tách rõ chế độ thu thập nguồn Evergreen vs Trending theo khung thời gian yêu cầu** (skill `.claude/skills/ingest/`):
  - Không nêu khung thời gian (vd. *"nghiên cứu 7 nguyên lý cốt lõi của học tập"*) → **Evergreen** (tổng hợp toàn diện mọi thời điểm).
  - Có nêu khung thời gian (vd. *"nghiên cứu tài chính Việt Nam 3 ngày qua"*, *"trending Bitcoin tuần này"*) → **Trending** (lọc chặt đúng số ngày người dùng yêu cầu).
  - Hỗ trợ bóc tách **Video YouTube dài (Map-Reduce 100%)** → xuất thẳng bản nháp `.md` chuẩn vào `knowledge/_inbox/`.
- [x] **Giao diện web tối giản, sáng thoáng giống `tnd.vn`** (`assets/style.css`, `templates/`): nền trắng sáng, 1 màu nhấn xanh dương đậm (`#1D4ED8`), thanh lọc pill ngang, lưới thẻ 3 cột bo tròn dễ đọc.
- [x] **Một đầu vào là SecondBrain:** Content là bước con sau duyệt tri thức. Claude Code/Codex theo `.claude/skills/write-content/SKILL.md` để tìm và dùng bộ công cụ `content-studio-skill` khi cần. Mã xử lý video/social vẫn tách riêng; không cần người dùng chỉ repo thứ hai hay số PR.
- [x] **Cài từ một link:** khi nhận "đọc repo này và cài đặt", agent chuẩn bị cả kho lẫn công cụ Content cục bộ, thử đọc bài đã duyệt và dừng chờ yêu cầu.
- [x] **Bản cài nhẹ:** chỉ cài công cụ dựng video khi cần, giữ đủ các skill và quy tắc duyệt.
- [ ] **Người dùng duyệt các bài mẫu** trên Khu duyệt bài (`https://cxtungai.github.io/SecondBrain/duyet/`) và chốt giao diện/khung mới.

*(Giai đoạn trước — 2026-12-04: dựng khung lộ trình 5 cấp cho chủ đề Price action, thư viện PTKT, hình nến, bài tập tự kiểm tra — đã hoàn tất các hạng mục kỹ thuật, chờ người dùng duyệt trên Khu duyệt bài.)*

## 3. Các ý đã chốt (phải giữ khi làm)

Mỗi ý trỏ tới chỗ ghi chi tiết.

- AI nghiên cứu, người dùng duyệt; không tự đổi `verified`, không tự đăng (`AGENTS.md`, đầu file).
- Bản nháp (`knowledge/_inbox/`, bài viết `draft`) đẩy lên GitHub luôn, không cần hỏi; sửa chương trình và đăng bài thì hỏi trước (`CLAUDE.md`).
- Trading chỉ nghiên cứu phân tích kỹ thuật; ưu tiên tài liệu quốc tế; ví dụ và bài tập dùng giá vàng hoặc Bitcoin (`AGENTS.md`, "Hướng nghiên cứu").
- Mỗi bài trading nói tâm lý người mua bán đứng sau hình mẫu, giai đoạn, tín hiệu (`AGENTS.md`, "Sợi chỉ xuyên suốt").
- Nguồn theo cấp tri thức: định nghĩa dẫn tài liệu gốc (`AGENTS.md`, "Nguồn theo cấp tri thức").
- Giọng của kho, không trích nguyên văn, không nói với người đọc là kho còn thiếu; mỗi ý viết một lần; dẫn nguồn vừa đủ; tự kiểm 7 câu sau khi viết (`AGENTS.md`, mục "Ghi chú").
- Lộ trình tối đa năm cấp, linh hoạt theo chủ đề; tên cấp không hiện cho người đọc (`AGENTS.md`, "Lộ trình học").
- Bài học cần hình trực quan, vẽ luôn khi viết bài (`AGENTS.md`, "Hình minh hoạ").
- Độ dài bài linh hoạt, không có giới hạn cố định: giữ bài thành một mạch đủ ý; chỉ tách phần tự đứng được (`AGENTS.md`, "Giữ kho nhẹ").
- Cách gọi ba cấp của lý thuyết Dow: xu thế cấp 1, xu thế cấp 2, dao động hằng ngày (`AGENTS.md`, "Hướng nghiên cứu").
- Có cập nhật mới thì cập nhật workflow ngay trong cùng lần làm, và nói với người dùng đã ghi vào file nào (`CLAUDE.md`).

## 4. Không làm trong giai đoạn này (để không lệch hướng)

Muốn làm việc nào dưới đây thì hỏi người dùng trước.

- Mở chủ đề mới ngoài Price action và các bài con của nó (vd. chủ đề SEO, quản lý tri thức cá nhân, một phương pháp trading khác).
- Viết bài SEO/GEO trong `articles/` khi các bài tri thức gốc chưa được duyệt.
- Nghiên cứu pháp lý, sàn, đặc điểm riêng của từng thị trường.
- Sửa giao diện web hay chương trình ngoài những gì cấu trúc bài cần (vd. cách vẽ hình nến).
- Tự nghĩ ra chiến lược giao dịch; cách ghép phương pháp chỉ viết khi có nguồn hoặc do người dùng đưa ra.

## 5. Bước tiếp theo (theo thứ tự)

1. Người dùng duyệt các bài trong lộ trình Price action trên Khu duyệt bài (https://cxtungai.github.io/SecondBrain/duyet/); sửa theo góp ý.
2. Chốt khung sau khi duyệt; đánh dấu giai đoạn xong ở mục 2.
3. Hỏi người dùng mục tiêu giai đoạn kế tiếp (vd. áp khung cho một chủ đề mới, hay viết bài SEO từ các bài đã duyệt), rồi ghi vào mục 2.

## 6. Nhật ký giai đoạn

- 2026-12-16: cài mặc định cho nghiên cứu và viết bài. Agent thêm `--video` khi cần dựng, dùng Chrome sẵn có hoặc Chromium không giao diện.
- 2026-12-16: thêm `install-agent.sh` cho Claude Code, Codex và agent có quyền chạy lệnh. Thử cài mới và chạy lại trên Ubuntu không cần khóa API.
- 2026-12-16: nối bước Content vào hướng dẫn chung cho Claude Code và Codex, giữ riêng hai lần duyệt tri thức và duyệt đăng social.
- 2026-12-16: giới hạn bản xuất công khai ở ghi chú `verified` ngoài `_inbox/`; đưa 5 ghi chú mẫu chưa duyệt về hàng chờ, không đổi nội dung hay trạng thái.

- 2026-11-25 → 11-30: dựng kho, Bàn làm việc, Khu duyệt bài, quy trình SEO/GEO; nghiên cứu Price action và lộ trình năm cấp; thư viện tài liệu phân tích kỹ thuật từ nhóm Telegram của người dùng.
- 2026-12-01: lấp chỗ thiếu tài liệu gốc (Nison, Schabacker); bài mới mô hình giá cổ điển.
- 2026-12-04: hình nến có dải pha, khối lượng; bài mới cấu trúc Wyckoff; hình cho cả lộ trình Price action; bảng "Cấu trúc bài viết chuẩn"; tạo file kế hoạch này; bỏ giới hạn 40 KB mỗi bài, độ dài linh hoạt theo mạch bài; hai bài mới đọc khối lượng và chỉ báo kỹ thuật; biểu đồ nến Nhật theo Nison chương 3; hình vẽ được đường trung bình, dải Bollinger, RSI; hình lớn đọc được trên điện thoại.
- 2026-12-07: tối ưu kiến trúc 2 lớp tách rạch ròi Tri thức nguyên tử (`knowledge/_templates/atomic.md`) vs Bài SEO/GEO (`articles/`); thiết kế lại giao diện tối giản sáng thoáng giống `tnd.vn`; thêm skill `/ingest` phân biệt rõ **Evergreen** vs **Trending theo đúng số ngày người dùng yêu cầu** (vd. *3 ngày qua*, *7 ngày qua*) và bóc tách video dài; tách bộ skill dựng video & đăng social sang repo độc lập `content-studio-skill`.
