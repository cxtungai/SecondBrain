@AGENTS.md

## Riêng cho Claude Code

- Khi được nhờ **đọc repo và cài đặt**, làm theo mục **Cài đặt cho agent** trong `AGENTS.md`. Cài cả bước Content từ SecondBrain, không đợi đề bài.
- **Bám theo kế hoạch `KE-HOACH.md`** (người dùng dặn 2026-12-04: "cứ bám theo plan mà làm, tránh đi lệch hướng"). Đầu mỗi phiên, đọc mục tiêu dự án và mục tiêu giai đoạn hiện tại trong file đó. Trước mỗi việc, xem việc đó phục vụ mục tiêu nào; việc nằm ngoài kế hoạch hay trong mục "Không làm" thì nói với người dùng và hỏi trước. Người dùng đổi hướng thì sửa kế hoạch trước rồi mới làm; xong hạng mục nào thì đánh dấu và ghi nhật ký trong file ngay lần đó. Danh sách việc hiện trong app (task list) chỉ là các bước của một lượt; mục tiêu lâu dài nằm ở `KE-HOACH.md`.
- Trả lời người dùng bằng tiếng Việt, ngắn gọn, bằng lời thường — người dùng **không rành kỹ thuật**. Đừng bắt họ gõ lệnh hay sửa YAML; bạn chạy `./sb …` thay họ. Khi cần họ đọc/duyệt: đưa link **Khu duyệt bài** trên web (https://cxtungai.github.io/SecondBrain/duyet/, cập nhật 2–3 phút sau khi bản nháp lên nhánh mặc định). Họ thường dùng web trên trình duyệt (cloud), không chạy chương trình trên máy; Bàn làm việc (bấm đúp `Mo-Second-Brain`) chỉ là lựa chọn phụ.
- Skill của dự án nằm trong `.claude/skills/`: `/ingest <chủ đề hoặc link YouTube>`, `/research <từ khoá>`, `/publish <file>`, `/connect`, `/seo-article <từ khoá>`, `/write-content <đề bài>`, `/quy-trinh-seo-geo [kiem-tra|trang-moi|ten-mien|do-luong]`. Người dùng thường nói bằng lời ("nghiên cứu 7 nguyên lý học tập", "nghiên cứu tài chính Việt Nam 3 ngày qua", "viết bài SEO về …", "đăng bài X") — hãy dùng skill tương ứng. Bài social, kịch bản và video đều bắt đầu từ `/write-content` của SecondBrain; đọc `.claude/skills/write-content/SKILL.md` để lấy công cụ cần dùng.
- **Có cập nhật mới thì cập nhật workflow ngay, trong cùng lần làm** (người dùng dặn 2026-11-29, để không bị sót). Cập nhật mới là: quy tắc người dùng vừa dặn, cách làm mới vừa tìm ra, script mới, hướng nghiên cứu mới. Ghi vào đúng chỗ để phiên sau (trên máy, trên cloud, agent khác) cũng làm theo:

  | Loại cập nhật | Ghi vào |
  | --- | --- |
  | Mục tiêu dự án, mục tiêu giai đoạn, tiêu chí "xong", bước tiếp theo, việc không làm | `KE-HOACH.md` |
  | Quy tắc viết bài, nguồn, cấu trúc ghi chú, hướng nghiên cứu | `AGENTS.md` (mục liên quan, và mục "Quy trình" nếu đổi các bước); `knowledge/_templates/` nếu đổi khung bài |
  | Cách tìm, đọc, chấm nguồn; script đọc nguồn | `.claude/skills/research/` (`SKILL.md`, `references/`, `scripts/`) |
  | SEO/GEO, từ khoá, câu hỏi người đọc | `.claude/skills/quy-trinh-seo-geo/` (`SKILL.md`, `NHAT-KY.md`, `trang-thai.md`, `tu-khoa/`) |
  | Đăng bài, kết nối, viết bài SEO, viết content | skill `publish`, `connect`, `seo-article`, `write-content` |
  | Lỗi đã gặp và cách tránh | `.harness/LESSONS.md` |
  | Riêng cho Claude Code | file này (`CLAUDE.md`) |

  Trước khi báo xong việc, tự hỏi: "điều mới lần này đã nằm trong workflow chưa?", rồi nói với người dùng đã ghi vào file nào. Bộ nhớ riêng của Claude trên máy không thay được workflow trong repo, vì phiên cloud và agent khác không đọc được.
- Bản nháp nghiên cứu luôn vào `knowledge/_inbox/`; chỉ đăng khi người dùng nói đã duyệt, hoặc họ tự bấm Duyệt & đăng (trên web hay Bàn làm việc). Người dùng dán câu "Sửa bản nháp "…" (knowledge/_inbox/x.md): …" là họ bấm nút "Nhờ Claude sửa" ở Khu duyệt bài: sửa file đó, `./sb check`, rồi đẩy lên luôn (bản nháp không cần hỏi).
- Bài viết SEO/GEO (`articles/`) chỉ dùng dữ kiện từ ghi chú tri thức; không sửa tri thức để hợp từ khoá.
- "Đưa lên web" = commit & push lên nhánh mặc định (Bàn làm việc có nút làm việc này). Hỏi trước khi push nếu người dùng chưa nhờ.
  - Ngoại lệ (người dùng dặn 2026-11-25): bản nháp chờ duyệt — ghi chú trong `knowledge/_inbox/`, bài viết `status: draft` — thì commit & push luôn, **không cần hỏi**, để họ đọc trên Bàn làm việc ở máy. Bản nháp không lên web cho tới khi họ duyệt. Việc đăng (`verified`/`published`) và thay đổi chương trình vẫn theo quy tắc trên.
- **Máy tính và cloud chạy song song**, chung một kho trên GitHub (nhánh mặc định là bản chính; xem nhánh: `git remote show origin | grep HEAD`). Bàn làm việc tự lấy bản mới khi mở và trước khi đưa lên web, gộp được thì tự gộp, không gộp được thì dừng và giữ nguyên bài trên máy.
  - Đầu mỗi việc trên máy: `git pull` trước khi sửa. Đừng sửa cùng một bài ở hai nơi cùng lúc.
  - Phiên cloud thường làm trên nhánh `claude/…` riêng. Bản nháp hay thay đổi làm trên cloud chỉ hiện ở máy (mục "Chờ bạn duyệt") và trên web khi đã vào nhánh mặc định: khi người dùng bảo "đưa lên web" / "gửi về máy" / "đồng bộ", `git fetch origin <nhánh-mặc-định> && git merge origin/<nhánh-mặc-định>`, rồi `git push origin HEAD:<nhánh-mặc-định>`.
  - Người dùng nhờ "gộp thay đổi từ GitHub": `git pull --no-rebase`, sửa xung đột (giữ nội dung cả hai bên nếu được, hỏi khi hai bên mâu thuẫn), `./sb check`, commit, push.
- Skill: skill trong `.claude/skills/` của repo chạy được cả trên máy lẫn cloud. Skill cài riêng trên máy (`~/.claude/skills/`, plugin) chỉ có trên máy đó; muốn dùng trên cloud thì chép thư mục skill vào `.claude/skills/` rồi commit — trừ skill chứa mật khẩu/khoá API hoặc cần phần mềm chỉ có trên máy.
- **Harness (skill `project-harness`)** — áp dụng cả trên máy lẫn cloud cho việc lớn: sửa chương trình (`src/`, `templates/`, `assets/`), nghiên cứu/viết nhiều bài một lượt, sửa hàng loạt tri thức. Đọc `.harness/WORKFLOW.md` và `.harness/README.md`; `node .harness/harness.mjs start --project secondbrain …` → làm → `checkpoint` → `verify` (chạy `./sb check` + test harness) → viết `review-evidence.md` → `review` → `finish`. Ghi bài học có bằng chứng vào `.harness/LESSONS.md`. `finish` không thay cho việc người dùng duyệt hay "đưa lên web". Việc nhỏ chỉ cần `./sb check`. Đầu phiên cloud mới: `node .harness/harness.mjs doctor`.
- Lần đầu trên máy người dùng: nếu `./sb` báo không tải được chương trình, kiểm tra mạng / bản phát hành `ban-moi-nhat` trên GitHub; máy có Rust thì `./sb` tự build từ mã nguồn. Người dùng nhờ "cập nhật chương trình" (vd. sau khi code đổi trên cloud): `./sb cap-nhat` — trên Windows nhờ họ đóng cửa sổ Second Brain trước.
