---
title: robots.txt
type: concept
summary: robots.txt là file đặt ở gốc tên miền, cho bot biết được đọc những đường dẫn nào; nó điều khiển việc bot đọc trang, không chặn được trang hiện trên Google.
tags: [seo, website]
status: draft
aliases: [Robots.txt, file robots, Robots Exclusion Protocol, REP]
sources:
  - title: "RFC 9309: Robots Exclusion Protocol"
    url: https://www.rfc-editor.org/rfc/rfc9309.html
    author: M. Koster, G. Illyes, H. Zeller, L. Sassman
    publisher: IETF (RFC Editor)
    date: 2022-09
    kind: official
    credibility: 5
    primary: true
    credibility_note: Chuẩn chính thức của robots.txt (Standards Track, IETF); các đồng tác giả gồm người của Google. Đọc toàn văn.
    accessed: 2026-11-29
  - title: "Introduction to robots.txt"
    url: https://developers.google.com/search/docs/crawling-indexing/robots/intro
    author: Google Search Central
    publisher: Google
    kind: official
    credibility: 5
    primary: true
    credibility_note: Tài liệu chính thức của Google về cách Google dùng robots.txt; trang không hiện ngày sửa.
    accessed: 2026-11-29
created: 2026-11-29
updated: 2026-11-29
research:
  keyword: robots.txt
  date: 2026-11-29
  agent: claude
---

**robots.txt** là file văn bản đặt ở gốc tên miền, ghi những quy tắc mà bot của công cụ tìm kiếm được đề nghị tuân theo khi đọc các đường dẫn của web. Chuẩn chính thức là RFC 9309 (tháng 9/2022): file phải tên là `/robots.txt`, viết thường, nằm ở đường dẫn cao nhất của tên miền, mã hoá UTF-8 và là văn bản thuần (Nguồn [1], mục 2.3). Theo Google, robots.txt chủ yếu dùng để bot không gửi quá nhiều yêu cầu làm quá tải web, và **không phải cách để giữ một trang khỏi Google** (Nguồn [2]).

## Cách hoạt động

- **Nhóm quy tắc.** File gồm các nhóm; mỗi nhóm mở bằng một hay nhiều dòng `user-agent` (tên bot), theo sau là các dòng `allow` và `disallow`. Tên bot so khớp không phân biệt chữ hoa, chữ thường. Không nhóm nào khớp tên bot thì dùng nhóm `*`; không có nhóm `*` thì không quy tắc nào áp dụng (Nguồn [1], mục 2.1, 2.2.1).
- **Quy tắc dài nhất thắng.** Đường dẫn so khớp có phân biệt chữ hoa, chữ thường. Khi nhiều quy tắc cùng khớp, bot dùng quy tắc cụ thể nhất (dài nhất); không quy tắc nào khớp thì đường dẫn được phép đọc. Ký tự `*` thay cho chuỗi bất kỳ, `$` đánh dấu chỗ kết thúc, `#` mở đầu ghi chú (Nguồn [1], mục 2.2.2, 2.2.3).
- **Khi không đọc được file.** File trả lỗi 4xx thì bot được đọc mọi trang. Lỗi 5xx hoặc lỗi mạng thì bot phải coi như **cấm toàn bộ**; nếu tình trạng kéo dài (ví dụ 30 ngày), bot có thể coi như không có file hoặc dùng bản đã lưu (Nguồn [1], mục 2.3.1.3, 2.3.1.4).
- **Lưu tạm và giới hạn.** Bot không nên dùng bản đã lưu quá 24 giờ, trừ khi không tải lại được file. Bot phải đọc được ít nhất 500 KiB đầu của file (Nguồn [1], mục 2.4, 2.5).
- **Không phải lớp bảo mật.** Theo RFC 9309, các quy tắc này không phải là cơ chế cấp quyền truy cập, và không thay được biện pháp bảo mật thật; các đường dẫn ghi trong file còn để lộ cho ai cũng đọc được (Nguồn [1], mục 1, 3).

## robots.txt và noindex

Google viết rõ: muốn trang không hiện trên Google thì dùng `noindex` hoặc đặt mật khẩu, không dùng robots.txt. Một đường dẫn bị chặn trong robots.txt vẫn có thể hiện trong kết quả tìm kiếm, không kèm mô tả, nếu trang khác liên kết tới nó, vì Google có thể lập chỉ mục đường dẫn mà không cần vào trang (Nguồn [2]). Google cũng nêu các giới hạn khác: không phải công cụ tìm kiếm nào cũng tuân theo robots.txt, và các bot có thể hiểu cú pháp khác nhau (Nguồn [2]).

Hệ quả (tổng hợp của kho): muốn chặn một trang khỏi kết quả tìm kiếm bằng `noindex`, thì **đừng** chặn trang đó trong robots.txt, vì bot phải vào được trang mới thấy thẻ `noindex`.

## Ví dụ

Trang tri thức [[second-brain|Second Brain]] nằm trong thư mục con của GitHub Pages (`/SecondBrain/`), nên file robots.txt của web không nằm ở gốc tên miền và không có tác dụng (Nguồn [1], mục 2.3). Bản nháp được chặn bằng thẻ `noindex` trên từng trang; chi tiết ở [[quy-trinh-seo-geo-cho-trang-tri-thuc]].

## Hiểu sai thường gặp

- **"Chặn trong robots.txt là trang biến khỏi Google."** Không: trang vẫn có thể hiện nếu có liên kết tới nó (Nguồn [2]).
- **"robots.txt giấu được trang bí mật."** Không: file ai cũng đọc được, và chuẩn nói rõ nó không phải biện pháp bảo mật (Nguồn [1], mục 3).
- **"Đặt robots.txt trong thư mục con cũng được."** Không: file phải nằm ở gốc tên miền (Nguồn [1], mục 2.3).

## Câu hỏi thường gặp

### Nên dùng robots.txt hay noindex để chặn Google?

Muốn trang không hiện trên Google thì dùng `noindex` (hoặc mật khẩu); robots.txt chỉ điều khiển việc bot đọc trang (Nguồn [2]). Lý do ở mục "robots.txt và noindex".

## Liên quan

- [[seo-va-geo]]
- [[sitemap-xml]]
- [[quy-trinh-seo-geo-cho-trang-tri-thuc]]
- [[llms-txt]]
