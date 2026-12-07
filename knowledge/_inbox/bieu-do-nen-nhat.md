---
title: Biểu đồ nến Nhật
type: concept
summary: Biểu đồ nến Nhật thể hiện giá từng phiên bằng một "cây nến" — thân nến nối giá mở và đóng cửa, bóng nến chỉ giá cao nhất và thấp nhất — và cho thấy bên mua hay bên bán đã thắng phiên đó.
tags: [trading, phan-tich-ky-thuat]
status: draft
aliases: [Nến Nhật, Biểu đồ nến, Candlestick chart, Japanese candlestick]
sources:
  - title: "Introduction to Candlesticks"
    url: https://chartschool.stockcharts.com/table-of-contents/chart-analysis/candlestick-charts/introduction-to-candlesticks
    publisher: StockCharts.com — ChartSchool
    kind: education
    credibility: 3
    credibility_note: Nguồn thứ cấp (trang giáo dục của nhà cung cấp phần mềm biểu đồ) tóm theo sách gốc của Nison và Morris; dùng để diễn giải thêm, cấu tạo nến đã đối chiếu với sách của Nison (Nguồn [6]).
    accessed: 2026-11-25
  - title: "Reading Price Charts Bar by Bar — Chapter 1: Price Action (trích đoạn của nhà xuất bản)"
    url: https://media.wiley.com/product_data/excerpt/52/04704439/0470443952.pdf
    author: Al Brooks
    publisher: Wiley
    date: 2009
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc của tác giả price action hiện đại, đọc toàn văn chương 1; tác giả bán khoá học.
    accessed: 2026-11-25
  - title: "Candlestick chart"
    url: https://en.wikipedia.org/wiki/Candlestick_chart
    publisher: Wikipedia
    kind: other
    credibility: 3
    credibility_note: Bách khoa mở; phần lịch sử trích sách của Steve Nison (có ISBN) nhưng chưa đọc được sách gốc để đối chiếu.
    accessed: 2026-11-25
  - title: "Honma Munehisa"
    url: https://en.wikipedia.org/wiki/Honma_Munehisa
    publisher: Wikipedia
    kind: other
    credibility: 2
    credibility_note: Bách khoa mở; một số câu dẫn từ trang hướng dẫn của sàn môi giới và có chi tiết khó kiểm chứng.
    accessed: 2026-11-25
  - title: "Technische Analyse mit Candlesticks — Kapitel 1: Einleitung (bản đọc thử của nhà xuất bản)"
    url: https://www.m-vg.de/mediafiles/Leseprobe/9783898798433.pdf
    author: Steve Nison
    publisher: FinanzBuch Verlag (bản tiếng Đức của Japanese Candlestick Charting Techniques)
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc của người đưa nến Nhật sang phương Tây; đọc chương mở đầu bản dịch tiếng Đức. Cấu tạo nến và cách đọc giá mở, giá đóng lấy ở bản lược dịch tiếng Việt (Nguồn [6]).
    accessed: 2026-11-25
  - title: "Japanese Candlestick Charting Techniques — bản lược dịch tiếng Việt \"Biểu đồ kỹ thuật hình nến Nhật Bản\""
    author: Steve Nison (phần 1 do Lê Trung Dũng, Nguyễn Thanh Quế lược dịch)
    publisher: New York Institute of Finance (bản gốc tiếng Anh); bản lược dịch không ghi nhà xuất bản
    date: 1991
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc của người đưa nến Nhật sang phương Tây, qua bản lược dịch tiếng Việt; đọc chương 2 (đoạn về Homma) và chương 3 (cấu tạo biểu đồ nến). Bản lược dịch có thể bỏ bớt chi tiết và số trang khác bản gốc, nên dẫn theo chương.
    note: "Dùng cho: định nghĩa, cấu tạo nến, ý nghĩa giá mở và giá đóng"
    accessed: 2026-12-04
created: 2026-11-25
updated: 2026-12-07
research:
  keyword: Price action
  date: 2026-11-25
  agent: claude
---

## 1. Tóm tắt cốt lõi

**Biểu đồ nến Nhật** (candlestick chart) là cách vẽ giá trong đó mỗi phiên (một ngày, một giờ, năm phút…) là một "cây nến" thể hiện bốn mức giá. Giá mở cửa và đóng cửa tạo thành **thân nến**, giá cao nhất và thấp nhất là hai đầu **bóng nến** (còn gọi là râu nến) (Nguồn [6], chương 3). Ưu điểm của nến so với biểu đồ đường là cho thấy ngay **bên mua hay bên bán đã thắng phiên đó**, và thắng áp đảo hay sít sao (Nguồn [1][2]).

## 2. Tri thức chính

### Cấu tạo một cây nến

- **Thân nến** (real body): phần dày nhất của cây nến, khoảng giữa giá mở cửa và giá đóng cửa. Đóng cửa cao hơn mở cửa thì thân rỗng (trắng); đóng cửa thấp hơn thì thân tô kín (đen). Người dùng đổi được màu (Nguồn [6], chương 3); phần mềm ngày nay hay dùng xanh cho nến tăng, đỏ cho nến giảm, nên cần xem quy ước của từng nền tảng (Nguồn [1][3]).
- **Bóng trên, bóng dưới** (shadow, wick): những đường mảnh phía trên và phía dưới thân, thể hiện các mức giá cực trị của phiên. Đỉnh bóng trên là giá cao nhất, đáy bóng dưới là giá thấp nhất phiên (Nguồn [6], chương 3).
- **Thân quan trọng hơn bóng.** Với người Nhật, thân nến là chuyển động giá chính của phiên; bóng nến thường được xem là những dao động bên ngoài (Nguồn [6], chương 3).
- Nến **không cho biết thứ tự** giao dịch giữa lúc mở và lúc đóng cửa (Nguồn [1]). Muốn biết giá đi lên trước hay xuống trước thì phải xem khung thời gian nhỏ hơn (Nguồn [2]).

### Đọc thân nến: ai thắng, thắng mạnh hay yếu

- **Thân dài** = lực mua (hoặc bán) mạnh; **thân ngắn** = giá đi ngang, hai bên giằng co (Nguồn [1]).
- **Nến giảm dài**: phiên mở cửa gần giá cao nhất và đóng cửa gần giá thấp nhất, bên bán kiểm soát. **Nến tăng dài** thì ngược lại: biên độ rộng, mở gần giá thấp nhất, đóng gần giá cao nhất. Nến thân nhỏ thể hiện cuộc giằng co giữa bên mua và bên bán (Nguồn [6], chương 3).
- Vị trí đổi ý nghĩa: một nến giảm dài sau đợt tăng dài có thể đánh dấu bước ngoặt hoặc kháng cự. Sau đợt giảm dài, nó có thể là dấu hiệu bán tháo hoảng loạn (Nguồn [1]).
- **Marubozu** (nến không bóng): tăng thì mở ở giá thấp nhất và đóng ở giá cao nhất; một bên thắng tuyệt đối suốt phiên (Nguồn [1]).
- Mọi thanh chia thành hai loại: **thanh [[xu-huong-gia|xu hướng]]** (có thân rõ, một bên kiểm soát) và **thanh cân bằng** (thân nhỏ, như một vùng đi ngang thu nhỏ). Trong xu hướng mạnh, thanh xu hướng không có bóng ở phía đóng cửa cho thấy sức mạnh kéo dài tới tận cuối phiên (Nguồn [2]).

### Đọc bóng nến: giá đã bị từ chối ở đâu

- **Bóng trên dài, bóng dưới ngắn:** bên mua đã đẩy giá lên cao nhưng bên bán ép giá xuống lại trước khi đóng cửa (Nguồn [1]).
- **Bóng dưới dài, bóng trên ngắn:** bên bán đã đẩy giá xuống sâu nhưng bên mua kéo lên lại (Nguồn [1]). Bóng dưới dài là dấu hiệu lực bán đã bị từ chối và bên mua kiểm soát thanh (Nguồn [2]).
- **Thân nhỏ, hai bóng dài** (con quay, spinning top): lưỡng lự. Sau đợt tăng dài, nó cho thấy bên mua đang yếu đi (Nguồn [1]).
- **Doji** (giá mở ≈ giá đóng): đứng một mình thì trung tính; ý nghĩa đến từ bối cảnh trước và xác nhận sau. Doji chuồn chuồn (bóng dưới dài) và doji bia mộ (bóng trên dài) mang ý nghĩa đảo chiều tuỳ vị trí (Nguồn [1]).

### Giá mở cửa và giá đóng cửa: hai mốc tâm lý của phiên

Người Nhật đặc biệt chú ý tới quan hệ giữa giá mở cửa và giá đóng cửa, vì hai mức này thể hiện "cảm giác" của cả phiên (Nguồn [6], chương 3).

- **Giá mở cửa là hướng ban đầu của phiên.** Một câu nói của người Nhật ví giờ đầu tiên của buổi sáng như bánh lái của cả ngày. Lúc mở cửa, tin tức và tin đồn từ đêm trước được sàng lọc và phản ánh cùng một lúc; sau đó người mua, người bán có một mốc để chờ mua hay bán. Đôi khi các nhà buôn lớn cố lái thị trường ngay lúc mở cửa bằng lệnh mua hoặc bán lớn, người Nhật gọi là "cuộc tấn công buổi sáng" (Nguồn [6], chương 3).
- **Giá đóng cửa là mốc xác nhận.** Người phân tích kỹ thuật thường chờ giá đóng cửa để xác nhận một lần vượt quan trọng, và nhiều hệ thống giao dịch trên máy tính, như đường trung bình, tính bằng giá đóng cửa. Lệnh lớn dồn vào gần lúc đóng cửa để tác động lên giá đóng cửa được gọi là "cuộc tấn công ban đêm" (Nguồn [6], chương 3).
- **Tên gọi mang theo tâm lý.** Nison cho rằng phân tích kỹ thuật là cách duy nhất để đo cảm xúc của thị trường, và tên gọi các mô hình nến làm điều đó rõ hơn: nghe "người treo cổ" hay "mây đen che phủ" là biết thị trường đang yếu; "sao hôm" xuất hiện trước khi trời tối là mô hình giảm, "sao mai" xuất hiện trước bình minh là mô hình tăng (Nguồn [6], chương 3). Các mô hình này ở [[mau-hinh-nen]].

### Đọc nến trong bối cảnh

Một cây nến chỉ là một phần thông tin. Một thanh đảo chiều đơn lẻ không đủ lý do vào lệnh; phải xem nó trong bối cảnh các thanh trước. Ví dụ, một nến bóng dưới dài nhưng chồng lấn nhiều lên các nến trước có thể chỉ là đi ngang ở khung nhỏ hơn (Nguồn [2]). Cách dùng cụ thể:

- nhóm 1–3 nến có hình dạng đặc trưng (búa, nhấn chìm, sao mai…) → xem [[mau-hinh-nen]];
- nến tại [[ho-tro-va-khang-cu|hỗ trợ – kháng cự]] hay đường xu hướng → có ý nghĩa hơn nến giữa khoảng trống (tổng hợp của kho);
- nến làm thanh tín hiệu để vào lệnh → xem [[quy-trinh-giao-dich-price-action]].

### Lịch sử (tóm tắt)

- Câu chuyện thường được kể: thương nhân gạo Munehisa Homma (1724–1803) ở Sakata, Nhật Bản là "cha đẻ" của biểu đồ nến. Ngay Wikipedia cũng chỉ viết là ông "đôi khi được coi là" như vậy (Nguồn [3][4]).
- Theo chính Nison, kỹ thuật nến được người Viễn Đông hoàn thiện qua nhiều thế hệ bằng kinh nghiệm, và đã bị che giấu với phương Tây hơn một trăm năm. Cuốn *Japanese Candlestick Charting Techniques* (1991) của ông lần đầu giới thiệu chi tiết nến Nhật cho phương Tây. Trong cuốn đó, ông kể Homma đã phân tích giá gạo nhiều năm trước để hiểu tâm lý người buôn, và các nguyên tắc giao dịch của Homma về sau được phát triển thành phương pháp biểu đồ nến (Nguồn [6], chương 2). Ông kể đã biết tới nến năm 1987 qua một nữ môi giới người Nhật, người dùng từ "cửa sổ" cho thứ mà phương Tây gọi là khoảng trống giá (Nguồn [5]). Trong cuốn *Beyond Candlesticks* (1994), chính ông viết rằng ít có khả năng Homma đã dùng biểu đồ nến, và nhiều khả năng nó ra đời đầu thời Minh Trị, cuối thế kỷ 19 (Nguồn [3]).

## 3. Ví dụ thực tế & Sai lầm thường gặp

### Ví dụ thực tế

Ví dụ giả định: một phiên mở cửa ở 100, lên cao nhất 108, xuống thấp nhất 97 và đóng cửa ở 105. Cây nến khi đó có:

- thân xanh (tăng) từ 100 lên 105: bên mua thắng phiên;
- bóng trên từ 105 lên 108: bên bán đã ép giá xuống từ đỉnh 108;
- bóng dưới từ 97 lên 100: bên mua đã kéo giá lên từ đáy 97;
- thân (5) chiếm gần một nửa biên độ (11): bên mua thắng nhưng không áp đảo.

### Sai lầm thường gặp & Giới hạn

- **"Nến xanh luôn là phiên tăng."** Màu nến tuỳ phần mềm và có thể đổi (Nguồn [3]).
- **"Một cây nến đẹp là đủ để vào lệnh."** Cần bối cảnh và xác nhận (Nguồn [1][2]).
- **"Doji là tín hiệu đảo chiều."** Đứng một mình thì doji trung tính (Nguồn [1]).
- **"Homma phát minh ra biểu đồ nến."** Điều này còn tranh cãi; chính Nison nghi ngờ nó (Nguồn [3]).

## 4. Liên quan

- [[price-action]] — chủ đề trụ cột
- [[mau-hinh-nen]]
- [[ho-tro-va-khang-cu]]
- [[quy-trinh-giao-dich-price-action]]

### Điểm còn mở

- Cấu tạo nến và ý nghĩa giá mở, giá đóng đọc qua bản lược dịch tiếng Việt sách của Nison (chương 2–3), chưa đối chiếu bản gốc tiếng Anh.
