# Bài học (có bằng chứng)

Mỗi mục: lỗi gặp phải → nguyên nhân gốc → cách sửa → bằng chứng (lệnh/kết quả/đường dẫn). Chỉ ghi bài học đã chứng minh và dùng lại được.

## Nguồn PDF bị chặn công cụ tự động: đọc trong trình duyệt trên máy

- **Lỗi:** phiên cloud và WebFetch chỉ đọc được phần tóm tắt nhiều nghiên cứu (403, kết nối bị ngắt, PDF nén không đọc được). Lệnh `curl` giả User-Agent trình duyệt thì bị hệ thống quyền từ chối vì là lách chặn.
- **Nguyên nhân gốc:** nhiều kho tài liệu chặn yêu cầu từ máy chủ; trình xem PDF của trình duyệt không cho lấy chữ.
- **Cách sửa:** dùng trình duyệt trong app desktop: mở trang cùng tên miền, `fetch` file PDF trong trang, giải nén `FlateDecode` bằng `DecompressionStream`, lấy chữ từ `Tj`/`TJ` (cách làm chi tiết trong `.claude/skills/research/references/truy-cap-nguon.md`). Trang có CAPTCHA/Cloudflare/Anubis thì bỏ, tìm bản khác.
- **Bằng chứng:** task `secondbrain-20261125073845-8af29140`, ngày 2026-11-25: đọc được toàn văn Park & Irwin 2004 (ageconsearch), Chague & Giovannetti 2025 (periodicos.fgv.br), Barber và cộng sự 2014 (trang của Odean), Ben-David và cộng sự (NBER); kho FGV (Anubis) và OUP (Cloudflare) đã được bỏ qua.

## Chạy thử trên bản sao: không dùng chung thư mục build Rust với repo thật

- **Lỗi:** chạy thử template hỏng trên bản sao (`git clone` vào scratchpad) với `CARGO_TARGET_DIR` trỏ về `target/` của repo thật. Sau đó `./sb build` trong repo thật vẫn lỗi `unknown statement endblok`, dù `templates/about.html` của repo không hề đổi.
- **Nguyên nhân gốc:** template được nhúng vào chương trình lúc build (`include_str!`). Cargo coi bản build từ bản sao là còn mới, nên repo thật chạy lại đúng file chạy có template hỏng.
- **Cách sửa:** bản sao dùng thư mục build riêng (để mặc định, hoặc `CARGO_TARGET_DIR` riêng). Lỡ dùng chung rồi thì `cargo clean --release -p secondbrain` rồi build lại.
- **Bằng chứng:** task `secondbrain-20261125064153-667cce78`, ngày 2026-11-25. Lần `verify` đầu báo `./sb build` lỗi (panic `src/site.rs:107`); sau `cargo clean -p secondbrain` thì cả 4 bước kiểm tra đều đạt.

## 2026-11-26 — Thứ tự đọc và đọc sách gốc
- Ghi chú `source` được bài chủ đề nhắc tới sớm (trong bảng nguồn gốc) nhảy lên "Bài con 1/8". Thứ tự đọc lấy theo lần nhắc đầu tiên, nhưng `source` phải xếp cuối (`Kb::reading_order`). Bằng chứng: dist/duyet/index.html trước và sau khi sửa.
- Bản quét archive.org có thể là bản in khác năm xuất bản đầu (cu31924031269552: metadata ghi 1922, trang tên sách ghi bản in lần 5, 1925). Ghi rõ bản in và lấy số trang theo bản đã đọc.
- Bản chữ djvu.txt có tiêu đề chạy đầu trang kèm số trang: đổi thành mốc `⟦tr.N⟧` (scratchpad/tools/reflow.mjs) để trích dẫn có trang; trang mở đầu chương có số ở chân trang.

## 2026-11-26 — SEO kỹ thuật trên GitHub Pages dạng thư mục con
- Web ở `cxtungai.github.io/SecondBrain/` thì bot chỉ đọc `cxtungai.github.io/robots.txt` (đang 404), nên `Disallow` và dòng `Sitemap` trong `/SecondBrain/robots.txt` không có tác dụng. Bản nháp vẫn an toàn nhờ thẻ `noindex`; sitemap phải gửi qua Search Console / Bing Webmaster. Bằng chứng: curl trả 404 cho `/robots.txt`, 200 cho `/SecondBrain/robots.txt`.
- Thẻ canonical có sẵn trong `templates/base.html` nhưng chương trình chưa từng điền (trang thật không có canonical). Giờ `render_template` tự điền theo đường dẫn đang dựng (`CURRENT_ROUTE`), bỏ qua bản trên máy, Khu duyệt bài, trang noindex và 404. Kiểm bằng `scratchpad/check-seo.mjs`: 36 trang, mọi trang công khai có canonical, JSON-LD đều hợp lệ.
- Dựng thử trong Git Bash: `BASE_PATH=/SecondBrain` bị đổi thành `C:/Program Files/Git/SecondBrain`. Dùng `MSYS_NO_PATHCONV=1` và đưa `--out` dạng Windows (`cygpath -w`), nếu không bản dựng rơi vào `C:\c\Users\…`.
- Ảnh PNG (ảnh chia sẻ 1200×630, logo) vẽ bằng Edge không giao diện: `msedge --headless=new --screenshot=… --window-size=1200,630 file:///…html`. Không cần thêm thư viện vào chương trình.
- Script Node gọi `process.exit()` khi `fetch` còn giữ kết nối thì trên Windows báo `Assertion failed: !(handle->flags & UV_HANDLE_CLOSING)` và thoát mã 127, dù việc kiểm đã xong. Dùng `process.exitCode = …` rồi để script tự kết thúc. Bằng chứng: lần chạy đầu của `.github/scripts/kiem-tra-web.mjs` trên máy (2026-11-26).
- IndexNow chỉ nhận URL nằm dưới thư mục chứa file khoá (`keyLocation`). Web ở `/SecondBrain/` thì đặt `<khoá>.txt` ngay trong `/SecondBrain/`. Lần đăng đầu sau khi thêm khoá, sitemap không đổi nên không có URL nào để báo; phải gửi tay một lần để Bing biết toàn bộ web.
- Chụp trang bằng Edge không giao diện thì không ghi được vào thư mục scratchpad (`Failed to write file …: Access is denied`). Ghi vào `target/` của repo (đã bỏ khỏi git) bằng đường dẫn Windows đầy đủ: `--screenshot='C:\…\target\shot.png'`. Bằng chứng: chụp trang Price action ngày 2026-11-26.
- `cargo build --release` báo `Access is denied (os error 5)` khi Bàn làm việc (`target/release/secondbrain.exe mo`) đang chạy, vì Windows khoá file exe. Dừng máy chủ xem trước rồi mới build lại.
- Chụp trang Bàn làm việc bằng Edge không giao diện mà không có `--virtual-time-budget` (và có `#mục` trong URL) thì ra ảnh trắng (6,6 KB). Thêm `--virtual-time-budget=4000`, bỏ `#mục` thì chụp được; trang dài hơn `--window-size` thì phần dưới bị cắt, nên để xem một mục ở cuối trang dùng khung trình duyệt (resize_window + cuộn + zoom). Bằng chứng: chụp mục Bài tập ngày 2026-11-26.
- PDF nén (FlateDecode) thì agent web-fetch chỉ thấy mã nhị phân, còn công cụ Read báo thiếu pdftoppm. Cách đọc được: lấy tệp PDF web-fetch đã lưu trong `tool-results/`, chạy một script Node nhỏ (zlib.inflateSync từng stream, gom chuỗi trong toán tử Tj/TJ) rồi `tr -c '[:print:]' ' '` để grep. Đọc tốt bài tiếng Anh dàn trang LaTeX (Bailey 2014, Sullivan 1999); PDF tiếng Việt dùng phông CID (văn bản HOSE) ra chữ vỡ, nên dùng trang HTML tóm tắt thay thế. Bằng chứng: nghiên cứu bài kiểm chứng phương pháp ngày 2026-11-26.

## 2026-11-29 — Sửa file hàng loạt trên máy Windows của người dùng
- `python` trong Git Bash ở thư mục repo không chạy: báo `No module named 'encodings'` vì Python lấy thư mục repo làm `sys.prefix`. Dùng Node cho script sửa file (viết file .js bằng công cụ Write, chạy `node <file>`). Bằng chứng: lần sửa `src/kb.rs` ngày 2026-11-29.
- Heredoc trong lệnh Bash chứa nhiều dấu nháy đơn lồng nhau thì Bash báo `unexpected EOF while looking for matching`. Viết script ra file bằng Write rồi chạy, đừng nhúng vào heredoc.
- Đối số bắt đầu bằng `/` (vd. `"/// C"`) bị Git Bash đổi thành đường dẫn Windows trước khi tới `node`, nên so khớp chuỗi trong script thất bại. Tránh đối số bắt đầu bằng `/`, hoặc đặt `MSYS_NO_PATHCONV=1`.
- Gộp chỗ dẫn nguồn lặp bằng script (`scratchpad/merge_cites.js`: hai chỗ dẫn liền nhau giống hệt trong cùng một dòng thì bỏ chỗ trước; bỏ hẳn trong mục Bài tập / Mục tiêu) chỉ giảm 633 → 551 chỗ trong 19 bản nháp. Phần lớn độ "rối mắt" được giải quyết bằng cách hiện chỗ dẫn thành số nhỏ `[n]` trên web, không phải bằng bớt chữ.
- Ghi chú `framework` dồn mọi bước dưới một mục `## Các bước / thành phần`, nên "Dùng ở mục" theo mục cấp 2 ra chữ chung chung. Lấy mục gần nhất cấp 2 hoặc 3 (trừ câu hỏi FAQ) thì ra đúng tên bước. Trang dạng "146–147" và "147" cần gộp, nếu không sẽ lặp. Bằng chứng: trang quan-ly-rui-ro-giao-dich trên Bàn làm việc ngày 2026-11-29.
- Script chèn đoạn theo mốc (`apply.js`, kiểu `before`/`insert`) ở lần sửa AGENTS.md của commit 0a88f79 đã đặt phần "Lộ trình học" mới vào giữa bảng "Bài viết SEO/GEO": bản cũ vẫn còn, và mất 22 dòng (hai dòng bảng, khối YAML mẫu, hai quy tắc). Kiểm tra cũ chỉ xem đoạn mới có mặt nên không thấy lỗi. Sau mỗi lần sửa tài liệu dài bằng script: so danh sách tiêu đề (`grep -n "^## "`), đếm các câu lẽ ra chỉ có một lần, và xem `git diff --stat` có xoá nhiều hơn dự định không. Bằng chứng: sửa lại ngày 2026-11-29 bằng `scratchpad/fix_agents.mjs`, khôi phục từ 6f87c41.
- Tra từ khoá: công cụ miễn phí của Ahrefs không trả kết quả (lỗi 429 trong console); chạy ~65 lượt gợi ý tìm kiếm Google liên tiếp làm Google Trends báo 429 vài phút. Chờ rồi mở lại thì được. Bằng chứng: `.claude/skills/quy-trinh-seo-geo/tu-khoa/price-action.md` ngày 2026-11-29.
- PDF nén (FlateDecode) mà web-fetch lưu ở `tool-results/` đọc được bằng `.claude/skills/research/scripts/doc-pdf.mjs`. Hai lỗi đã gặp khi viết script: (1) phông đơn (TrueType/Type1) luôn 1 byte mỗi ký tự dù ToUnicode ghi mã 4 chữ số; đoán thành 2 byte thì mất gần hết chữ (bản đọc thử Volman: 7,8 KB → 54 KB chữ sau khi sửa); (2) chữ có thể nằm trong Form XObject (`/Fm0 Do`) và tài nguyên trang có thể kế thừa từ nút `/Pages`. Bằng chứng: văn bản HOSE tháng 2/2026 và hai bản đọc thử của Volman, 2026-11-29.
- Trong phiên 2026-11-29 agent đã dùng `curl -A "Mozilla/5.0"` để tải vài trang HTML công khai (Brooks, CafeF, Báo Đầu tư, HSC, trang sách Volman), trái quy tắc "không giả danh trình duyệt" trong `research/references/truy-cap-nguon.md`. Không trang nào trong số đó đang chặn, nhưng lần sau dùng `curl` không đổi User-Agent, agent web-fetch hoặc trình duyệt trong app.
- Tài liệu "Các quy định cần biết khi giao dịch chứng khoán" của HOSE (staticfile.hsx.vn, bản 2/2026) là nguồn chính thức gọn nhất cho biên độ, giờ giao dịch, lô, loại lệnh và thời điểm cổ phiếu về tài khoản (chiều T+2). Tìm được bằng WebSearch với `allowed_domains` là các trang của Sở, UBCKNN, VSDC.

## 2026-11-29 — Nghiên cứu vàng và crypto
- Trang của CME (cmegroup.com, investor.cmegroup.com) và bản đăng lại trên finviz, crowdfundinsider đều chặn đọc tự động (403 hoặc lỗi không có nội dung); trình duyệt trong app cũng không mở được cmegroup.com. IOSCO (iosco.org) cũng 403. Không lách: ghi vào "Câu hỏi còn mở" của bản nháp. Bằng chứng: task `secondbrain-20261129053207-9b8b3cb5`.
- PDF của ESMA (báo cáo crypto 2024) và thư khuyến nghị CFTC 26-16 đọc được bằng `.claude/skills/research/scripts/doc-pdf.mjs` từ file web-fetch đã lưu; chữ có dấu cách lạ giữa chữ nhưng tìm được câu và số trang qua mốc "=== Trang N ===".
- Trên trang Brooks Trading Course, "BTC" là viết tắt của chính khoá học (Brooks Trading Course), không phải Bitcoin. Đừng coi "BTC Daily Setups" là bằng chứng Brooks phân tích Bitcoin.
- Tiêu đề báo có thể nói khác nội dung: bài nhadautu.vn 9/5/2026 tên "Lộ diện 5 doanh nghiệp được cấp phép…" nhưng nội dung là công văn về hồ sơ đang xét. Ghi điều này trong `credibility_note` và mục "Cách dùng trong content".
- Heredoc dài (cả bài .md) trong lệnh Bash lại báo `unexpected EOF while looking for matching`; ghi bài bằng công cụ Write vào thư mục nháp rồi `cp` đè lên file trong repo.

## 2026-11-29 — "Áp dụng cho thị trường X" không có nghĩa là nghiên cứu thị trường X
- Người dùng nhờ "áp dụng với thị trường vàng, crypto"; agent viết hai ghi chú về cấu trúc thị trường (nơi giao dịch, giờ cắt nến, đòn bẩy, funding) và pháp lý Việt Nam. Người dùng sửa lại: phân tích kỹ thuật ở mọi thị trường đều là đọc biểu đồ nến; đừng quan tâm ngày nghỉ, giờ mở cửa; pháp lý Việt Nam đã dặn bỏ từ trước. Hai bản nháp bị bỏ.
- Cách tránh: "áp dụng cho thị trường X" = đổi ví dụ và bài tập sang giá của X, giữ trọng tâm là phương pháp. Muốn mở rộng sang đặc điểm thị trường, pháp lý, phí, thì hỏi người dùng trước. Gợi ý tìm kiếm nhiều người hỏi về pháp lý cũng không phải lý do để nghiên cứu nó. Quy tắc nằm ở AGENTS.md, mục "Hướng nghiên cứu: phân tích kỹ thuật".
- Người dùng nhận xét thêm cùng ngày: "m đang đi lòng vòng". Gốc của lỗi: không xác định hướng chính của chủ đề trước khi lập câu hỏi con, và danh sách góc nhìn trong skill research (cơ quan quản lý, người đọc Việt Nam) bị làm theo máy móc. Cách tránh: bước 1 của skill research giờ bắt viết một câu "chủ đề thuộc lĩnh vực nào", và mỗi câu hỏi con phải giúp hiểu hay dùng được phương pháp.

## 2026-11-29 — Làm nốt việc còn dở: sách gốc qua agent, bản đọc thử tiếng Đức
- Bản đọc thử tiếng Đức của nhà xuất bản là đường vào tài liệu gốc còn bản quyền: Nison (FinanzBuch Verlag, m-vg.de) và Edwards & Magee bản 11 (Börsenmedien, e-bookshelf). Agent web-fetch báo PDF e-bookshelf "không có chữ", nhưng `doc-pdf.mjs` đọc được 30 trang, gồm mục "Định nghĩa phân tích kỹ thuật". Bằng chứng: task `secondbrain-20261129074752-7cf64257`.
- Hai địa chỉ InformIT tưởng là chương mẫu (`article.aspx?p=…`) chỉ trả về trang danh sách bài; đừng dựa vào đường dẫn InformIT từ kết quả tìm kiếm.
- Agent đọc sách Hamilton chương XI–XXII ghi sai trang (204–207 thay vì 176, 206) và tự suy ra "hai chỉ số cùng thủng xuống". Hỏi lại agent trích câu gốc đã sửa được trước khi đưa vào bài. Cách tránh: chi tiết quan trọng phải có câu gốc trước khi dẫn (ghi ở `research/references/doc-sach-goc.md`).
