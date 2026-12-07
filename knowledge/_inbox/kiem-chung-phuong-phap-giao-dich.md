---
title: Kiểm chứng phương pháp giao dịch
type: framework
summary: Kiểm chứng là kiểm tra một cách giao dịch có lợi thế thật hay chỉ trông tốt nhờ may mắn. Càng thử nhiều cấu hình trên cùng dữ liệu, kết quả đẹp càng dễ là giả.
tags: [trading, phan-tich-ky-thuat]
status: draft
aliases: [Backtest, Kiểm thử quá khứ, Backtest overfitting, Quá khớp, Data-snooping, Đào dữ liệu, Out-of-sample, Nhật ký giao dịch]
sources:
  - title: "Pseudo-Mathematics and Financial Charlatanism: The Effects of Backtest Overfitting on Out-of-Sample Performance"
    url: https://carmamaths.org/jon/backtest.pdf
    author: David H. Bailey, Jonathan M. Borwein, Marcos López de Prado, Qiji Jim Zhu
    publisher: Notices of the American Mathematical Society 61(5), 458–471
    date: 2014-05
    kind: paper
    credibility: 5
    primary: true
    credibility_note: Bài có bình duyệt, đặt ra khái niệm độ dài kiểm thử tối thiểu (MinBTL) cho bài toán quá khớp; đọc toàn văn bản của tác giả (bản ngày 1/4/2014). Phần chứng minh dùng giả định toán học (lợi nhuận độc lập, phân phối chuẩn).
    accessed: 2026-11-26
  - title: "Data-Snooping, Technical Trading Rule Performance, and the Bootstrap"
    url: https://bashtage.github.io/kevinsheppard.com/files/teaching/mfe/advanced-econometrics/Sullivan_Timmermann_White.pdf
    author: Ryan Sullivan, Allan Timmermann, Halbert White
    publisher: The Journal of Finance 54(5), 1647–1691
    date: 1999-10
    kind: paper
    credibility: 5
    primary: true
    credibility_note: Nghiên cứu có bình duyệt trên tạp chí tài chính hàng đầu, kiểm định gần 8.000 quy tắc kỹ thuật trên 100 năm dữ liệu Dow Jones; đọc bản bài đăng tạp chí (tệp do một giảng viên đăng để dạy).
    accessed: 2026-11-26
  - title: "Foundations of Technical Analysis: Computational Algorithms, Statistical Inference, and Empirical Implementation"
    url: https://www.nber.org/papers/w7613
    author: Andrew W. Lo, Harry Mamaysky, Jiang Wang
    publisher: National Bureau of Economic Research — Working Paper 7613
    date: 2000-03
    kind: paper
    credibility: 5
    credibility_note: Nghiên cứu định lượng của các nhà kinh tế MIT; đọc toàn văn bản NBER.
    accessed: 2026-11-25
  - title: "The New Sell and Sell Short (2nd ed.) — Chapter 3: Good Records Lead to Good Trading (phần xem trước)"
    url: https://www.oreilly.com/library/view/the-new-sell/9781118005576/h1_elde_9781118005576_oeb_c03_r1.html
    author: Alexander Elder
    publisher: Wiley (qua O'Reilly)
    date: 2011
    kind: book
    credibility: 3
    primary: true
    credibility_note: Sách của chính người thực hành về ghi chép giao dịch; chỉ đọc được phần xem trước. Tác giả bán sách và khoá học.
    accessed: 2026-11-26
  - title: "How I Trade and Invest in Stocks and Bonds"
    url: https://archive.org/details/cu31924031269552
    author: Richard D. Wyckoff
    publisher: The Magazine of Wall Street
    date: 1922
    kind: book
    credibility: 4
    primary: true
    credibility_note: Tài liệu gốc của Wyckoff, đọc trọn 14 chương (bản in lần thứ 5, 1925).
    accessed: 2026-11-25
created: 2026-11-26
updated: 2026-12-07
research:
  keyword: Price action
  date: 2026-11-26
  agent: claude
---

## 1. Tóm tắt cốt lõi

**Kiểm chứng phương pháp giao dịch** là kiểm tra xem một cách giao dịch có lợi thế thật hay chỉ trông tốt nhờ may mắn, trước khi dùng tiền thật. Cách phổ biến nhất là **kiểm thử quá khứ** (backtest): mô phỏng xem cách đó đã cho kết quả ra sao trên dữ liệu cũ. Bailey và cộng sự chứng minh rằng chỉ cần thử một số không nhiều cấu hình khác nhau là đã dễ tìm được một cấu hình có kết quả quá khứ rất đẹp, hiện tượng họ gọi là **quá khớp khi kiểm thử** (backtest overfitting). Thử càng nhiều cấu hình, xác suất kết quả bị quá khớp càng cao (Nguồn [1]).

## 2. Tri thức chính

### Bước 1 — Viết cách giao dịch thành quy tắc đủ rõ

Muốn kiểm chứng thì phải biết chính xác mình đang kiểm cái gì: bối cảnh, setup, điểm vào, dừng lỗ, mục tiêu (xem [[quy-trinh-giao-dich-price-action]]). Với giới nghiên cứu, tính chủ quan là rào cản lớn nhất khi muốn kiểm chứng [[phan-tich-ky-thuat|phân tích kỹ thuật]]: cách đọc biểu đồ bằng mắt phải được biến thành quy tắc mà máy tính làm lại được (Nguồn [3]). Price action theo kiểu tự đọc từng thanh vì vậy rất khó kiểm bằng dữ liệu quá khứ.

### Bước 2 — Hiểu kiểm thử quá khứ nói được gì

- **Trong mẫu và ngoài mẫu.** Kết quả trên chính dữ liệu dùng để chọn ra cách giao dịch gọi là kết quả **trong mẫu** (in-sample). Kết quả trên dữ liệu chưa từng dùng gọi là **ngoài mẫu** (out-of-sample). Bailey và cộng sự nhận xét phần lớn nghiên cứu công bố chiến lược sinh lời chỉ báo cáo kết quả trong mẫu (Nguồn [1]).
- **Đào dữ liệu** (data-snooping): khi một bộ dữ liệu được dùng nhiều lần để chọn mô hình, luôn có khả năng kết quả tốt chỉ là ngẫu nhiên chứ không phải nhờ phương pháp (Nguồn [2], tr. 1647–1648).

### Bước 3 — Đếm và ghi lại mọi lần thử

- Bailey và cộng sự: khi một kết quả kiểm thử không báo đã thử bao nhiêu cấu hình để chọn ra nó, người khác **không thể** đánh giá rủi ro quá khớp (Nguồn [1]).
- **Ví dụ của họ:** nếu chỉ có 5 năm dữ liệu thì không nên thử quá 45 cấu hình độc lập. Thử nhiều hơn thì gần như chắc chắn tìm được một chiến lược có tỷ số Sharpe (lợi nhuận so với rủi ro) trong mẫu bằng 1, trong khi kỳ vọng ngoài mẫu bằng 0. Với 2 năm dữ liệu, chỉ cần thử 7 cấu hình là đã đạt mức đó (Nguồn [1], mục 3).
- Kết luận của họ: **càng thử nhiều, càng phải đòi kết quả trong mẫu cao hơn** (Nguồn [1], mục 9).

### Bước 4 — Giữ lại một phần dữ liệu chưa dùng

Cách "giữ lại" (hold-out) là để riêng một phần dữ liệu, không dùng nó khi chọn cách giao dịch, rồi mới dùng nó để kiểm. Bailey và cộng sự nhận xét rất hiếm nghiên cứu làm bước này (Nguồn [1]). Sullivan, Timmermann và White làm đúng như vậy với 10 năm dữ liệu Dow Jones (1987–1996) mà nghiên cứu trước chưa dùng, và kết quả đẹp trước đó không còn (Nguồn [2]); xem phần "Ví dụ áp dụng".

### Bước 5 — Tính chi phí và điều kiện thực tế

Phí giao dịch và việc có bán khống được hay không có thể làm một quy tắc "thắng trên giấy" thành không có lãi. Sullivan và cộng sự kiểm thêm trên hợp đồng tương lai chỉ số S&P 500, nơi chi phí dễ kiểm soát và bán khống không bị hạn chế (Nguồn [2]). Khi tự kiểm, tính cả phí và việc lệnh có khớp đúng mức đặt hay không (xem [[cac-loai-lenh-giao-dich]]).

### Bước 6 — Giao dịch thử và ghi nhật ký trước khi dùng tiền thật

- Tập giao dịch trên giấy hai, ba năm trước khi dùng tiền thật. Wyckoff, người đặt ra phương pháp mang tên ông, học 8 năm mới bắt đầu đầu tư, rồi 6 năm sau nữa mới giao dịch (Nguồn [5], tr. 17–18, 159).
- Ghi chép tốt biến trải nghiệm thoáng qua thành bài học có thể xem lại. Một lệnh hay vài lệnh thắng không làm bạn thành người thắng; cần một chuỗi lệnh có kết quả tốt trong thời gian dài (Nguồn [4]).
- Kết quả giao dịch thử và nhật ký lệnh thật cũng là dữ liệu: đếm số lệnh, tỷ lệ thắng, lời và lỗ trung bình, rồi so với phương trình lời/lỗ ở [[quy-trinh-giao-dich-price-action]].

## 3. Ví dụ thực tế & Sai lầm thường gặp

### Ví dụ thực tế

Sullivan, Timmermann và White (1999) kiểm lại nghiên cứu của Brock, Lakonishok và LeBaron (1992), vốn thấy 26 quy tắc kỹ thuật đều thắng việc giữ tiền mặt trên dữ liệu Dow Jones (Nguồn [2]):

1. **Mở rộng phép thử:** họ dựng gần 8.000 biến thể quy tắc và áp lên 100 năm dữ liệu Dow Jones (1897–1996) (Nguồn [2]).
2. **Trong giai đoạn cũ (1897–1986):** một số quy tắc vẫn thắng mốc chuẩn kể cả sau khi đã tính tới việc thử nhiều quy tắc (Nguồn [2]).
3. **Ngoài mẫu (1987–1996):** xác suất để quy tắc tốt nhất thật ra không thắng mốc chuẩn là gần 12%, nên theo các mức ý nghĩa thông thường hầu như không có bằng chứng quy tắc kỹ thuật có giá trị kinh tế trong giai đoạn này (Nguồn [2]).
4. **Ảnh hưởng của việc đào dữ liệu:** với quy tắc tốt nhất theo lợi nhuận trung bình ở giai đoạn 1987–1996, nếu chỉ kiểm riêng quy tắc đó thì trông rất có ý nghĩa (p = 0,000); tính cả việc nó được chọn ra từ cả "vũ trụ" quy tắc thì p = 0,341, tức không có ý nghĩa (Nguồn [2], Bảng VI).
5. **Hợp đồng tương lai S&P 500 (1984–1996):** không có bằng chứng các quy tắc thắng mốc chuẩn (Nguồn [2]).

### Sai lầm thường gặp & Giới hạn

- Nghiên cứu của Sullivan và cộng sự là về các quy tắc kỹ thuật viết được thành công thức, trên chỉ số Mỹ; nó không kiểm trực tiếp cách đọc biểu đồ bằng mắt kiểu price action. Bằng chứng khác ở [[nghien-cuu-hieu-qua-phan-tich-ky-thuat]].
- Các con số của Bailey và cộng sự (45 cấu hình cho 5 năm…) dựa trên giả định toán học và tỷ số Sharpe; chúng minh hoạ mức độ, không phải ngưỡng cho mọi trường hợp (Nguồn [1]).
- Lời khuyên giao dịch thử, ghi nhật ký là kinh nghiệm của người thực hành (Wyckoff, Elder), không phải kết quả nghiên cứu.

## 4. Liên quan

- [[price-action]] — chủ đề trụ cột
- [[nghien-cuu-hieu-qua-phan-tich-ky-thuat]]
- [[ty-le-nha-giao-dich-ca-nhan-thua-lo]]
- [[quy-trinh-giao-dich-price-action]]
- [[quan-ly-rui-ro-giao-dich]]

### Điểm còn mở

- Chưa có nghiên cứu nào trong kho kiểm chứng trực tiếp price action kiểu Brooks (đọc từng thanh bằng mắt).
- Chưa đọc tài liệu gốc về cách kiểm thử "đi tới" (walk-forward) hay kiểm định thống kê cho người giao dịch cá nhân.
