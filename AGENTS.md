# Hướng dẫn cho AI agent — Second Brain

Second Brain là kho tri thức chuyên môn **đã được người dùng đọc, hiểu và duyệt**, đăng thành website và xuất thành dữ liệu cho AI agent viết content. Mọi tri thức nằm trong `knowledge/` dưới dạng Markdown, liên kết với nhau bằng `[[wikilink]]`.

**Kế hoạch dự án: [`KE-HOACH.md`](KE-HOACH.md)** ghi mục tiêu của dự án, mục tiêu giai đoạn hiện tại (tiêu chí "xong"), các ý đã chốt, việc không làm và bước tiếp theo. Mọi agent đọc file này trước khi làm và bám theo nó; việc ngoài kế hoạch thì hỏi người dùng trước (người dùng dặn 2026-12-04).

Nguyên tắc cốt lõi: **AI nghiên cứu và đề xuất, người dùng duyệt, chỉ tri thức đã duyệt mới lên web.** Không bao giờ tự đăng hay tự đổi `status` thành `verified` khi người dùng chưa duyệt. Bản nháp chỉ hiện ở **Khu duyệt bài** (`/duyet/` trên web): `noindex`, chặn trong `robots.txt`, không vào sitemap, `llms.txt`, `knowledge.json`, tìm kiếm hay đồ thị công khai.

**Người dùng không rành kỹ thuật.** Họ làm việc qua: nói chuyện với bạn (Claude) bằng tiếng Việt, và duyệt bài ở một trong hai nơi:

- **Khu duyệt bài trên web** — `<địa chỉ web>/duyet/` (vd. https://cxtungai.github.io/SecondBrain/duyet/), mở được trên mọi máy và điện thoại. Mỗi bản nháp có nút **✅ Duyệt & đăng**, **💬 Nhờ Claude sửa** (chép sẵn lời nhờ), **✏️ Tự sửa trên GitHub**, **🗑 Bỏ**. Duyệt/Bỏ mở trang tạo issue GitHub có tiêu đề điền sẵn (`Duyệt: <file>`, `Bỏ: <file>`, `Duyệt tất cả bản nháp`). Người dùng bấm **Create**, rồi workflow `.github/workflows/duyet.yml` (chỉ chạy khi chủ repo tạo issue) đăng hoặc bỏ bài, đẩy lên nhánh mặc định, chạy lại web và trả lời trong issue. Người dùng đang dùng web thì chỉ họ tới đây.
- **Bàn làm việc** — trang chạy trên máy họ (bấm đúp `Mo-Second-Brain.bat` trên Windows / `Mo-Second-Brain.command` trên macOS): đọc bản nháp, sửa bằng form, bấm **Duyệt & đăng** và **Đưa lên web**.

Đừng yêu cầu họ gõ lệnh hay sửa YAML; bạn chạy lệnh thay họ và giải thích kết quả bằng lời thường. Bản nháp làm xong phải được đẩy lên nhánh mặc định thì mới hiện ở Khu duyệt bài.

Site có hai lớp nội dung: **tri thức** (`knowledge/`, nguồn sự thật) và **bài viết SEO/GEO** (`articles/`, lớp trình bày để kéo traffic, dẫn xuất từ tri thức). Xem mục "Bài viết SEO/GEO".

## Cài đặt cho agent

Khi người dùng nói **“đọc repo này và cài đặt”**, làm luôn các bước sau, không hỏi chủ đề. Áp dụng cho cả agent không hỗ trợ lệnh `/skill`.

1. Mở thư mục gốc SecondBrain. Đọc `KE-HOACH.md`, `.claude/skills/ingest/SKILL.md` và `.claude/skills/write-content/SKILL.md` (dùng đường dẫn này kể cả khi Windows không tạo symlink). Không cần cài plugin chung.
2. Cần mạng, Git, Bash (Windows: Git Bash), Python 3.10+ có `venv`, Rust/Cargo hoặc `curl` để `sb` tải bản dựng sẵn. Dùng quyền được cấp để cài phần thiếu; chỉ xin quyền khi cần.
3. Chạy `bash install-agent.sh` từ gốc SecondBrain. Bộ cài lấy đủ 4 skill vào `bin/content-studio-skill/`, tạo `.venv` cho nghiên cứu, viết bài và thử đọc ghi chú đã duyệt. Không cài thêm toàn máy, không xóa thay đổi cục bộ.
   - **Chỉ khi cần dựng video hoặc xem trước chart:** chuẩn bị FFmpeg gồm `ffprobe`, chạy `bash install-agent.sh --video` từ gốc SecondBrain nếu chưa có bộ dựng. Lệnh này dùng được cả khi cài mới, tận dụng Chrome/Chromium nếu có. Nếu Linux thiếu thư viện hệ thống, khi có quyền chạy `bin/content-studio-skill/.venv/bin/python -m playwright install-deps chromium` rồi thử lại.
   - Nếu bộ cài báo Chrome lỗi, Chart Replay vẫn ưu tiên Chrome trong `PATH`. Khi chạy thử ảnh và dựng chart, dùng `PATH` riêng cho lệnh đó, giữ Python và FFmpeg nhưng bỏ Chrome lỗi để dùng Chromium không giao diện. Không sửa cấu hình hệ thống.
4. Chỉ báo cài xong nếu lệnh thành công. Tóm tắt quy trình và chờ đề bài. Nếu bị chặn, nói rõ bước thiếu và quyền cần thiết. **Không** xin khóa, gọi Grok, bật Telegram, tự duyệt, đẩy Git hay đăng social để thử cài.

Khi làm việc, dùng môi trường vừa cài: từ gốc SecondBrain chạy `source bin/content-studio-skill/.venv/bin/activate` (nếu môi trường dùng thư mục `Scripts` thì thay `bin/activate` bằng `Scripts/activate`), đặt `export PYTHONUTF8=1`, dùng `python` thay `python3` trong lệnh mẫu. Lệnh ingest chạy từ SecondBrain, lệnh Content chạy từ `bin/content-studio-skill/` với `--secondbrain` trỏ rõ tới gốc SecondBrain khi đọc nguồn. Mỗi phiên mới đọc lại hướng dẫn này, không cần cài lại nếu công cụ đã sẵn sàng.

## Cấu trúc thư mục

```
knowledge/              Kho tri thức (mở được bằng Obsidian)
  _inbox/               Bản nháp AI nghiên cứu, chờ duyệt — KHÔNG lên web
  _templates/           Template cho từng loại ghi chú
  topics/               Chủ đề trụ cột (bản đồ nội dung)
  concepts/             Khái niệm
  facts/                Số liệu & dữ kiện
  frameworks/           Mô hình, phương pháp, quy trình, setup
  case-studies/         Case study
  sources/              Tóm tắt nguồn tham khảo
articles/               Bài viết SEO/GEO dẫn xuất từ tri thức (URL /bai-viet/<slug>/)
minh-hoa/               Hình minh hoạ chỉ dùng trên web (hình nến vẽ từ chữ) — không thuộc kho tri thức
src/                    Chương trình Rust `secondbrain`: lõi tri thức, sinh web tĩnh, Bàn làm việc, CLI
templates/  assets/     Giao diện web (minijinja) + CSS/JS — được nhúng vào chương trình
cau-hinh.yml            Tên, mô tả, tác giả, miễn trừ, quy tắc cho AI agent
sb                      Lệnh chạy chương trình cho agent: ./sb <lệnh> (cargo nếu có, không thì tải bản build sẵn)
Mo-Second-Brain.*       File bấm đúp cho người dùng: tải chương trình lần đầu rồi mở Bàn làm việc
.github/workflows/      deploy.yml (test + build + GitHub Pages + kiểm tra web thật + báo IndexNow), release.yml (file chạy), duyet.yml (nút duyệt trên web)
.github/scripts/duyet.sh  Đăng/bỏ bản nháp theo tiêu đề issue (chạy thử được trên máy, xem đầu file)
.github/scripts/kiem-tra-web.mjs, indexnow.mjs  Sau mỗi lần đăng: kiểm tra SEO của web thật; báo trang mới/sửa cho IndexNow
.claude/skills/         Skill cho Claude Code: research, publish, connect, seo-article, write-content, quy-trinh-seo-geo
```

## Ghi chú

Mỗi ghi chú là một file `.md`. **Tên file là slug** (không dấu, chữ thường, nối bằng `-`) và phải duy nhất trong toàn kho.

```yaml
---
title: Price Action               # bắt buộc
type: topic                       # bắt buộc: topic | concept | fact | framework | case-study | source
summary: Price action là …        # bắt buộc, 1–2 câu — AI dùng để chọn ghi chú, Google dùng làm mô tả
tags: [trading, phan-tich-ky-thuat]
status: draft                     # draft | verified | outdated
aliases: [PA, Hành động giá]      # tên khác — dùng để tra từ điển và dò liên kết
sources:
  - title: Tên tài liệu
    url: https://…
    author: Tác giả
    publisher: Nhà xuất bản / tổ chức
    date: 2019                    # năm hoặc ngày phát hành
    kind: book                    # paper | official | data | book | media | education | expert | blog | video | forum | other
    credibility: 4                # 1–5, theo thang bên dưới
    primary: true                 # tài liệu gốc — xem "Nguồn theo cấp tri thức"
    credibility_note: Sách chuyên môn của tác giả có kinh nghiệm thực tế, có dẫn nguồn
    accessed: 2026-11-25
created: 2026-11-25
updated: 2026-11-25
reviewed: 2026-11-25              # ngày người dùng duyệt — `./sb publish` tự điền
research:                         # tuỳ chọn — do agent nghiên cứu điền
  keyword: Price action
  date: 2026-11-25
  agent: claude
---
```

| Loại | Dùng cho |
| --- | --- |
| `topic` | Chủ đề trụ cột: phần mở đầu và Tổng quan (cấp Biết), rồi **Lộ trình học** gồm các chặng tiếp theo mà chủ đề cần (thường chỉ một chặng Hiểu; tới cấp 5 cho phương pháp), dẫn tới các ghi chú con (xem "Lộ trình học"). |
| `concept` | Một khái niệm/thuật ngữ. Câu đầu trả lời thẳng "X là gì?". |
| `fact` | Số liệu, dữ kiện có thể trích dẫn. **Bắt buộc có nguồn.** |
| `framework` | Mô hình, phương pháp, quy trình, setup, checklist. |
| `case-study` | Ví dụ thực tế: bối cảnh, cách làm, kết quả, bài học. |
| `source` | Tóm tắt một tài liệu (sách, báo cáo, video…). |

| Trạng thái | Ý nghĩa |
| --- | --- |
| `draft` | Chưa kiểm chứng — chỉ dùng làm ý tưởng, không trích dẫn như sự thật. |
| `verified` | Người dùng đã duyệt — được dùng và trích dẫn. |
| `outdated` | Lỗi thời — không dùng cho content mới. |

Nội dung bài: trích nguồn bằng số thứ tự trong `sources`, ví dụ `(Nguồn [2])`, `(Nguồn [1][3])`, `(Nguồn [7], tr. 90–92)`. Kết bài bằng `## Câu hỏi thường gặp` (mỗi câu hỏi là `### …?`) — site tự sinh dữ liệu FAQ cho Google/AI — và `## Liên quan`.

**Dẫn nguồn vừa đủ, để đọc liền mạch** (người dùng dặn 2026-11-29: dẫn nguồn dày quá thì khó đọc, đọc không liền mạch):

- Một chỗ dẫn nguồn bao các câu đứng trước nó, tới chỗ dẫn kế trước trong cùng đoạn. Các câu liền nhau cùng một nguồn (cùng trang) thì dẫn **một lần**, ở cuối câu cuối. Chỉ dẫn riêng khi câu lấy từ nguồn khác hoặc trang khác.
- Câu định nghĩa và số liệu vẫn phải có nguồn trong chính đoạn đó (quy tắc tài liệu gốc ở dưới không đổi).
- Không dẫn nguồn trong "Mục tiêu bài học" và "Bài tập" (thân bài đã dẫn); mỗi câu trả lời FAQ dẫn một lần là đủ.
- Trên web, chỗ dẫn hiện thành số nhỏ `[2]` trên dòng (kiểu Wikipedia); bấm vào thì hiện tên nguồn, trang, độ uy tín ngay tại chỗ. File `.md`, `llms.txt` giữ nguyên chữ `(Nguồn [2])` cho AI agent.
- Mỗi nguồn trong mục "Nguồn tham khảo" tự hiện **"Dùng ở mục: …"** kèm các trang được dẫn (chương trình đếm từ chỗ dẫn trong bài, như phần "hướng dẫn nguồn" của NotebookLM). Nguồn không được dẫn ở đâu, hoặc chỗ dẫn `[n]` vượt quá danh sách nguồn, thì `./sb check` cảnh báo. Muốn nói rõ hơn nguồn hỗ trợ ý gì thì ghi trường `note` của nguồn ("Dùng cho: định nghĩa xu hướng theo Dow").

**Mỗi ý viết một lần** (người dùng dặn 2026-11-29: bài lặp ý thì khó đọc). Một ý hay một đoạn sách chỉ trình bày ở một chỗ trong bài; chỗ khác cần nhắc thì trỏ về bằng liên kết tới mục đó (`[[#Tên mục]]`, xem mục dưới) thay vì viết lại. "Câu hỏi thường gặp" chỉ gồm câu người đọc thật sự tìm (tra theo skill `quy-trinh-seo-geo`, mục Nội dung), không hỏi lại điều mà câu mở bài hay một tiêu đề mục đã trả lời (vd. "X là gì?" khi câu đầu bài đã định nghĩa). Mỗi câu trả lời 1–2 câu, rồi trỏ về mục chi tiết.

**Giọng viết và góc nhìn người đọc** (người dùng dặn 2026-11-30). Bài viết như người đã học kỹ các tài liệu rồi tự giảng lại điều mình hiểu, không như bản tóm tắt sách. Trước khi viết, đứng ở chỗ người đọc mà hỏi: họ tìm bài này để làm gì, cần ví dụ nào, hay hiểu sai chỗ nào, đọc xong làm được gì (câu hỏi thật tra theo skill `quy-trinh-seo-geo`).

- **Giọng của kho, không kể lại tác giả.** Viết thẳng điều đã hiểu: "Xu hướng tăng là khi đỉnh sau cao hơn đỉnh trước và đáy sau cao hơn đáy trước (Nguồn [1])", không viết "Theo định nghĩa của Dow mà Hamilton thuật lại, …". Chỗ dẫn nguồn vẫn giữ nguyên: người đọc bấm số nhỏ là thấy sách nào, trang nào. Quy tắc nguồn theo cấp không đổi.
- **Không trích nguyên văn câu trong sách**, nhất là câu tiếng Anh. Diễn đạt lại sát nghĩa bằng tiếng Việt, giữ chữ rào và điều kiện.
- **Khi nào vẫn nêu tên người:** nguồn gốc phương pháp ("Wyckoff xây phương pháp này đầu thế kỷ 20"); khi các trường phái nói khác nhau (nêu riêng từng bên, tự kiểm 5); khi giới thiệu tên để người đọc tự tìm đọc thêm; và trong ghi chú `source` (bản đồ một cuốn sách) hay bài so sánh trường phái, nơi "ai nói gì" chính là nội dung.
- **Ý kiến vẫn là ý kiến** (tự kiểm 2): giọng của kho không biến ước tính của một người thành sự thật chung.
- **Chỗ trỏ trong bài là liên kết bấm được.** `[[#Tên mục]]` hoặc `[[#Tên mục|chữ hiện ra]]` nhảy tới mục trong chính bài; `[[slug#Tên mục]]` nhảy tới mục của bài khác. Không viết "xem mục … bên dưới / ở trên". `./sb check` cảnh báo `[[#…]]` không khớp tiêu đề nào, và câu "xem mục … bên dưới".
- **Không nói với người đọc là kho còn thiếu.** Thân bài không có câu "chưa có bài riêng", "kho chưa nghiên cứu", "chưa đọc được sách gốc". Điều kho chưa có thì bỏ, nếu người đọc không cần; hoặc chỉ nêu tên (vd. "nên đọc thêm về sóng Elliott") để người đọc tự tìm hiểu. Việc cần làm và sách chưa đọc được ghi ở `## Câu hỏi còn mở` và `credibility_note`.
  - Chương trình tự ẩn với người đọc: trang công khai không hiện mục "Câu hỏi còn mở"; liên kết `[[…]]` tới bài chưa có chỉ hiện tên (không gạch đỏ, không chữ "chưa có"); thẻ lộ trình không hiện "bài còn thiếu"; trang chủ, trang kiến thức không đếm mục còn thiếu.
  - Khu duyệt bài, Bàn làm việc, bản `.md` và `llms-full.txt` cho AI agent vẫn có đủ, để người biên tập và agent biết giới hạn.
  - Vẫn viết `[[liên-kết]]` tới bài chưa có, để nó thành việc cần nghiên cứu ở trang "Tri thức còn thiếu".

**Tự kiểm sau khi viết** (người dùng đồng ý 2026-11-29, học từ NotebookLM). Nghiên cứu của Hagar, Agustianto và Diakopoulos (2025) so ba công cụ AI tóm tắt tài liệu: lỗi hay gặp nhất không phải bịa số mà là "tự tin quá mức khi diễn giải": ý kiến của một người thành sự thật chung, và AI tự thêm nhận xét về tài liệu. Công cụ buộc ghi nguồn cho từng ý (NotebookLM) mắc ít lỗi nhất. Viết xong một bài (ghi chú, bài viết, content), đọc lại từng câu và hỏi:

1. **Nguồn có nói đúng như vậy không?** Không tìm thấy trong nguồn thì bỏ, hoặc ghi rõ "(tổng hợp của kho)" nếu là suy ra từ nhiều nguồn.
2. **Ý kiến còn là ý kiến không?** Ý kiến, ước tính, kinh nghiệm của một người vẫn phải đọc ra là ý kiến hay ước tính, dù viết bằng giọng của kho: "ước tính khoảng 80% nỗ lực đảo chiều thất bại (Nguồn [n])", "nhiều người giao dịch theo price action bỏ hẳn chỉ báo", không viết thành sự thật chung ("phần lớn nỗ lực đảo chiều thất bại"). Khi hai nguồn nói khác nhau thì nêu tên từng bên.
3. **Còn giữ chữ rào và điều kiện của nguồn không?** "Thường", "khoảng", "có lẽ", "trong mẫu 1897–1996", "ở thị trường Mỹ" phải còn nguyên.
4. **Có tự mô tả nguồn không?** Không viết về tài liệu điều nó không tự nói ("sách dành cho người mới", "được giới chuyên môn đánh giá cao"). Đánh giá nguồn chỉ nằm ở điểm uy tín và `credibility_note`.
5. **Ghép nhiều nguồn có đúng không?** Chỉ viết chung một câu khi các nguồn nói cùng một ý; nói khác nhau thì nêu riêng từng bên.
6. **Tóm tắt có thêm hay bớt gì không?** `summary`, mở đầu, "Ý chính cần nhớ", câu trả lời FAQ không được có dữ kiện mà thân bài không có, và không được bỏ giới hạn hay chỗ còn tranh cãi.
7. **Ý này đã viết ở chỗ khác trong bài chưa?** Có rồi thì giữ một chỗ, chỗ kia trỏ về.

## Thang điểm uy tín nguồn

Mỗi nguồn được chấm 1–5. Xuất phát từ mức của loại nguồn, rồi điều chỉnh ±1 theo 5 tiêu chí:

- **Thẩm quyền** — ai nói? tác giả/tổ chức có chuyên môn và trách nhiệm với thông tin không?
- **Bằng chứng** — có dữ liệu, phương pháp, dẫn nguồn không?
- **Độc lập** — có bán khoá học/sản phẩm/tín hiệu, hay xung đột lợi ích không?
- **Thời điểm** — còn mới so với tốc độ thay đổi của chủ đề không?
- **Đối chiếu** — các nguồn độc lập khác có xác nhận không?

| Điểm | Mức | Ví dụ |
| --- | --- | --- |
| 5 | Rất cao | Nghiên cứu có bình duyệt, cơ quan quản lý, sở giao dịch, dữ liệu sơ cấp, tài liệu gốc của người đặt ra khái niệm |
| 4 | Cao | Sách chuyên môn của tác giả có uy tín, báo chí lớn, tổ chức nghề nghiệp/đào tạo có tên tuổi — có biên tập và dẫn nguồn |
| 3 | Trung bình | Chuyên gia/người thực hành có danh tiếng và thành tích kiểm chứng được; trang kiến thức chuyên ngành có biên tập |
| 2 | Thấp | Blog cá nhân, video, khoá học chưa rõ kiểm chứng; ý kiến ít dẫn chứng |
| 1 | Rất thấp | Diễn đàn, mạng xã hội, nguồn ẩn danh, nội dung quảng cáo hoặc có xung đột lợi ích rõ ràng |

Quy tắc dùng điểm: khẳng định quan trọng cần ≥ 2 nguồn độc lập hoặc 1 nguồn điểm 5; nguồn điểm 1 không làm căn cứ cho khẳng định; ghi chú `fact` ở trạng thái `verified` cần ít nhất một nguồn ≥ 3 (`./sb check` sẽ cảnh báo).

### Nguồn theo cấp tri thức

Người dùng dặn (2026-11-26): mỗi cấp của "Lộ trình học" lấy tài liệu theo một quy tắc riêng. Cấp càng gần "X là gì" thì nguồn càng phải gốc.

**Tài liệu gốc** (`primary: true` trong `sources`), một trong ba loại:

- do chính người đặt ra hoặc hệ thống hoá khái niệm / phương pháp viết: sách, bài, chương mẫu của nhà xuất bản, bản dịch của sách đó (vd. Al Brooks cho price action, Wyckoff, Hamilton cho lý thuyết Dow, Nison cho nến Nhật ở phương Tây);
- văn bản chính thức của tổ chức làm ra thứ được nói tới (vd. Google nói về Google Search, IndexNow.org về IndexNow, RFC 9309 về robots.txt);
- bài nghiên cứu gốc đặt ra khái niệm (vd. bài GEO năm 2024).

Bài tóm tắt, trang giáo dục, bách khoa, blog thuật lại **không** phải tài liệu gốc, dù uy tín cao. "Gốc" và "uy tín" là hai trục khác nhau: sách của Brooks là tài liệu gốc nhưng chỉ được 3 điểm uy tín vì ông bán khoá học.

| Cấp | Được lấy từ đâu |
| --- | --- |
| **1. Biết**: định nghĩa, nguồn gốc, nguyên lý cốt lõi, quy tắc của chính phương pháp | **Bắt buộc tài liệu gốc.** Câu định nghĩa phải dẫn ít nhất một nguồn `primary: true`; nguồn thứ cấp chỉ được diễn giải thêm, đặt sau. Chưa đọc được tài liệu gốc thì ghi "lấy qua nguồn thứ cấp, chưa đối chiếu sách gốc" ở `credibility_note` của nguồn đó và đưa vào "Câu hỏi còn mở" (không viết câu này trong thân bài). |
| **2. Hiểu**, **3. Vận dụng**: giải thích cơ chế, ví dụ, bài tập vận dụng, cách làm từng bước | **Linh hoạt** giữa tài liệu gốc và nguồn uy tín ≥ 3: sách chuyên môn, sở giao dịch, tổ chức đào tạo có tên tuổi, nghiên cứu, chuyên gia kiểm chứng được. Không được trái với định nghĩa gốc; cách giải thích khác tác giả gốc thì ghi "theo …". Ví dụ tự dựng ghi rõ là giả định. |
| **4. Phân tích, đánh giá**: các yếu tố, so sánh trường phái, điểm mạnh, điểm yếu, bằng chứng hiệu quả | Mỗi trường phái được so sánh phải dẫn tài liệu gốc của chính nó; nhận định điểm mạnh, điểm yếu dẫn nguồn uy tín ≥ 3, hoặc ghi rõ là tổng hợp của kho. Bằng chứng hiệu quả lấy từ nghiên cứu có bình duyệt, dữ liệu sơ cấp, cơ quan quản lý (thường ≥ 4); lời của chính tác giả về hiệu quả phương pháp của mình **không** phải bằng chứng hiệu quả. |
| **5. Sáng tạo**: khai thác điểm mạnh, bù điểm yếu bằng cách kết hợp | Mỗi phương pháp được ghép phải dẫn tài liệu gốc hoặc nguồn uy tín ≥ 3 của chính nó. Cách ghép có người viết thật (tác giả gốc, người thực hành / tổ chức uy tín ≥ 3) thì dẫn họ. Ý ghép do người dùng đưa ra (chủ kho) được viết vào: từng phần dựa trên nguồn, phần nối giữa các nguồn ghi "(tổng hợp của kho)". Nói rõ đã có kiểm chứng hay chưa. Agent không tự nghĩ ra chiến lược. |

Cấp 1 là quy tắc người dùng đặt ra; cấp 2–3 là quy tắc "linh hoạt nguồn uy tín" của người dùng; cấp 4–5 là đề xuất của agent theo cùng tinh thần, người dùng có thể sửa. `./sb check` cảnh báo bản nháp (`topic`, `concept`, `framework`) có câu định nghĩa (đoạn đầu bài, đoạn đầu mục "Định nghĩa" hoặc "Mục đích") không dẫn tài liệu gốc. Trên web, nguồn `primary: true` có nhãn "📜 Tài liệu gốc"; trong form sửa bài trên Bàn làm việc là ô đánh dấu "Tài liệu gốc".

**Ý người dùng gửi vào bài** (vd. ảnh một đoạn kèm cách hiểu, cách gọi hay cách ghép của họ; làm từ 2026-11-30): đối chiếu với tài liệu gốc trước khi viết. Phần nguồn xác nhận thì viết theo ý họ và dẫn nguồn; nhiều khi tài liệu gốc đã nói đúng ý đó (vd. Hamilton viết rằng việc quay lại xu thế chính thường được báo trước bằng một đường tích luỹ hay phân phối). Phần nguồn nói khác, như đổi một định nghĩa gốc, thì giữ định nghĩa gốc, đặt ý của họ vào đúng chỗ (phần nối ghi "(tổng hợp của kho)"), rồi báo lại cho họ chỗ khác nhau và lý do.

## Liên kết tri thức

- `[[slug]]`, `[[slug|nhãn hiển thị]]`, `[[slug#tiêu-đề]]`. Cũng có thể viết `[[Tiêu đề]]` hoặc `[[alias]]` — hệ thống tự tìm ghi chú.
- Link lần xuất hiện đầu tiên của mỗi thuật ngữ đã có ghi chú. Không dùng link Markdown thường cho ghi chú nội bộ.
- `[[thuật-ngữ-chưa-có]]` là hợp lệ: nó hiện trong trang **Tri thức còn thiếu** (`/gaps/`) — hàng đợi nghiên cứu.
- Mỗi ghi chú mới phải được ít nhất một ghi chú `topic` liên kết tới, và nên có mục `## Liên quan`.
- Backlinks, đồ thị, breadcrumb, bài trước / bài tiếp đều được sinh tự động từ liên kết.

## Lộ trình học (tối đa 5 cấp, chọn theo chủ đề)

Người dùng dặn (2026-11-26): tri thức của một chủ đề dẫn người đọc theo các cấp nhận thức của thang Bloom, từ **biết** tới **tự sáng tạo**. Trang chủ đề giới thiệu; các bài con giúp hiểu, làm được, rồi đánh giá và kết hợp. Người dùng dặn thêm cùng ngày: **áp dụng linh hoạt, không bắt đủ mọi cấp**. Nhiều tri thức chỉ cần Biết và Hiểu là đủ; ép đủ mọi cấp sẽ thành máy móc.

Ngày 2026-11-29 người dùng định nghĩa lại thành **năm cấp** (gộp "Phân tích" và "Đánh giá" của khung sáu cấp cũ):

1. **Biết**: để người đọc hình dung được cái tổng quan.
2. **Hiểu**: đi chi tiết hơn để người đọc hiểu rõ vấn đề, chủ đề nghiên cứu.
3. **Vận dụng**: dùng cái biết, cái hiểu vào các trường hợp, ví dụ cụ thể.
4. **Phân tích, đánh giá**: điểm mạnh, điểm yếu, các yếu tố của chủ đề.
5. **Sáng tạo**: đã biết, hiểu, phân tích và đánh giá được chủ đề thì biết cách khai thác điểm mạnh, điểm yếu. Ví dụ: price action mạnh ở điểm nào, và nên kết hợp với phương pháp nào để hoàn thiện nó.

| Cấp | Bài phải làm rõ | Thường là |
| --- | --- | --- |
| 1. Biết | X là gì, từ đâu ra, gồm những phần nào | phần Tổng quan của ghi chú `topic` |
| 2. Hiểu | vì sao, cơ chế, thành phần, hiểu sai thường gặp | `concept` |
| 3. Vận dụng | làm từng bước, ví dụ có số, lỗi khi làm | `framework`, `case-study` |
| 4. Phân tích, đánh giá | các yếu tố của chủ đề, so sánh trường phái / biến thể, điểm mạnh, điểm yếu, bằng chứng và giới hạn, khi nào không dùng, cách tự kiểm chứng | `concept`, `case-study`, `fact` |
| 5. Sáng tạo | khai thác điểm mạnh, bù điểm yếu đã nêu ở cấp 4 bằng cách kết hợp với phương pháp khác. Phân tích sâu, không chỉ liệt kê (người dùng dặn 2026-11-30): mỗi cách kết hợp nói rõ bù điểm yếu nào, phương pháp kia nhìn thị trường ra sao, nhận ra từng giai đoạn bằng dấu hiệu gì (giá, khối lượng, tin tức, vĩ mô), các bước làm, ví dụ có số (giả định), khi nào cách ghép hỏng — vẫn dựa trên nguồn | `framework` |

**Chọn cấp theo loại tri thức** (gợi ý, không phải luật):

| Loại tri thức | Thường cần | Ví dụ |
| --- | --- | --- |
| Khái niệm, kiến thức nền | Biết, Hiểu | biểu đồ nến, robots.txt, lãi kép |
| Kỹ năng, quy trình, công cụ | Biết, Hiểu, Vận dụng | viết bài SEO, đặt lệnh, đọc báo cáo tài chính |
| Phương pháp có nhiều trường phái, hiệu quả còn tranh cãi, người đọc sẽ dùng tiền thật | đủ 5 cấp | price action, một phương pháp đầu tư |

Quy tắc:

- Chỉ thêm một cấp khi người đọc thật sự có câu hỏi ở cấp đó **và** có nguồn tốt để trả lời. Không tạo bài chỉ để lấp cho đủ cấp.
- Một cấp không cần bài riêng. Nội dung ngắn thì viết thẳng dưới tiêu đề chặng trong bài chủ đề (thẻ lộ trình ghi "Ngay trong bài này"); đủ dài, đủ nguồn thì mới tách bài con.
- Một khái niệm đơn lẻ (`concept`) không cần lộ trình; lộ trình chỉ dành cho ghi chú `topic`.
- Bài tập (xem mục dưới) chỉ bắt buộc với bài con đặt ở cấp Hiểu và Vận dụng; số câu tuỳ độ dài bài.
- **Các cấp là khung cho agent, không phải nhãn cho người đọc** (người dùng dặn 2026-11-29). Agent dùng cấp để biết mỗi phần cần viết gì và lấy nguồn ở đâu. Không đưa tên cấp ("Biết", "Hiểu", "cấp 2", "cấp Vận dụng"…) vào tiêu đề, câu mở chặng hay thân bài; người đọc chỉ thấy các **chặng** với tiêu đề tự nhiên.
- **Dấu cấp của khung sáu cấp cũ** (`cấp 5 · Đánh giá`, `cấp 6 · Sáng tạo`) chương trình vẫn đọc theo tên cấp (thành cấp 4 và 5) nhưng `./sb check` nhắc sửa.
- **Cấp Biết chính là đoạn mở đầu và phần Tổng quan của bài chủ đề.** Không viết lại thành một chặng "X là gì" trong Lộ trình học (người dùng dặn 2026-11-29: định nghĩa vừa đọc ở đầu bài lại gặp ở giữa bài là lặp). Lộ trình bắt đầu từ chặng kế tiếp, thường là cấp Hiểu.

Ghi chú `topic` có mục `## Lộ trình học`. Mỗi chặng là một tiêu đề `###` viết thành câu tự nhiên, thường là câu người đọc hỏi ("Vì sao giá chuyển động như vậy", "Từ biểu đồ tới một lệnh cụ thể"). Cấp ghi ẩn ngay dưới tiêu đề bằng một dòng chú thích:

```markdown
### Vì sao giá chuyển động như vậy
<!-- cấp 2 · Hiểu -->

Các bài dưới đây giải thích …

- [[xu-huong-gia]]: xu hướng tăng, giảm, đi ngang.
```

Chỉ viết các chặng chủ đề dùng (mẫu: `knowledge/_templates/topic.md`; ví dụ đủ 5 cấp: ghi chú Price action). Dưới mỗi chặng: một câu nói chặng đó trả lời gì, rồi `- [[slug]]: mô tả một dòng`; bài đã định viết mà chưa có vẫn ghi liên kết để thành việc cần nghiên cứu. Chương trình tự đọc mục này:

- thứ tự đọc của chủ đề = thứ tự các chặng như đã viết; ghi chú `source` không nằm trong lộ trình xếp cuối;
- trang bài con hiện "Bài 3/8 trong lộ trình Price action · <tên chặng>", thời gian đọc, nút **bài trước / bài tiếp**; Khu duyệt bài ghi "Chặng 2 · Bài 3/8";
- trang chủ đề có thẻ **Lộ trình học** liệt kê các chặng bằng tiêu đề (số bài, số bài còn thiếu, hoặc "Ngay trong bài này"); không hiện tên cấp;
- `knowledge.json` có `learning_path` (mỗi chặng: `title`, `level`, `level_name` cho agent); `./sb seo <slug>` ghi số chặng và cấp của từng chặng; chặng chưa ghi cấp, hoặc tiêu đề còn ghi tên cấp kiểu cũ ("### 2. Hiểu — …"), thì `./sb check` cảnh báo.

Thêm bài mới cho chủ đề đã có lộ trình → đặt vào đúng chặng (`/connect`). Sắp xếp lại lộ trình chỉ là đổi cách trình bày: không thêm, bớt hay đổi dữ kiện của ghi chú.

### Mục tiêu bài học và bài tập tự kiểm tra

Người dùng dặn (2026-11-26): bài cấp **Hiểu** và **Vận dụng** phải có bài tập để người đọc tự làm, không chỉ đọc. Theo cách sách giáo khoa mở OpenStax làm (mục tiêu đầu bài, câu hỏi ôn tập cuối bài), và theo tổng hợp nghiên cứu của Dunlosky và cộng sự (2013): tự kiểm tra là một trong hai cách học hiệu quả nhất, còn đọc lại hay tô đậm thì kém.

- `## Mục tiêu bài học`: đặt ngay sau đoạn mở đầu (câu định nghĩa vẫn đứng đầu bài). 2–4 gạch đầu dòng "Sau bài này bạn sẽ…", mở bằng động từ hợp với bài (bài giải thích: giải thích được, phân biệt được; bài thực hành: nhận ra được, tính được, làm được). Trên web hiện thành khung 🎯.
- `## Bài tập`: đặt trước "Câu hỏi thường gặp". Số câu tuỳ độ dài bài (bài ngắn 1–2 câu, bài dài tới 5 câu), mỗi câu là `### Câu 1: …`, đề bài ngay dưới, rồi một đoạn mở bằng `**Đáp án:**`; có thể thêm `**Gợi ý:**` trước đáp án. Trên web, gợi ý và đáp án ẩn, bấm mới hiện (phần ẩn kéo tới câu kế tiếp). File `.md`, `llms.txt` và bản cho AI vẫn có đủ đáp án.
- Mỗi mục tiêu có ít nhất một câu kiểm tra. Ưu tiên câu bắt người đọc tự nhớ lại, tự giải thích, tự làm, hơn là chọn đáp án có sẵn.
- **Nguồn:** đề và đáp án chỉ dùng điều đã có trong chính bài, đúng định nghĩa gốc. Không dẫn `(Nguồn [n])` trong mục tiêu, đề và đáp án: thân bài đã dẫn rồi. Số liệu tự đặt ra để luyện (giá, khối lượng lệnh) ghi rõ "giả định". Không thêm dữ kiện mới chỉ để có câu hỏi.
- `## Ý chính cần nhớ` (người dùng đồng ý 2026-11-29, như phần tóm tắt cuối chương của OpenStax và bản tóm lược của NotebookLM): bài học dài (từ khoảng 1.500 từ) có mục này ngay trước "Bài tập". 3–5 gạch đầu dòng, mỗi dòng một ý cốt lõi viết thành câu tự đứng được; chỉ gói lại điều thân bài đã nói (không thêm dữ kiện, không dẫn nguồn), giữ người nói và chữ rào như thân bài. Trên web hiện thành khung 📌. `./sb check` nhắc bài cấp Hiểu / Vận dụng dài mà chưa có.
- Bài tập không phải FAQ: "Câu hỏi thường gặp" trả lời điều người đọc hay hỏi (Google/AI dùng), còn "Bài tập" để người học tự luyện.
- Hình cho một câu: `minh-hoa/<slug>.md`, mục `## Câu 1: …` (cùng tên tiêu đề câu). Hình nằm sau đề, trước đáp án ẩn.
- `./sb check` cảnh báo bản nháp cấp Hiểu / Vận dụng thiếu một trong hai mục, và câu bài tập thiếu đáp án. Trang bài hiện "📝 N bài tập tự kiểm tra"; `knowledge.json` có `exercises` (số câu).

### Cấu trúc bài viết chuẩn (mẫu: chủ đề Price action)

Người dùng dặn (2026-12-04): giai đoạn này mục tiêu là dựng được **một cấu trúc bài viết dùng lại được**, lấy chủ đề Price action làm mẫu. Viết chủ đề mới thì theo đúng khung dưới đây, mở bài Price action cùng loại ra làm mẫu. Các quy tắc chi tiết đã nằm ở các mục trên ("Ghi chú", "Lộ trình học", "Mục tiêu bài học và bài tập") và mục "Hình minh hoạ"; bảng này gom chúng thành thứ tự mục của từng loại bài và chỗ đặt hình.

| Loại bài (cấp) | Thứ tự mục | Hình đặt ở đâu | Bài mẫu |
| --- | --- | --- | --- |
| `topic` (Biết, rồi bản đồ lộ trình) | Câu định nghĩa (tài liệu gốc) → Tổng quan: nguồn gốc, nguyên lý cốt lõi, các thành phần, cách dùng tóm tắt → Lộ trình học (các chặng Hiểu → Vận dụng → Phân tích, đánh giá → Sáng tạo; mỗi chặng dẫn bài con) → Tài liệu gốc → Câu hỏi còn mở → FAQ → Liên quan | Nguyên lý cốt lõi, các thành phần, cách dùng; điểm yếu nào "nhìn thấy được" (vd. cùng một vùng đi ngang, hai kết cục) | `price-action`, `phan-tich-ky-thuat` |
| `concept` (Hiểu) | Định nghĩa → Mục tiêu bài học → Giải thích (mỗi mục: ý chính, tâm lý người mua bán đứng sau) → Ví dụ có số → Hiểu sai thường gặp → Ý chính cần nhớ → Bài tập → FAQ → Câu hỏi còn mở → Liên quan | Định nghĩa (nếu nhìn mới hiểu), mỗi mục Giải thích có cấu trúc trên biểu đồ, Ví dụ (đúng số), câu bài tập đọc biểu đồ | `xu-huong-gia`, `ho-tro-va-khang-cu`, `bieu-do-nen-nhat`, `cau-truc-wyckoff` |
| `framework` (Vận dụng) | Mục đích → Mục tiêu bài học → Các bước / thành phần → Ví dụ áp dụng → Lưu ý & giới hạn → Ý chính cần nhớ → Bài tập → FAQ → Câu hỏi còn mở → Liên quan | Mỗi bước có thao tác trên biểu đồ, mỗi mô hình; Ví dụ áp dụng vẽ đủ mức vào lệnh, dừng lỗ, mục tiêu; câu bài tập có số | `mau-hinh-nen`, `mau-hinh-gia-co-dien`, `quy-trinh-giao-dich-price-action`, `quan-ly-rui-ro-giao-dich`, `cac-loai-lenh-giao-dich` |
| Phân tích, đánh giá (`concept`, `framework`, `fact`) | Bảng so sánh theo tiêu chí, điểm chung, khác nhau; hay các bước tự kiểm chứng; hay dữ kiện có nguồn | Một hình đặt các hiện tượng cạnh nhau; bước chia dữ liệu trong mẫu, ngoài mẫu. Ghi chú `fact` là số liệu nghiên cứu: không cần hình nến | `so-sanh-cac-truong-phai-price-action`, `kiem-chung-phuong-phap-giao-dich`, `nghien-cuu-hieu-qua-phan-tich-ky-thuat` |
| `framework` (Sáng tạo) | Mỗi cách ghép: phương pháp kia nhìn thị trường ra sao, dấu hiệu từng giai đoạn, các bước, ví dụ có số, khi nào hỏng | Chu kỳ, giai đoạn (dải `pha`), dấu hiệu khối lượng, ví dụ ghép có số | `ket-hop-price-action-voi-phuong-phap-khac` |
| `source` | Bản đồ một cuốn sách | Chỉ khi tác giả có ví dụ bằng số | `wyckoff-how-i-trade-and-invest` |

Không cần hình: mục chỉ có chữ hay phép tính (lịch sử, tên lệnh dạng bảng, toán học thua lỗ, quy tắc 2%), FAQ, Câu hỏi còn mở. Viết xong một chủ đề, chạy `node .claude/skills/research/scripts/kiem-hinh.mjs --chu-de <slug>` để thấy mục nào còn thiếu hình, rồi tự quyết mục đó có cần hình không.

## Bài viết SEO/GEO

Mục đích chính của site là tri thức. Bài viết là **bài con** kéo traffic từ Google / AI search về tri thức — không thay thế, không làm sai lệch tri thức.

| | Ghi chú tri thức (`knowledge/`) | Bài viết (`articles/`) |
| --- | --- | --- |
| Vai trò | Nguồn sự thật, nguyên tử, có nguồn + điểm uy tín | Trình bày lại theo câu hỏi người đọc hay tìm |
| Viết cho | Chính xác, dễ trích dẫn (người, AI agent, AI search) | Ý định tìm kiếm: hướng dẫn, so sánh, cẩm nang, tổng hợp |
| Dữ kiện | Từ nguồn bên ngoài, có `sources` | **Chỉ từ ghi chú gốc** (`based_on`), dẫn `[[liên kết]]` về ghi chú |
| Từ khoá | Truy vấn định nghĩa ("X là gì") — câu đầu trả lời thẳng | Truy vấn khác; mỗi từ khoá chính chỉ **một** trang |
| Đăng khi | Người dùng duyệt (`verified`) | Người dùng duyệt **và** mọi ghi chú gốc đã `verified` |

```yaml
---
title: Cách vẽ vùng hỗ trợ và kháng cự cho người mới   # ≤ 60 ký tự, có từ khoá
description: Hướng dẫn từng bước …                    # 70–160 ký tự — mô tả trên Google
keyword: cách vẽ hỗ trợ kháng cự                     # từ khoá chính
keywords: [vẽ vùng hỗ trợ, support resistance]        # từ khoá phụ
intent: how-to                                        # guide | how-to | compare | list | explain
based_on: [ho-tro-va-khang-cu, price-action]          # ghi chú tri thức gốc (slug), bắt buộc
status: draft                                         # draft | published
created: 2026-11-25
updated: 2026-11-25
published_on: 2026-11-26                              # `./sb publish` tự điền
---
```

Quy tắc:

- Mọi dữ kiện, số liệu, định nghĩa trong bài phải có trong ghi chú gốc. Thiếu → nghiên cứu ghi chú trước (`/research`), ghi `[[đề-xuất]]` trong bài.
- Đặt `[[slug]]` tới ghi chú gốc ngay chỗ dùng dữ kiện. Trang bài viết tự hiện mục "Tri thức gốc" (nguồn, điểm uy tín); trang ghi chú tự hiện "Bài viết về chủ đề này". **Ghi chú không liên kết sang bài viết.**
- Không nhồi từ khoá, không giật tít, không hứa hẹn; giữ nguyên sắc thái "còn tranh cãi / giới hạn" của tri thức.
- Kiểm tra trùng từ khoá trước khi viết: `./sb seo --keyword "<từ khoá>"`.

**GEO cho ghi chú tri thức** — chỉ những gì làm tri thức rõ và đáng tin hơn: câu đầu trả lời thẳng ("X là …"), `summary` 70–160 ký tự, nguồn có điểm uy tín, `## Câu hỏi thường gặp`, liên kết nội bộ, ngày cập nhật. Thêm vào đó là cách trình bày giúp AI trích đúng: đoạn mở đầu nêu ý chính, mỗi mục mở bằng câu tự đứng được (gọi đúng tên chủ thể, không "Nó / Điều này"), mỗi đoạn một ý, không nhảy cấp tiêu đề, dẫn `(Nguồn [n])` đúng chỗ (không lặp cho từng câu cùng một nguồn), mục giới hạn / khi nào không áp dụng, trích ngắn nguyên văn tài liệu gốc. Chi tiết, bằng chứng và việc không được làm: `.claude/skills/research/references/geo.md`.

**Tri thức đứng trên SEO/GEO** (người dùng dặn 2026-11-26): không thêm khẳng định, số liệu, câu trích không có trong nguồn; không cắt vụn bài, không viết bản riêng cho AI, không nhồi từ khoá, không bỏ giới hạn hay chỗ "còn tranh cãi". Gợi ý nào mà sửa sẽ hại độ chính xác thì để nguyên.

`./sb seo` liệt kê gợi ý (chỉ là gợi ý, không chặn build); trên Bàn làm việc (`./sb mo`), trang nào cũng có hộp "SEO / GEO" (không lên web).

**Phần kỹ thuật chương trình tự lo** khi dựng web: canonical, Open Graph và thẻ X/Twitter kèm ảnh chia sẻ (`assets/og-image.png`), JSON-LD (WebSite + Organization ở trang chủ; Article có tác giả hoặc tên thương hiệu khi `author` trống, đơn vị xuất bản, nguồn trích; FAQ; Breadcrumb; DefinedTermSet), sitemap có ngày sửa, `feed.xml` (Atom), `robots.txt` nêu tên bot tìm kiếm và bot AI, `llms.txt`, bản Markdown. Mã xác minh Google Search Console / Bing Webmaster điền ở `cau-hinh.yml` (`google_site_verification`, `bing_site_verification`). Web nằm dưới `/ten-repo/` thì bot không đọc `robots.txt` của mình (chỉ đọc ở gốc tên miền), nên cần gửi sitemap qua Search Console.

**Tự động sau mỗi lần đăng** (job `sau-khi-dang` trong `deploy.yml`, chạy cả khi người dùng bấm duyệt trên web): (1) `kiem-tra-web.mjs` kiểm web thật — canonical, ảnh chia sẻ, JSON-LD, mã xác minh Google/Bing, sitemap, robots, feed, llms.txt, file khoá IndexNow, `/duyet/` có noindex; hỏng thì báo đỏ. (2) `indexnow.mjs` so sitemap cũ với bản mới rồi báo trang mới/sửa/bỏ cho IndexNow (Bing, Yandex, Naver, Seznam) bằng `indexnow_key` trong `cau-hinh.yml`; lỗi chỉ cảnh báo. Google không dùng IndexNow — nó tự đọc lại sitemap. Không cần đăng ký Bing Webmaster để Bing biết bài mới. Cả hai script chạy thử được trên máy (xem đầu file).

**Quy trình SEO/GEO dùng lại được:** `.claude/skills/quy-trinh-seo-geo/` (skill `/quy-trinh-seo-geo`) gom mọi bước theo 8 giai đoạn: dựng trang mới, nền kỹ thuật, đăng ký Google/Bing/Brave, tự động, nội dung, uy tín bên ngoài, đo lường, đổi tên miền. `trang-thai.md` ghi trang này đã làm tới đâu. **Mỗi lần tối ưu SEO/GEO được điều gì mới** (sửa chương trình, thêm bước, bài học) thì cập nhật luôn `SKILL.md`, `references/` liên quan, `NHAT-KY.md` và `trang-thai.md`; kiến thức chung thì cập nhật cả các ghi chú tri thức SEO/GEO. Dựng trang tri thức khác thì chép thư mục skill này (hoặc cả repo) rồi chạy `/quy-trinh-seo-geo trang-moi`.

## Hướng nghiên cứu: phân tích kỹ thuật

Người dùng dặn (2026-11-29): trọng tâm của kho trading là **phân tích kỹ thuật**, tức đọc biểu đồ nến. Phân tích vàng, crypto hay cổ phiếu đều là đọc biểu đồ nến, nên cách đọc dùng chung cho mọi thị trường.

**Sợi chỉ xuyên suốt: đọc biểu đồ là đọc tâm lý đám đông** (người dùng dặn 2026-11-30). Tâm lý của người mua, người bán in vào từng cây nến, từng đợt khối lượng; thị trường phản ứng theo kỳ vọng (vd. đám đông kỳ vọng giá còn lên xa thì có xu hướng mua tích luỹ). Mỗi bài trading, khi giải thích một hình mẫu, một giai đoạn hay một tín hiệu, nói luôn tâm lý người mua bán đứng sau nó, có nguồn (Nison về tâm lý trong nến; Elliott Wave International về "tính cách" từng sóng; Keynes về kỳ vọng và tâm lý đám đông; Hamilton, Wyckoff về việc giá đi trước tin tức).

- **Không nghiên cứu đặc điểm riêng của từng thị trường:** giờ mở, đóng cửa, ngày nghỉ, nơi giao dịch, cấu trúc sàn, phí, đòn bẩy. Không viết ghi chú riêng theo thị trường. Hai bản nháp về thị trường vàng, crypto và bản về cổ phiếu Việt Nam đã bỏ vì lý do này (còn trong lịch sử git).
- **Không nghiên cứu, không viết về pháp lý** của việc giao dịch ở Việt Nam: nghị định, giấy phép sàn, hợp pháp hay không. Câu hỏi pháp lý của người đọc không đưa vào "Câu hỏi thường gặp", "Câu hỏi còn mở" hay danh sách việc cần nghiên cứu.
- **Ưu tiên tài liệu quốc tế:** tài liệu gốc của tác giả phương pháp, sách chuyên môn, nghiên cứu có bình duyệt, tổ chức quốc tế; tìm bằng tiếng Anh trước. Nguồn tiếng Việt chỉ dùng khi không có nguồn quốc tế tương đương. Việc tra câu hỏi người đọc Việt Nam (gợi ý tìm kiếm, Google Trends) để làm SEO vẫn giữ.
- **Ví dụ giả định và bài tập** dùng giá vàng (USD/ounce, XAU/USD) hoặc Bitcoin (USD), không dùng giá cổ phiếu. Đây chỉ là con số cho ví dụ, không kéo theo việc nghiên cứu thị trường đó.
- Tài liệu gốc viết cho cổ phiếu (Dow, Wyckoff, Hamilton) vẫn dẫn đúng ý tác giả, kể cả ví dụ của họ (diễn đạt lại bằng giọng của kho, không trích nguyên văn).
- **Thư viện tài liệu trên máy người dùng** (người dùng nhờ lập 2026-11-30, làm nguồn cho các bài sau): `.claude/skills/research/references/thu-vien-ptkt.md` liệt kê khoảng 90 tài liệu phân tích kỹ thuật người dùng tải về, xếp theo chủ đề, ghi chương, trang, mức uy tín và bài của kho mà mỗi tài liệu phục vụ. Trước khi nghiên cứu một chủ đề trading, xem mục chủ đề đó. Người dùng xác nhận đây là tài liệu chuẩn. Trong bài chỉ dẫn sách (tên, tác giả, NXB, năm, trang), không dẫn tệp hay nhóm.
- **Cách gọi ba cấp của lý thuyết Dow** (người dùng dùng 2026-11-30): **xu thế cấp 1** (xu thế chính, primary), **xu thế cấp 2** (nhịp điều chỉnh trong thị trường tăng, nhịp hồi trong thị trường giảm, đi ngược và cản đà cấp 1; secondary) và **dao động hằng ngày** (daily). Mọi bài dùng cùng cách gọi này. Đây là cấp của xu thế, khác với cấp của lộ trình học (chỉ ghi ẩn cho agent). Bài gốc: `xu-huong-gia`; cách ghép với Wyckoff (cuối nhịp cấp 2 là tích luỹ hay phân phối): `ket-hop-price-action-voi-phuong-phap-khac`.

## Quy trình

1. **Nghiên cứu** (`/research <từ khoá>`): trước hết agent xác định **hướng chính** của chủ đề: nó thuộc lĩnh vực nào, là loại tri thức gì (người dùng dặn 2026-11-29, vì agent đã đi lòng vòng sang pháp lý và thủ tục). Ví dụ: Price action là một phương pháp phân tích kỹ thuật, nên chỉ nghiên cứu cách phân tích (nguồn gốc, nguyên lý, cách đọc, cách dùng, bằng chứng). Câu hỏi nằm ngoài hướng đó (pháp lý, thủ tục, sàn, đặc điểm từng thị trường) thì không làm, trừ khi người dùng nhờ. Sau đó agent lập kế hoạch câu hỏi theo nhiều góc nhìn, tra câu hỏi người đọc thật sự tìm (gợi ý tìm kiếm Google, Google Trends, Semrush miễn phí; skill `quy-trinh-seo-geo`, Giai đoạn 4), tìm và đọc nguồn gốc (PDF khó đọc: `.claude/skills/research/scripts/doc-pdf.mjs`), chấm điểm uy tín, kiểm chứng từng khẳng định, viết bài tổng hợp tiếng Việt có liên kết, lưu vào `knowledge/_inbox/<slug>.md` với `status: draft`, rồi báo cáo cho người dùng (gồm cả những gì chưa đọc được).
2. **Duyệt** (người dùng): ở Khu duyệt bài trên web (`/duyet/`) hoặc Bàn làm việc — đọc bản nháp, nhờ bạn sửa bằng lời (nút "Nhờ Claude sửa" chép sẵn câu nhờ có tên file), hoặc tự sửa.
3. **Đăng**: người dùng bấm **Duyệt & đăng** (hoặc bảo bạn `/publish <file>` → `./sb publish <file>`): chuyển vào thư mục đúng loại, `status: verified`, điền `reviewed`. Sau đó **kết nối**: thêm liên kết hai chiều với ghi chú liên quan và chủ đề trụ cột (`/connect`).
4. **Đưa lên web**: bấm duyệt ở Khu duyệt bài thì GitHub tự đăng và đưa lên. Trên Bàn làm việc thì bấm nút **Đưa lên web** (git add/commit/push), hoặc bạn commit & push khi người dùng nhờ. Sau khi bài được duyệt trên web, người dùng có thể nhờ bạn "kết nối các bài vừa đăng" (`git pull` trước, rồi `/connect`).
5. **Kết nối định kỳ** (`/connect`): thêm liên kết còn thiếu, nối ghi chú cô lập, liệt kê tri thức còn thiếu.
6. **Bài viết SEO/GEO** (`/seo-article <từ khoá>`): agent kiểm tra trùng từ khoá, viết bài nháp vào `articles/` chỉ từ tri thức đã có; người dùng duyệt rồi `/publish articles/<file>.md`.
7. **Viết content cho kênh khác** (`/write-content <đề bài>`): agent đọc kho và viết bài có trích nguồn (blog ngoài, mạng xã hội, email…).

## Giữ kho nhẹ

Git giữ mọi phiên bản mãi mãi, nên file lớn đã commit thì không thu nhỏ lại được.

- `knowledge/` và `articles/` **chỉ chứa Markdown**. Không lưu PDF, ảnh hay bản lưu trang web; ghi link trong `sources`.
- **Độ dài bài linh hoạt, không có giới hạn cố định** (người dùng dặn 2026-12-04: "cần linh hoạt để giữ bài viết thành một mạch đủ ý"). Ưu tiên một bài liền mạch, đủ ý; không cắt bài hay bỏ ý chỉ vì dung lượng. Tách thành bài con khi một phần là một chủ đề tự đứng được mà người đọc có thể tìm riêng (vd. cấu trúc Wyckoff tách khỏi bài kết hợp), hoặc khi bài đã lạc mạch. Bài trên 40 KB, `check_repo_size.mjs` chỉ nhắc đọc lại mạch bài.
- Không chép lại nội dung đã có ở ghi chú khác: tóm một câu rồi `[[liên kết]]` sang. Một tài liệu được nhiều ghi chú dùng và cần mô tả dài thì tạo ghi chú `source` cho nó.
- Bước `verify` của harness chạy `.harness/checks/check_repo_size.mjs` để kiểm các quy tắc này. Thư mục `bin/`, `target/`, `dist/` đã bỏ khỏi git; web được dựng lại trên GitHub Actions mỗi lần đưa lên.

## Hình minh hoạ (chỉ trên web)

Kho tri thức chỉ có chữ. Hình minh hoạ nằm riêng ở `minh-hoa/<slug>.md` (cùng slug với ghi chú hoặc bài viết) và chỉ được chèn vào **trang web** khi dựng site. File .md của ghi chú, `llms.txt`, `knowledge.json`, `notes/<slug>.md` không có hình.

- Mỗi mục `## <tiêu đề một mục trong bài>` trong file hình được chèn vào **cuối mục đó** trên trang. Sửa tên mục trong bài thì sửa cả ở đây; `./sb check` cảnh báo mục không khớp.
- Hình nến viết bằng khối ```nen, mỗi dòng một lệnh (chi tiết đầu file `src/nen.rs`):
  - `ten: Tiêu đề hình`: chú thích dưới hình;
  - `mở cao thấp đóng`, vd. `100 108 97 105`; thêm số thứ 5 là **khối lượng** (`100 108 97 105 250`): hiện dải cột khối lượng dưới hình;
  - thêm `| Nhãn` để tô nổi một cây nến; `| ^Nhãn` buộc nhãn nằm trên nến, `| _Nhãn` buộc nằm dưới;
  - `ngang 98 Hỗ trợ`: đường ngang; `vung 50 60 Gom hàng @1-6`: vùng giá (tuỳ chọn chỉ từ nến 1 tới 6);
  - `pha 5-12 Pha A`: dải dọc đánh dấu một pha, giai đoạn hay con sóng, nhãn ở mép trên (vd. năm pha Wyckoff, bốn giai đoạn gom – đẩy – xả – đạp);
  - chỉ báo tự tính từ giá đóng cửa (không tự gõ số chỉ báo): `tb 20` đường trung bình cộng, `tbm 20` trung bình mũ, `bb 20 2` dải Bollinger, `rsi 14` RSI kiểu Wilder ở khung dưới (thay cho khối lượng, có mức 70 và 30). Muốn hình cho thấy một điều (RSI trên 70 lâu, phân kỳ), chọn chuỗi giá rồi tính thử trước khi vẽ;
  - `giai-phau`: ghi tên thân, bóng, giá mở/đóng/cao/thấp; `-`: chỗ trống.
  - Hình trên 22 nến tự thu hẹp nến và cao hơn để vừa trang; nên giữ dưới khoảng 35 nến.
- **Bài học cần hình trực quan** (người dùng dặn 2026-12-04: "để học hiệu quả cần có cả hình ảnh trực quan"). Bài trading ở chặng Hiểu và Vận dụng có hình nến cho mỗi cấu trúc, mô hình, khái niệm chính mà người đọc cần "thấy" mới hiểu (vd. sơ đồ Wyckoff với các pha, hỗ trợ và kháng cự; định nghĩa xu hướng tăng, giảm; từng mô hình giá), cho ví dụ có số, và cho câu bài tập đọc biểu đồ. Viết bài mới hay thêm mục mới thì vẽ hình luôn trong cùng lần làm. Phương pháp đọc khối lượng (Wyckoff, VSA) thì vẽ kèm cột khối lượng.
- Hình phải **đúng định nghĩa trong bài** (vd. búa: bóng dưới ít nhất gấp đôi thân, sau đà giảm). Số liệu ví dụ lấy đúng số trong bài; nhãn sự kiện trên hình chỉ dùng tên đã có trong bài. Không lưu file ảnh, không chép hình trong sách.
- **Mục nào cần hình:** xem bảng ở mục "Cấu trúc bài viết chuẩn"; liệt kê mục còn thiếu hình bằng `node .claude/skills/research/scripts/kiem-hinh.mjs --chu-de <slug>` (hoặc `kiem-hinh.mjs <slug> …`). Bài có hai trường hợp so sánh (a/b, X/Y, có/không) thì vẽ hai hình riêng trong cùng mục, mỗi hình một tiêu đề.
- **Xem tận mắt trước khi đẩy:** mở bản xem trước (`./sb mo`, hoặc cấu hình `ban-lam-viec` trong `.claude/launch.json`) và nhìn từng hình. Nhãn đặt dưới một nến trong đoạn giá đang giảm hay bị nến kế tiếp che, nhãn đặt sát đường ngang hay bị gạch ngang qua: chuyển nhãn sang nến khác, rút ngắn, hoặc dùng `^`/`_`. Nhãn ở cây nến cuối dễ tràn sang chữ của đường ngang bên phải: thêm một cây nến sau nó hoặc rút ngắn nhãn. Nhiều hình thì dò tự động trước bằng `.claude/skills/research/scripts/do-nhan-de.js` (dán vào trình duyệt trên bản xem trước), rồi mới nhìn tận mắt.
- Trong `articles/` có thể viết khối ```nen ngay trong bài, vì bài viết đã là lớp web.

## Lệnh

Chạy từ thư mục gốc repo. `./sb` dùng `cargo run --release` nếu máy có Rust (code bạn sửa có hiệu lực ngay), không thì dùng/tải bản build sẵn trong `bin/` (`./sb cap-nhat` để tải lại bản mới nhất).

```bash
./sb mo                             # Bàn làm việc + xem trước web tại http://localhost:4321 (có bản nháp, tự cập nhật)
./sb check                          # kiểm tra cấu trúc, liên kết, chất lượng nguồn, trùng từ khoá
./sb check --inbox --verbose        # coi lỗi trong bản nháp cũng là lỗi, liệt kê mọi gợi ý
./sb build                          # check + xuất web tĩnh vào dist/ (đọc SITE_URL, BASE_PATH)
./sb new concept "Tiêu đề" [--inbox] [--tags a,b]
./sb publish [<file> [--status draft] [--dry-run]]
./sb kb search "<từ khoá>"          # tra cứu kho (thêm --json cho máy đọc)
./sb kb show <slug>                 # metadata + liên kết + backlinks + bài viết dựa trên
./sb kb list --type fact --status verified
./sb kb gaps | orphans | mentions [slug] | stats
./sb new article "Tiêu đề" --keyword "…" --based-on a,b [--intent how-to]
./sb publish articles/<file>.md     # đăng bài viết (cần ghi chú gốc verified; --force nếu người dùng chấp nhận rõ ràng)
./sb seo                            # báo cáo SEO/GEO mọi trang
./sb seo <slug> [--drafts]          # chi tiết một trang
./sb seo --keyword "<từ khoá>"      # trang nào đã nhắm từ khoá này
```

Đưa lên web = commit & push lên nhánh mặc định của repo (người dùng có nút **Đưa lên web** trên Bàn làm việc làm đúng việc này: commit, gộp với bản mới trên GitHub nếu có, rồi push; nút **Lấy bản mới** chỉ lấy về). GitHub Actions tự build và đăng lên GitHub Pages. Kho có thể được sửa song song từ nhiều nơi (máy người dùng, phiên cloud): luôn `git pull` trước khi sửa.

## Dùng kho để viết content (Claude Code, Codex và agent bên ngoài repo)

**Bắt đầu từ SecondBrain.** Khi được nhờ làm bài social, kịch bản hoặc video, đọc ngay [skill con `write-content`](.claude/skills/write-content/SKILL.md), kể cả khi máy chưa cài skill nào. Skill này chỉ cách lấy công cụ Content Studio khi cần. Nếu chủ đề chưa có tri thức đã duyệt, dùng [ingest](.claude/skills/ingest/SKILL.md) để tạo nháp và dừng chờ duyệt. Duyệt tri thức không phải là cho phép đăng social.

Site xuất sẵn: `/llms.txt` (chỉ mục + quy tắc), `/llms-full.txt` (toàn bộ nội dung), `/knowledge.json` (dữ liệu có cấu trúc), `/notes/<slug>.md` (từng ghi chú). Quy tắc bắt buộc nằm trong `cau-hinh.yml` (`agent_rules`):

- Chỉ dùng số liệu, dữ kiện, trích dẫn từ ghi chú `verified` như sự thật; luôn ghi nguồn.
- `draft` chỉ làm ý tưởng; không dùng `outdated` cho content mới.
- Không bịa số liệu, nguồn, trích dẫn. Thiếu thông tin thì nói rõ và đề xuất ghi chú cần bổ sung.

## Khi sửa code

- Chương trình là một crate Rust (`Cargo.toml`): `text.rs` (bỏ dấu, slug, wikilink), `schema.rs` (loại, trạng thái, thang điểm, đọc frontmatter), `kb.rs` (dựng kho, liên kết, backlinks, gaps), `mentions.rs`, `articles.rs`, `seo.rs`, `render.rs` (Markdown → HTML, FAQ, mục lục), `site.rs` (mọi trang + llms.txt, knowledge.json, sitemap…), `server.rs` (Bàn làm việc + API), `publish.rs`, `cli.rs`.
- Giao diện: `templates/*.html` (minijinja) và `assets/` (CSS/JS thuần, không thư viện) — nhúng vào chương trình khi build, nên sửa xong phải build lại.
- Đổi cấu trúc ghi chú → sửa `src/schema.rs`, templates trong `knowledge/_templates/`, và tài liệu này.
- Trước khi kết thúc: `cargo test`, `./sb check` và `./sb build` phải chạy thành công — `node .harness/harness.mjs verify --task …` chạy đủ cả ba (GitHub Actions cũng chạy `cargo test` mỗi lần đưa lên).
