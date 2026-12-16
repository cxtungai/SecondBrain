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

## 2026-11-30 — Giọng viết của kho, chỗ trỏ trong bài, trang công khai không nói chỗ thiếu

- **Lỗi:** bài viết như bản tóm tắt sách ("Theo Brooks…", "Wyckoff viết…", câu trích tiếng Anh), chỗ trỏ là chữ thường ("xem mục … bên dưới"), và thân bài nói với người đọc "kho chưa có bài riêng", "chưa đọc được sách gốc". Liên kết tới bài chưa có hiện gạch đỏ kèm chữ "Chưa có ghi chú này".
- **Nguyên nhân gốc:** quy tắc "Ai nói?" (giữ tên người nói) bị áp cho mọi câu, không chỉ cho ý kiến; quy tắc "trích ngắn nguyên văn tài liệu gốc" của GEO; và ghi chú biên tập (việc cần làm) trộn vào thân bài vì chương trình hiện mọi thứ như nhau cho người đọc lẫn người biên tập.
- **Cách sửa:** AGENTS.md mục "Giọng viết và góc nhìn người đọc"; tự kiểm 2 đổi thành "Ý kiến còn là ý kiến không?" (giọng của kho nhưng giữ chữ rào "ước tính", "có trường phái"). Chương trình: `[[#Tên mục]]` thành liên kết nhảy tới mục; trang công khai ẩn "Câu hỏi còn mở", liên kết tới bài chưa có chỉ hiện chữ, thẻ lộ trình không hiện "bài còn thiếu"; `./sb check` nhắc câu "chưa có bài", câu "xem mục … bên dưới", `[[#…]]` sai tên, liên kết tới bài chưa có mà thiếu nhãn; `./sb seo` đếm chỗ "Theo X / X viết / câu trích tiếng Anh".
- **Lưu ý khi đổi tên mục:** hình minh hoạ (`minh-hoa/<slug>.md`) gắn theo tên mục, và `[[slug#Tên mục]]` ở bài khác trỏ theo tên mục. Đổi tên mục thì sửa cả hai; đổi số trong ví dụ thì vẽ lại hình (ví dụ Xu hướng giá: 100 → 3.800 USD, đổi tuyến tính các giá trong khối ```nen).
- **Lưu ý file CRLF:** script quét nội dung phải đổi `\r\n` thành `\n` trước khi tách frontmatter bằng `\n---\n`, nếu không file CRLF (ho-tro-va-khang-cu, mau-hinh-nen, bieu-do-nen-nhat) bị bỏ sót mà không báo lỗi.
- **Bằng chứng:** task `secondbrain-20261130001451-689f0f70`; `cargo test` 32/32 (test `trang_cong_khai_khong_noi_cho_thieu`, `render_links`); `./sb check --inbox` 0 lỗi, 0 cảnh báo; `./sb seo` chỉ còn ghi chú so sánh trường phái có tên tác giả (đúng quy tắc: "ai nói gì" là nội dung).

## 2026-11-30 — Ba cấp xu thế của Dow theo cách gọi của người dùng

- **Việc:** người dùng gửi ảnh câu "ba cấp: chính, thứ cấp và hằng ngày", kèm cách hiểu "cấp 1 (chính), cấp 2 (điều chỉnh), cấp 1 tiếp diễn (nếu phá đỉnh)" và ý ghép "Wyckoff với Dow thì cấp 2 thường là tích luỹ hoặc phân phối".
- **Đối chiếu sách gốc trước khi viết** (Hamilton 1922, bản txt ở distantreader): tr. 142 ghi ba cấp là chính, thứ cấp, hằng ngày, nên cấp thứ ba vẫn là "dao động hằng ngày"; "cấp 1 tiếp diễn" là bước sau nhịp cấp 2, dựa trên định nghĩa tăng và giảm ở tr. 32. Ý ghép của người dùng thì trùng với chính tr. 143: việc quay lại xu thế chính thường được báo trước bằng một đường tích luỹ (thị trường tăng) hay phân phối (thị trường giảm). Quy tắc chung ghi ở AGENTS.md, đoạn "Ý người dùng gửi vào bài".
- **Số trang trong bản txt của Hamilton:** dòng tiêu đề trang ("SECONDARY SWINGS 143", "144 THE STOCK MARKET BAROMETER") đứng ở đầu trang, nên chữ đứng trước dòng "144 …" thuộc trang 143. Bài Xu hướng giá từng ghi câu ở tr. 143 thành tr. 144; đã sửa.
- **Git Bash đổi đường dẫn:** `BASE_PATH=/SecondBrain ./sb build` thành `C:/Program Files/Git/SecondBrain`. Thêm `MSYS_NO_PATHCONV=1` thì `--out /c/Users/…` lại thành `C:/c/Users/…` (lần này tạo nhầm thư mục `C:\c`; lệnh xoá bị chặn, để người dùng tự xoá). Cách đúng: `MSYS_NO_PATHCONV=1 BASE_PATH=/SecondBrain ./sb build --out 'C:/Users/…'`, hoặc chạy trong PowerShell.
- **Bằng chứng:** `./sb check --inbox --verbose` 0 lỗi, 0 cảnh báo; bản dựng thử có 30 liên kết `[[#…]]` và 22 liên kết `[[slug#…]]` trên 6 trang đều có đích; hình nến mới không có nhãn đè nhau, trang không tràn ngang ở khổ 375 px.

## 2026-11-30 — Lấy tài liệu từ nhóm Telegram

- **Việc:** người dùng nhờ vào một link nhóm Telegram kín để lấy tài liệu. Link đó trỏ tới cả một chủ đề (khoảng 90 tệp), không phải một tin nhắn.
- **Lỗi:** khi agent lướt danh sách tệp để ghi tên, Telegram Desktop tự tải khoảng 70 tệp (mọi tệp dưới giới hạn tự tải) vào `Downloads\Telegram Desktop` mà chưa hỏi người dùng. Đã báo lại cho người dùng.
- **Cách tránh:** trước khi lướt danh sách tệp trong Telegram, hỏi người dùng hoặc nhờ họ tắt tự tải tệp. Cách mở link, cách chấm nguồn và quy tắc không dùng sách lậu: `.claude/skills/research/references/truy-cap-nguon.md`, mục "Tài liệu trong nhóm Telegram của người dùng".
- **Không ghi link, mã nhóm hay tên nhóm kín vào repo** (repo công khai): lần đầu ghi bài học này có kèm link nhóm, lệnh đẩy lên bị chặn vì lộ thông tin riêng.
- **Lần xin quyền đầu tiên bị tính là từ chối** vì người dùng không ở máy để bấm Allow; xin lại khi họ nói đã sẵn sàng thì được.

## 2026-11-30 — Thêm mục mới vào bài dài: kiểm kích thước ngay

- **Lỗi:** thêm mục "Ghép Wyckoff với lý thuyết Dow" làm bài `ket-hop-price-action-voi-phuong-phap-khac` lên 41,5 KB, vượt giới hạn 40 KB, và đã đẩy lên mà không ai báo. `./sb check` không kiểm kích thước; chỉ `.harness/checks/check_repo_size.mjs` (bước `verify` của harness) mới kiểm.
- **Cách tránh:** sửa bài dài mà không chạy harness thì chạy thêm `node .harness/checks/check_repo_size.mjs`. Gần 40 KB thì bỏ chỗ lặp ý (vd. kịch bản đã có ở bài tập thì chỉ trỏ tới) hoặc tách bài con; bài này đã ghi việc tách vào "Câu hỏi còn mở".

## 2026-12-01 — Cập nhật Price action bằng tài liệu người dùng gửi

- **Việc:** lấp các chỗ "chưa đọc được tài liệu gốc" của Price action và bài con bằng sách trong thư viện `.claude/skills/research/references/thu-vien-ptkt.md` (Nison bản lược dịch, Schabacker 1932); viết bài mới `mau-hinh-gia-co-dien`.
- **Lỗi YAML:** giá trị không đặt trong ngoặc kép mà chứa ": " (`author: Richard W. Schabacker (biên tập tái bản: Donald Mack)`) làm cả bài không được đọc; `./sb check` báo "mapping values are not allowed … line 9" và bài biến mất khỏi kho (các bài khác báo liên kết tới bài chưa có). Số dòng trong lỗi YAML tính từ dòng ngay sau `---`, nên dòng thật trong file là số đó cộng 1. Cách tránh: trong `sources`, giá trị nào có dấu ":" thì đặt trong ngoặc kép, hoặc viết lại không dùng ":".
- **Script sửa nhiều chỗ:** viết script ra tệp trong scratchpad bằng công cụ Write rồi chạy `node <tệp>`; heredoc dài chứa backtick và ngoặc kép trong Git Bash từng bị lỗi "unexpected EOF". Mỗi lần thay phải kiểm chuỗi cũ có trong tệp (ném lỗi nếu không), và bỏ `\r` trước khi so (tệp CRLF).
- **Đổi ví dụ cổ phiếu sang vàng, Bitcoin** (quy tắc ở AGENTS.md, mục Hướng nghiên cứu): ví dụ và bài tập cũ của `mau-hinh-nen`, `ho-tro-va-khang-cu` còn dùng giá cổ phiếu tính bằng đồng; đã chia 10 thành USD/ounce và vẽ lại khối `nen` tương ứng trong `minh-hoa/`. Bài khác còn ví dụ cổ phiếu thì sửa khi đụng tới.
- **Bằng chứng:** task `secondbrain-20261201000227-ccc95aaf`; `./sb check --inbox` 0 lỗi; `verify` qua cả 5 bước (check, build, cargo test, kích thước, test harness).

## 2026-12-04 — Hình minh hoạ nến cho bài trading (pha, khối lượng, Wyckoff)

- **Việc:** người dùng dặn "để học hiệu quả cần có cả hình ảnh trực quan". Đã thêm vào khối `nen` (`src/nen.rs`): dải `pha i-j Nhãn`, số thứ 5 là khối lượng, nhãn `^`/`_`, tự thu hẹp hình trên 22 nến. Viết bài mới `cau-truc-wyckoff`; thêm khoảng 25 hình cho 6 bài.
- **(Quy tắc 40 KB đã bỏ cùng ngày, xem mục dưới.) Bài chạm 40 KB thì tách, đừng nhồi:** `ket-hop-price-action-voi-phuong-phap-khac` đã ở 40,8 KB nên không thêm được chữ cho các sự kiện Wyckoff mà hình cần. Đã chuyển bảng sự kiện và năm pha sang bài riêng, để lại một đoạn tóm tắt kèm liên kết, rồi sửa các liên kết `[[…#Đọc giai đoạn bằng khối lượng]]` ở bài khác. Hình chỉ được dùng tên sự kiện đã có trong bài, nên phải có chữ trước rồi mới vẽ.
- **`sed` thay một dòng nến theo nội dung có thể trúng hình khác** có cùng 4 con số (đã gắn nhầm nhãn "Phá vỡ thất bại" vào hình "Cách xác định"). Khi sửa một cây nến, thay theo số dòng sau khi `grep -n`, hoặc kiểm `grep -n` ngay sau khi thay.
- **Nhãn bị che:** nhãn dưới một nến trong đoạn đang giảm bị thân nến kế tiếp đè; nhãn sát đường `ngang` bị gạch qua. Phải xem tận mắt trên bản xem trước (`preview_start` cấu hình `ban-lam-viec`, rồi `zoom` từng hình) mới thấy; `./sb check` không bắt được.
- **Bằng chứng:** task `secondbrain-20261204000814-c00eebc1`; `cargo test` (test `nen`), `./sb check --inbox` 0 lỗi, 31 hình trên 6 trang không có khung lỗi.

## 2026-12-04 — Cấu trúc bài viết chuẩn, hình cho cả chủ đề Price action

- **Việc:** người dùng dặn "đang làm về price action… làm hết đi. Mục tiêu hiện giờ là build được 1 cấu trúc bài viết và lấy price action là chủ đề mẫu". Đã thêm khoảng 65 hình cho mọi bài trong lộ trình Price action (trừ ghi chú `fact`, `source` chỉ có số liệu, chữ), ghi bảng "Cấu trúc bài viết chuẩn" vào AGENTS.md, thêm chỗ đặt hình và mục "Ý chính cần nhớ", "Câu hỏi còn mở" vào template `concept`, `framework`.
- **Dò mục thiếu hình bằng script, không đọc tay:** `.claude/skills/research/scripts/kiem-hinh.mjs --chu-de price-action` liệt kê từng mục và số hình; mục nào chỉ có chữ hay phép tính thì để trống có chủ ý.
- **Dò nhãn bị đè bằng `getBBox()` trong trình duyệt** (`.claude/skills/research/scripts/do-nhan-de.js`): lần đầu bắt được 19 hình lỗi, kể cả hình cũ từ các phiên trước mà mắt không thấy. Lỗi hay gặp: nhãn dưới nến trong đoạn giảm bị nến sau đè; nhãn ở nến cuối tràn sang chữ của đường `ngang`; nhãn trên cây nến cao nhất đè tên pha (đã nới khoảng trên dải pha trong `src/nen.rs`: lề trên 50, tên pha ở `top - 14`).
- **Sửa nhãn trong đúng một khối hình:** tìm khối theo dòng `ten:` rồi mới thay bên trong (`sua-nhan.js` trong scratchpad); thay theo chuỗi trên cả tệp đã từng trúng hình khác.
- **Đổi ví dụ còn dùng cổ phiếu, tiền đồng khi đụng tới:** `quan-ly-rui-ro-giao-dich` (ví dụ áp dụng, câu 1, câu 4) đổi sang Bitcoin, vàng; ví dụ của chính tác giả (Elder: cổ phiếu 40 USD) giữ nguyên.
- **Bằng chứng:** 134 hình trên 15 trang, 0 khung lỗi, bộ dò không còn báo nhãn đè; `./sb check --inbox` 0 lỗi; `verify` của harness.

## 2026-12-04 — Bỏ giới hạn 40 KB mỗi bài

- **Việc:** người dùng hỏi giới hạn 40 KB là của GitHub hay do agent đặt. Thực ra đây là quy tắc một phiên Claude tự đặt ngày 2026-11-25 (commit 9d1534d), không phải giới hạn của GitHub (GitHub cảnh báo ở 50 MB, chặn ở 100 MB mỗi file). Người dùng dặn: "không giữ cố định, cần linh hoạt để giữ bài viết thành một mạch đủ ý".
- **Đã đổi:** `check_repo_size.mjs` không còn báo lỗi hay cảnh báo theo độ dài bài; bài trên 40 KB chỉ được nhắc (ℹ) đọc lại mạch bài. Giữ mức 300 KB mỗi file để chặn nhầm lẫn kiểu dán dữ liệu thô. Sửa theo: `AGENTS.md` ("Giữ kho nhẹ"), skill research, `KE-HOACH.md`.
- **Bài học:** con số do agent tự đặt thì ghi rõ là đề xuất của agent, để người dùng biết mà chỉnh; đừng trình bày như giới hạn kỹ thuật. Lý do tách bài phải là mạch nội dung (phần tự đứng được), không phải dung lượng.

## 2026-12-04 — Làm nốt kế hoạch: khối lượng, chỉ báo, nến Nhật, điện thoại

- **Việc:** người dùng: "xem plan làm đến đâu rồi làm nốt đi". Đã viết `doc-khoi-luong`, `chi-bao-ky-thuat`, bổ sung `bieu-do-nen-nhat` (Nison chương 2–3), sửa cách hiện hình trên điện thoại; đánh dấu xong trong `KE-HOACH.md`.
- **Hình chỉ báo tự tính, không tự gõ số:** thêm lệnh `tb`, `tbm`, `bb`, `rsi` vào `src/nen.rs` (tính từ giá đóng cửa như cách tính chuẩn: RSI của Wilder, dải Bollinger độ lệch chuẩn tổng thể). Để hình cho thấy đúng điều bài nói, viết chuỗi giá đóng cửa rồi tính thử RSI, dải Bollinger bằng một script nhỏ trước khi vẽ; RSI 9–14 trong vùng đi ngang ít khi chạm 30/70 vì làm trơn mạnh, nên hình vùng đi ngang dùng RSI 5. Số trong bài sửa theo số đã tính (vd. RSI 81 và 71 ở phân kỳ).
- **Điện thoại:** hình 30 nến trở lên bị thu còn khoảng một nửa, chữ khoảng 5px. Đã cho hình trên màn hình hẹp không thu nhỏ quá 3/4 cỡ gốc (`--w` trên thẻ svg, `min-width` trong CSS) và vuốt ngang trong khung hình; trang không bị tràn.
- **Bí danh chung chung gây gợi ý sai:** bí danh "Chỉ báo" làm `./sb check` gợi ý liên kết cho câu "chỉ báo được các trang" trong bài IndexNow (nghĩa "chỉ báo cho"). Bỏ bí danh một từ dễ trùng nghĩa thường.
- **Bằng chứng:** `cargo test` 33/33; `./sb check --inbox` 0 lỗi; bộ dò nhãn đè 0 lỗi trên 48 hình của 5 trang; xem tận mắt trên bản xem trước, cả khổ 375px.

- **2026-12-16 — thư mục không phải trạng thái duyệt:** 5 ghi chú mẫu `draft` từng lọt vào đầu ra công khai vì nằm ngoài `_inbox/`. Lọc `verified` khi dựng kho công khai và mục lục, trước khi nối liên kết. Kiểm thử `public_exports_require_verified_outside_inbox` bao gồm cả `outdated` và `verified` trong hàng chờ.
