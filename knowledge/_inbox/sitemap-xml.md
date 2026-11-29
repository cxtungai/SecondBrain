---
title: Sitemap XML
type: concept
summary: Sitemap là file XML liệt kê các trang của web để công cụ tìm kiếm biết nên đọc trang nào; nó là gợi ý, không đảm bảo trang được lập chỉ mục.
tags: [seo, website]
status: draft
aliases: [Sitemap, sitemap.xml, Sơ đồ trang web, XML sitemap]
sources:
  - title: "Sitemaps XML format (sitemaps.org protocol)"
    url: https://www.sitemaps.org/protocol.html
    author: sitemaps.org
    publisher: sitemaps.org
    date: 2016-11-21
    kind: official
    credibility: 5
    primary: true
    credibility_note: Văn bản chính thức của giao thức Sitemaps; đọc toàn văn. Trang ghi sửa lần cuối ngày 21/11/2016.
    accessed: 2026-11-29
  - title: "Learn about sitemaps"
    url: https://developers.google.com/search/docs/crawling-indexing/sitemaps/overview
    author: Google Search Central
    publisher: Google
    kind: official
    credibility: 5
    primary: true
    credibility_note: Tài liệu chính thức của Google về khi nào cần sitemap; trang không hiện ngày sửa.
    accessed: 2026-11-29
  - title: "Build and submit a sitemap"
    url: https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap
    author: Google Search Central
    publisher: Google
    kind: official
    credibility: 5
    primary: true
    credibility_note: Tài liệu chính thức của Google về cách làm và gửi sitemap, cách Google dùng lastmod, priority, changefreq; trang không hiện ngày sửa.
    accessed: 2026-11-29
created: 2026-11-29
updated: 2026-11-29
research:
  keyword: sitemap
  date: 2026-11-29
  agent: claude
---

**Sitemap** (sơ đồ trang web) là file XML mã hoá UTF-8 liệt kê các địa chỉ trang của một web, để công cụ tìm kiếm biết những trang chủ web muốn được lập chỉ mục (Nguồn [1]). Theo Google, sitemap không đảm bảo mọi trang trong đó được đọc và lập chỉ mục, và gửi sitemap chỉ là một "gợi ý" (Nguồn [2][3]).

## Cách hoạt động

- **Cấu trúc.** File mở bằng thẻ `<urlset>`, mỗi trang là một thẻ `<url>` có thẻ con bắt buộc `<loc>` (địa chỉ trang). Các thẻ khác đều tuỳ chọn: `<lastmod>` (ngày trang sửa lần cuối, không phải ngày tạo sitemap), `<changefreq>` (tần suất thay đổi, chỉ là gợi ý) và `<priority>` (mức ưu tiên 0,0–1,0 so với các trang khác cùng web) (Nguồn [1]).
- **Giới hạn.** Mỗi sitemap tối đa 50.000 địa chỉ và 50 MB khi chưa nén; web lớn hơn thì chia thành nhiều sitemap và gom bằng một file chỉ mục sitemap (Nguồn [1][3]).
- **Vị trí.** Một sitemap chỉ được chứa địa chỉ nằm dưới thư mục của nó, cùng giao thức và tên miền; nên đặt ở gốc web (Nguồn [1]). Google cũng ghi sitemap chỉ có tác dụng với các trang dưới thư mục chứa nó, trừ khi gửi qua Search Console (Nguồn [3]).
- **Cách báo cho công cụ tìm kiếm.** Gửi trong Search Console, qua API của Search Console, hoặc thêm dòng `Sitemap:` vào [[robots-txt|robots.txt]] (Nguồn [3]).

## Google dùng sitemap thế nào

- **Bỏ qua `priority` và `changefreq`** (Nguồn [3]).
- **Dùng `lastmod` nếu ngày đó đúng một cách nhất quán và kiểm được**, ví dụ khớp với lần sửa thật của trang; ngày nên phản ánh lần sửa đáng kể gần nhất (Nguồn [3]). Đây cũng là cách báo Google khi có trang sửa, vì Google không dùng [[indexnow|IndexNow]].
- **Nhận định dạng XML, RSS hoặc Atom, và file chữ** mỗi dòng một địa chỉ (Nguồn [3]).

## Khi nào cần sitemap

Theo Google, web **có thể không cần** sitemap nếu nhỏ (khoảng 500 trang trở xuống), có liên kết nội bộ đầy đủ để bot đi từ trang chủ tới mọi trang quan trọng, hoặc ít trang ảnh, video, tin tức. Web **nên có** sitemap nếu lớn, mới và ít liên kết từ nơi khác, hoặc có nhiều video, ảnh, tin tức. Bỏ một trang khỏi sitemap cũng không ngăn được trang đó được đọc nếu có liên kết tới nó (Nguồn [2]).

## Ví dụ

Trang tri thức [[second-brain|Second Brain]] tự sinh sitemap khi dựng web, mỗi trang có ngày sửa đúng; bản nháp không vào sitemap. Vì web nằm trong thư mục con, robots.txt của web không có tác dụng, nên cần gửi sitemap qua Search Console (xem [[quy-trinh-seo-geo-cho-trang-tri-thuc]]).

## Hiểu sai thường gặp

- **"Có sitemap là trang chắc chắn lên Google."** Không: sitemap chỉ là gợi ý (Nguồn [2][3]).
- **"Đặt priority cao thì Google ưu tiên trang đó."** Google bỏ qua `priority` (Nguồn [3]).
- **"Muốn trang không lên Google thì bỏ khỏi sitemap."** Không đủ: trang vẫn có thể được đọc qua liên kết (Nguồn [2]). Dùng `noindex` (xem [[robots-txt]]).

## Câu hỏi thường gặp

### Web có cần sitemap không?

Web nhỏ, liên kết nội bộ đầy đủ thì có thể không cần; web lớn, mới, hoặc nhiều ảnh, video thì nên có (Nguồn [2]). Chi tiết ở mục "Khi nào cần sitemap".

## Liên quan

- [[seo-va-geo]]
- [[robots-txt]]
- [[indexnow]]
- [[quy-trinh-seo-geo-cho-trang-tri-thuc]]
