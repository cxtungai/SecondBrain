# Nhật ký cập nhật quy trình SEO/GEO

Mỗi lần tối ưu được điều gì mới thì thêm một mục ở **đầu** danh sách: ngày, đổi gì, vì sao, bằng chứng. Quy trình (`SKILL.md`, `references/`) luôn là bản mới nhất; nhật ký cho biết vì sao nó thành ra như vậy.

## 2026-11-30 — Bản 1.5: đối chiếu sơ đồ "SEO hiện đại" 5 nhánh; viết đứng ở chỗ người đọc

**Người dùng đưa** sơ đồ "Modern SEO Cluster" (SEO, AEO, GEO, AIO, SXO, mỗi nhánh 5 mục) và nhờ xem xét tích hợp.

- **Đánh giá:** dùng làm danh sách kiểm, không tách thành 5 quy trình. AEO, GEO, AIO trùng nhau phần lớn, và Google nói tối ưu cho AI vẫn là SEO. Bảng đối chiếu 25 mục với các giai đoạn nằm trong `SKILL.md`, mục "Năm nhánh".
- **Đã có:** SEO kỹ thuật, on-page, thẩm quyền chủ đề, câu hỏi thường gặp, trích dẫn cho AI, ý định tìm kiếm.
- **Thêm vào quy trình:** đo tốc độ trang bằng PageSpeed Insights mỗi tháng (`references/do-luong.md`, mục 4).
- **Chờ người dùng:** `sameAs` cho tác giả / thương hiệu (cần trang hồ sơ công khai), công cụ thống kê người đọc (cần quyết về quyền riêng tư).
- **SXO qua cách viết** (người dùng dặn cùng ngày, AGENTS.md mục "Giọng viết và góc nhìn người đọc"):
  - viết bằng giọng của người đã học và hiểu, không kể "tác giả X nói", không trích nguyên văn câu tiếng Anh;
  - chỗ trỏ "xem mục … bên dưới" thành liên kết bấm nhảy tới mục (`[[#Tên mục]]`);
  - trang công khai không nói kho còn thiếu bài: liên kết tới bài chưa có chỉ hiện tên, ẩn "Câu hỏi còn mở", ẩn số bài còn thiếu (chương trình tự làm).
- **Sửa `../research/references/geo.md`:** bỏ mẹo "trích ngắn nguyên văn tài liệu gốc". Bài GEO 2024 thấy câu trích giúp được AI nhắc tới nhiều hơn, nhưng người dùng muốn giọng của kho. Theo nguyên tắc 1, cách trình bày theo ý người dùng đứng trên mẹo GEO, miễn không mất nguồn: chỗ dẫn `[n]` vẫn giữ.

## 2026-11-29 — Bản 1.4: chỉ phân tích kỹ thuật, bỏ câu hỏi về thị trường và pháp lý

**Người dùng dặn:** phân tích vàng, cổ phiếu hay crypto đều là đọc biểu đồ nến; không quan tâm đặc điểm từng thị trường (ngày nghỉ, giờ mở, đóng cửa); bỏ hẳn pháp lý Việt Nam; tập trung phân tích kỹ thuật và ưu tiên tài liệu quốc tế.

- **Bỏ** hai bản nháp `price-action-thi-truong-vang`, `price-action-thi-truong-crypto`, kèm câu hỏi thường gặp "Sàn crypto nào được cấp phép ở Việt Nam?".
- **Nhóm "Theo thị trường"** trong `tu-khoa/price-action.md`: các câu "price action xauusd / crypto / bitcoin" được trả lời bằng một đoạn trong ghi chú `price-action` (theo Volman, nguyên lý dùng chung cho mọi thị trường) và bằng ví dụ giá vàng, Bitcoin. Câu hỏi pháp lý ("sàn crypto được cấp phép", "có hợp pháp không") đánh dấu **không làm**.
- **Quy tắc chung:** gợi ý tìm kiếm về pháp lý, giờ giao dịch, sàn của một thị trường không thành câu hỏi thường gặp hay việc cần nghiên cứu, dù nhiều người tìm.

## 2026-11-29 — Bản 1.3: câu hỏi người đọc theo thị trường vàng và crypto

**Người dùng nhờ:** áp dụng Price action cho vàng và crypto, không chọn cổ phiếu làm hướng nghiên cứu; đưa các bổ sung vào workflow của dự án.

- **Tra gợi ý tìm kiếm theo thị trường** bằng `scripts/goi-y-tim-kiem.mjs` với các cụm "price action vàng / xauusd / gold", "price action crypto / bitcoin / coin / forex", "sàn crypto", "giao dịch crypto", "buy stop". Kết quả ghi ở `tu-khoa/price-action.md`, nhóm "Theo thị trường".
- **Bằng chứng:** gợi ý cho vàng gần như chỉ có tiếng Anh ("price action xauusd", "price action gold trading pdf"); crypto có câu tiếng Việt ("price action trong crypto") và rất nhiều câu về sàn ở Việt Nam ("sàn crypto nào được cấp phép ở việt nam", "giao dịch crypto có hợp pháp không", "sàn crypto việt nam khi nào hoạt động"); lệnh: "buy stop khác gì buy limit".
- **Dùng vào nội dung:** câu hỏi thường gặp của `price-action-thi-truong-crypto` ("Sàn crypto nào được cấp phép ở Việt Nam?") và `cac-loai-lenh-giao-dich` ("Buy Stop và Buy Limit khác nhau thế nào?") lấy từ các gợi ý này.
- **Chưa làm:** số lượt tìm (Semrush) cho các cụm vàng, crypto; hạn 5 lượt mỗi ngày đã dùng hết trong ngày.

## 2026-11-29 — Bản 1.2: tra câu hỏi người đọc trước khi viết câu hỏi thường gặp

**Người dùng nhờ:** tìm thống kê các câu hỏi, thắc mắc của người đọc về Price action để làm từ khoá SEO/GEO. Người dùng cũng thấy bài lặp ý ("là gì" ở đầu bài, giữa bài và trong câu hỏi thường gặp).

- **Thêm bước** ở Giai đoạn 4: tra gợi ý tìm kiếm của Google, Google Trends Việt Nam và trang kết quả Google trước khi viết câu hỏi thường gặp hay chọn bài SEO. Kết quả lưu ở `tu-khoa/<chủ đề>.md`.
- **Thêm script** `scripts/goi-y-tim-kiem.mjs`: lấy gợi ý tìm kiếm tiếng Việt cho một từ khoá.
- **Quy tắc mới:** câu hỏi thường gặp chỉ gồm câu người đọc thật sự tìm; không hỏi lại điều mà câu mở bài hay tiêu đề mục đã trả lời.

**Bằng chứng** (`tu-khoa/price-action.md`):

- Trends Việt Nam 5 năm: "price action pdf" 100, "what is price action" 69, "price action là gì" 39, "price action forex" 27, "bob volman" 17, "price action scalping" 8.
- 370 gợi ý của Google, 66 cụm tiếng Việt.

**Bài học:**

- Công cụ miễn phí của Ahrefs bị chặn khi tra; Bing Keyword Research cần đăng nhập. Công cụ miễn phí của Semrush cho số lượt tìm ở Việt Nam mà không cần tài khoản (5 lần mỗi ngày): "price action" 880/tháng, "price action là gì" 210. Công cụ của Traffic Think Tank không chọn được quốc gia.
- Chạy script gợi ý xong mà mở Google Trends ngay thì bị lỗi 429 (hỏi quá nhiều). Chờ vài phút là mở lại được.
- Ở Việt Nam, ba truy vấn đã thử không có hộp "Mọi người cũng hỏi". Cụm "Tìm kiếm liên quan" và tổng quan AI có ích hơn.

## 2026-11-26 — Bản 1.1: kiểm chứng bằng tài liệu gốc khi viết ghi chú tri thức SEO/GEO

**Đọc hướng dẫn chính thức của Google** "Optimizing your website for generative AI features on Google Search" (2026), rút ra 4 điều:

- **Thêm bước:** kiểm **Cài đặt → Search generative AI = Include** trong Search Console.
- **Đo lường:** thêm báo cáo **Generative AI performance**.
- **Sửa `geo.md`:**
  - Google đúng là nói không cần chia nhỏ bài cho AI. Trước đây ý này mới chỉ được thuật lại, nay đã thấy trong văn bản gốc.
  - Google Search bỏ qua `llms.txt`, nên giữ file này chỉ để phục vụ AI agent khác.
- **Phản biện:** bài tổng quan GEO 2026 (Martinez, bản thảo) cho rằng mức tăng "tới 40%" chỉ đúng khi trang đã được lấy vào câu trả lời. Vì vậy ưu tiên **được lập chỉ mục và nội dung đúng chủ đề** trước các mẹo viết.

## 2026-11-26 — Bản 1 (trang Second Brain đầu tiên)

**Nghiên cứu repo:** đã đọc claude-seo, geo-seo-claude, marketingskills (ai-seo), AutoGEO, GEO (Princeton, KDD 2024), squirrelscan, geo-optimizer. Kết luận: không cài nguyên bộ nào, chỉ lấy quy tắc. Nguồn ghi ở `../research/NGUON.md`.

**Kiểm tra web thật, thấy 4 lỗi:**

1. Không trang nào có canonical: template có chỗ nhưng chương trình chưa điền.
2. `robots.txt` không có tác dụng vì web nằm trong thư mục con. Bằng chứng: `/robots.txt` ở gốc tên miền trả 404.
3. Trang chủ thiếu JSON-LD; tác giả để trống nên `author: null`.
4. Không có ảnh chia sẻ (og:image, thẻ X/Twitter).

**Đợt 1, kỹ thuật** (commit `ac0dee1`):

- thêm canonical, `og:url`, `og:image` 1200×630, `twitter:card`, `article:*_time`;
- JSON-LD: WebSite + Organization ở trang chủ; Article có author (tên thương hiệu khi trống), publisher, image;
- thêm `feed.xml`;
- `robots.txt` nêu tên bot AI, lặp đủ quy tắc theo RFC 9309;
- thêm chỗ điền mã xác minh Google/Bing trong `cau-hinh.yml`.

Bằng chứng: quét 36 trang dựng thử, JSON-LD hợp lệ, 0 trang công khai thiếu canonical. Web thật đã kiểm sau khi đăng.

**Đợt 2, nội dung:**

- `./sb seo` có thêm 8 gợi ý GEO về cấu trúc (đoạn mở đầu, mục tự đứng được, đoạn quá dài, cấp tiêu đề, dẫn nguồn, mục giới hạn, các bước, trích nguyên văn);
- thêm hướng dẫn `research/references/geo.md`;
- người dùng dặn: tri thức đứng trên SEO/GEO.

**Đăng ký** (người dùng làm, agent hướng dẫn; commit `42f142c` gắn mã Google):

- Google Search Console, kiểu Tiền tố URL: đã xác minh, đã yêu cầu lập chỉ mục trang chủ;
- Bing: đã Import từ Google Search Console;
- Brave: đã hướng dẫn gửi.

**Tự động** (commit `0c0fb3e`):

- job `sau-khi-dang`: chạy `kiem-tra-web.mjs`, rồi `indexnow.mjs`;
- lần chạy thật đầu tiên xanh;
- gửi tay 22 trang cho IndexNow, nhận mã 202.

**Bài học:**

- Luôn kiểm trên web thật, đừng chỉ đọc template.
- Web nằm trong thư mục con thì phải gửi sitemap qua Search Console.
- Lần đầu có khoá IndexNow phải gửi tay toàn bộ web.
- Bing cần địa chỉ sitemap đầy đủ.
- Google không có API hợp lệ để yêu cầu lập chỉ mục bài thường.
