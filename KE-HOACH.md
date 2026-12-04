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

## 2. Mục tiêu giai đoạn hiện tại (từ 2026-12-04)

**Dựng một cấu trúc bài viết dùng lại được, lấy chủ đề Price action làm mẫu.** Giai đoạn xong khi viết một chủ đề mới chỉ cần theo khung và mở bài Price action cùng loại ra làm mẫu.

Tiêu chí "xong":

- [x] Khung từng loại bài và chỗ đặt hình: bảng "Cấu trúc bài viết chuẩn" trong `AGENTS.md`; template `topic`, `concept`, `framework` (2026-12-04).
- [x] Lộ trình năm chặng cho Price action, mỗi chặng có bài con (`price-action`, mục "Lộ trình học").
- [x] Nguồn theo cấp: câu định nghĩa dẫn tài liệu gốc; thư viện tài liệu phân tích kỹ thuật (`.claude/skills/research/references/thu-vien-ptkt.md`) (2026-12-01).
- [x] Bài chặng Hiểu và Vận dụng có Mục tiêu bài học, Ý chính cần nhớ, Bài tập có đáp án (`./sb check` không còn nhắc).
- [x] Mọi bài trong lộ trình có hình nến ở mục cần hình, không nhãn bị đè (`kiem-hinh.mjs`, `do-nhan-de.js`) (2026-12-04).
- [ ] **Người dùng duyệt các bài mẫu** trên Khu duyệt bài và chốt khung, hoặc nói chỗ cần sửa khung.
- [x] Hai bài còn thiếu để chủ đề Price action đủ: `doc-khoi-luong` (Dormeier, Coulling, Nison, Wyckoff) và `chi-bao-ky-thuat` (Lim, quy tắc của Bollinger, Nison, Elder, Droke), có hình và bài tập (2026-12-04).
- [x] `bieu-do-nen-nhat`: bổ sung theo chương 2–3 sách Nison: định nghĩa dẫn sách gốc, giá mở cửa và giá đóng cửa là hai mốc tâm lý (2026-12-04).
- [x] Xem các hình trên màn hình điện thoại: hình lớn giữ cỡ chữ đọc được, vuốt ngang để xem hết (2026-12-04).
- [ ] Chốt khung vào workflow lần cuối sau khi người dùng duyệt: sửa bảng "Cấu trúc bài viết chuẩn" và template theo góp ý.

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

- 2026-11-25 → 11-30: dựng kho, Bàn làm việc, Khu duyệt bài, quy trình SEO/GEO; nghiên cứu Price action và lộ trình năm cấp; thư viện tài liệu phân tích kỹ thuật từ nhóm Telegram của người dùng.
- 2026-12-01: lấp chỗ thiếu tài liệu gốc (Nison, Schabacker); bài mới mô hình giá cổ điển.
- 2026-12-04: hình nến có dải pha, khối lượng; bài mới cấu trúc Wyckoff; hình cho cả lộ trình Price action; bảng "Cấu trúc bài viết chuẩn"; tạo file kế hoạch này; bỏ giới hạn 40 KB mỗi bài, độ dài linh hoạt theo mạch bài; hai bài mới đọc khối lượng và chỉ báo kỹ thuật; biểu đồ nến Nhật theo Nison chương 3; hình vẽ được đường trung bình, dải Bollinger, RSI; hình lớn đọc được trên điện thoại. Mọi việc giai đoạn này đã xong, chỉ còn chờ người dùng duyệt.
