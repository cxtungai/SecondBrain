---
title: Các loại lệnh giao dịch
type: concept
summary: Lệnh thị trường chắc khớp, không chắc giá; lệnh giới hạn chắc giá, có thể không khớp; lệnh dừng chờ giá chạm mức đặt trước. MetaTrader 5 và sàn crypto đều có các lệnh này.
tags: [trading]
status: draft
aliases: [Lệnh giao dịch, Order types, Lệnh thị trường, Lệnh giới hạn, Lệnh dừng, Stop order, Stop-loss order, Buy Stop, Sell Stop, Buy Limit, Sell Limit, Stop Limit, Trailing stop]
sources:
  - title: "Types of Orders"
    url: https://www.investor.gov/introduction-investing/investing-basics/how-stock-markets-work/types-orders
    publisher: U.S. Securities and Exchange Commission (SEC) — Investor.gov
    kind: official
    credibility: 5
    primary: true
    credibility_note: Trang giáo dục nhà đầu tư của cơ quan quản lý chứng khoán Mỹ; định nghĩa chính thức các loại lệnh phổ biến.
    accessed: 2026-11-26
  - title: "Investor Bulletin: Stop, Stop-Limit, and Trailing Stop Orders"
    url: https://www.investor.gov/additional-resources/news-alerts/alerts-bulletins/investor-bulletin-stop-stop-limit-trailing-stop
    publisher: SEC — Office of Investor Education and Assistance
    date: 2017-07-13
    kind: official
    credibility: 5
    primary: true
    credibility_note: Bản tin chính thức của SEC (cập nhật 18/8/2026) về lệnh dừng, dừng giới hạn, dừng kéo theo và rủi ro khi dùng.
    accessed: 2026-11-26
  - title: "How to Trade Price Action Manual (trang giới thiệu)"
    url: https://www.brookstradingcourse.com/how-to-trade-price-action-manual/
    author: Al Brooks
    publisher: Brooks Trading Course
    kind: blog
    credibility: 2
    primary: true
    credibility_note: Trang của chính tác giả, trên trang bán khoá học; dùng cho lời khuyên của Brooks về cách vào lệnh.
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
  - title: "MetaTrader 5 Help — Trade Orders (General Concepts)"
    url: https://www.metatrader5.com/en/terminal/help/trading/general_concept
    author: MetaQuotes
    publisher: MetaQuotes
    kind: official
    credibility: 4
    primary: true
    credibility_note: Hướng dẫn của chính hãng làm phần mềm MetaTrader 5; mô tả cách các lệnh hoạt động trong phần mềm.
    accessed: 2026-11-29
  - title: "Types of Order on Binance Futures"
    url: https://www.binance.com/en/support/faq/360033779452
    author: Binance
    publisher: Binance
    date: 2026-04-07
    kind: official
    credibility: 3
    primary: true
    credibility_note: Trang hướng dẫn của chính sàn về lệnh trên sàn hợp đồng của sàn; sàn có lợi ích kinh doanh. Trang về lệnh của sàn giao ngay (có lệnh OCO) kho chưa đọc.
    accessed: 2026-11-29
created: 2026-11-26
updated: 2026-11-29
research:
  keyword: Price action
  date: 2026-11-26
  agent: claude
---

## Định nghĩa

**Lệnh giao dịch** là chỉ thị mua hoặc bán gửi qua công ty môi giới hay sàn giao dịch. Theo SEC (Ủy ban Chứng khoán Mỹ), ba loại lệnh phổ biến nhất là **lệnh thị trường**, **lệnh giới hạn** và **lệnh dừng**. Mỗi loại đổi một thứ lấy một thứ: lệnh thị trường chắc chắn được khớp nhưng không chắc giá, lệnh giới hạn chắc giá nhưng chỉ khớp khi giá chạm mức đã đặt (Nguồn [1]). Phần mềm giao dịch MetaTrader 5 và sàn hợp đồng crypto của Binance có các lệnh cùng loại, dưới tên tiếng Anh (Nguồn [5][6]).

## Mục tiêu bài học

Sau bài này bạn sẽ:

- phân biệt được lệnh thị trường, lệnh giới hạn, lệnh dừng và lệnh dừng giới hạn: mỗi loại đảm bảo điều gì và không đảm bảo điều gì;
- chọn được loại lệnh hợp với từng việc: vào lệnh, chốt lời, cắt lỗ;
- nhận ra được các lệnh này dưới tên Buy Limit, Buy Stop, Sell Stop… trên MetaTrader 5 và trên sàn crypto.

## Giải thích

### Bốn loại lệnh cơ bản (theo SEC)

| Loại lệnh | Cách hoạt động | Đảm bảo | Không đảm bảo |
| --- | --- | --- | --- |
| **Lệnh thị trường** (market order) | Mua hoặc bán ngay, thường khớp quanh giá chào bán (khi mua) hoặc giá chào mua (khi bán) | Được khớp | Giá khớp: giá giao dịch gần nhất chưa chắc là giá bạn được khớp (Nguồn [1]) |
| **Lệnh giới hạn** (limit order) | Mua ở giá đặt hoặc thấp hơn; bán ở giá đặt hoặc cao hơn | Giá khớp không tệ hơn giá đặt | Được khớp: lệnh chỉ khớp nếu giá chạm mức đặt (Nguồn [1]) |
| **Lệnh dừng** (stop order, stop-loss order) | Chờ giá chạm **giá dừng**, khi đó lệnh thành lệnh thị trường | Lệnh được kích hoạt khi giá chạm mức dừng | Giá khớp: có thể lệch xa giá dừng (Nguồn [1][2]) |
| **Lệnh dừng giới hạn** (stop-limit order) | Chờ giá chạm giá dừng, khi đó lệnh thành lệnh giới hạn | Giá khớp không tệ hơn giá giới hạn | Được khớp: giá có thể chạy qua mức giới hạn và lệnh không khớp (Nguồn [2]) |

- **Lệnh dừng mua** đặt **trên** giá thị trường hiện tại; lệnh dừng bán đặt **dưới** giá thị trường hiện tại. Người đang giữ một tài sản thường dùng lệnh dừng bán để giới hạn thua lỗ hoặc giữ lãi (Nguồn [1][2]).
- **Giá dừng chỉ là điểm kích hoạt**, không phải giá được khớp. Theo SEC, giá khớp có thể lệch đáng kể so với giá dừng, tuỳ lượng lệnh đối ứng lúc đó. Một biến động ngắn cũng có thể kích hoạt lệnh dừng và khớp ở giá tệ hơn nhiều so với giá đóng cửa hôm đó (Nguồn [2]).
- **Lệnh dừng kéo theo** (trailing stop): giá dừng không cố định mà cách giá thị trường một khoảng (theo phần trăm hoặc số tiền). Giá đi theo hướng có lợi thì giá dừng dời theo; giá đi ngược thì giá dừng đứng yên (Nguồn [2]).
- **Không phải nơi nào cũng có đủ các loại lệnh**, và mỗi nơi có thể dùng giá khớp gần nhất hoặc giá chào để xét lệnh dừng đã được kích hoạt chưa. SEC khuyên hỏi rõ công ty môi giới (Nguồn [2]).

### Tên lệnh trên MetaTrader 5 và sàn crypto

Trên **MetaTrader 5**, các lệnh chờ được đặt tên theo chiều mua bán và vị trí so với giá hiện tại (Nguồn [5]):

| Tên lệnh | Đặt ở đâu | Khi nào khớp |
| --- | --- | --- |
| **Buy Limit** | Dưới giá hiện tại | Mua khi giá chào bán bằng hoặc thấp hơn mức đặt |
| **Sell Limit** | Trên giá hiện tại | Bán khi giá chào mua bằng hoặc cao hơn mức đặt |
| **Buy Stop** | Trên giá hiện tại | Mua khi giá chào bán bằng hoặc cao hơn mức đặt |
| **Sell Stop** | Dưới giá hiện tại | Bán khi giá chào mua bằng hoặc thấp hơn mức đặt |
| **Buy Stop Limit** | Mức dừng trên giá hiện tại, giá giới hạn dưới mức dừng | Giá chạm mức dừng thì phần mềm đặt một lệnh Buy Limit ở giá giới hạn |
| **Sell Stop Limit** | Mức dừng dưới giá hiện tại, giá giới hạn trên mức dừng | Giá chạm mức dừng thì phần mềm đặt một lệnh Sell Limit ở giá giới hạn |

- **Stop Loss** và **Take Profit** gắn vào một vị thế đang mở: Stop Loss để hạn chế lỗ khi giá đi ngược, Take Profit để chốt lời khi giá tới một mức. Khi được kích hoạt, cả hai đóng toàn bộ vị thế (Nguồn [5]).
- Hướng dẫn của MetaTrader 5 không nói lệnh dừng được đảm bảo giá; với lệnh thị trường, người đặt lệnh chấp nhận khớp ở giá thị trường lúc đó (Nguồn [5]).

Trên **sàn hợp đồng crypto của Binance**, các lệnh cơ bản có tên (Nguồn [6]):

- **Limit**: đặt ở một giá cụ thể hoặc tốt hơn; không đảm bảo được khớp.
- **Market**: khớp ngay ở giá tốt nhất đang có; có thể bị trượt giá, tức khớp ở giá khác giá mình dự tính.
- **Stop Limit**: khi giá chạm giá dừng thì thành lệnh giới hạn, mua hoặc bán ở giá giới hạn hoặc tốt hơn.
- **Stop Market**: khi giá chạm giá dừng thì thành lệnh thị trường.
- **Trailing Stop**: lệnh dừng đi theo giá ở một khoảng cách phần trăm định trước (gọi là callback rate) và không lùi lại theo chiều ngược.

Tên gọi và cách xét kích hoạt khác nhau giữa các nền tảng; đọc hướng dẫn của nơi mình dùng, như SEC khuyên (Nguồn [2]).

### Lệnh dừng trong price action

- **Vào lệnh bằng lệnh dừng.** Brooks khuyên người mới vào lệnh bằng lệnh dừng (Nguồn [3]): lệnh chỉ khớp khi giá đã đi theo hướng mình dự định. Ví dụ của ông: bán ở một bước giá dưới đáy thanh tín hiệu (Nguồn [4]). Mua thì đối xứng: lệnh dừng mua (Buy Stop) đặt trên đỉnh thanh tín hiệu.
- **Cắt lỗ bằng lệnh dừng.** Lệnh dừng bán dưới giá mua (hoặc lệnh dừng mua trên giá bán khống) giới hạn thua lỗ nếu giá đi ngược (Nguồn [1][2]). Cách chọn mức dừng lỗ có ở [[quy-trinh-giao-dich-price-action]]; khối lượng lệnh có ở [[quan-ly-rui-ro-giao-dich]].

## Ví dụ

Bạn mua vàng ở 4.000 USD/ounce và muốn cắt lỗ nếu giá xuống 3.950 USD (số giả định).

- **Lệnh dừng bán (Sell Stop, hoặc Stop Loss gắn vào vị thế), giá dừng 3.950:** khi giá chạm 3.950, lệnh khớp ở giá thị trường lúc đó. Nếu giá rơi nhanh, bạn có thể bị khớp ở 3.940 hay thấp hơn (Nguồn [2]).
- **Lệnh dừng giới hạn, giá dừng 3.950, giá giới hạn 3.945:** bạn không bán dưới 3.945. Nhưng nếu giá rơi thẳng xuống 3.900, lệnh không khớp và bạn vẫn giữ vị thế đang lỗ (Nguồn [2]).

## Hiểu sai thường gặp

- **"Đặt lệnh dừng ở 3.950 thì chắc chắn bán được ở 3.950."** Giá dừng chỉ kích hoạt lệnh; giá khớp có thể lệch xa (Nguồn [2]).
- **"Lệnh dừng giới hạn an toàn hơn lệnh dừng."** Nó tránh được giá khớp quá tệ nhưng đổi lại có thể không khớp, đúng lúc cần thoát nhất (Nguồn [2]).
- **"Giá giao dịch gần nhất là giá mình sẽ được khớp."** Với lệnh thị trường, điều đó không chắc (Nguồn [1]).
- **"Buy Limit và Buy Stop chỉ khác tên."** Buy Limit đặt dưới giá hiện tại, chờ giá xuống mới mua; Buy Stop đặt trên giá hiện tại, chờ giá vượt lên mới mua (Nguồn [5]).

## Ý chính cần nhớ

- Theo SEC, mỗi loại lệnh đổi một thứ lấy một thứ: lệnh thị trường chắc được khớp nhưng không chắc giá; lệnh giới hạn chắc giá nhưng chỉ khớp khi giá chạm mức đặt.
- Giá dừng chỉ là điểm kích hoạt. Lệnh dừng thành lệnh thị trường nên giá khớp có thể lệch xa giá dừng; lệnh dừng giới hạn tránh được giá quá tệ nhưng có thể không khớp, đúng lúc cần thoát nhất.
- Lệnh dừng mua đặt trên giá hiện tại, lệnh dừng bán đặt dưới. Brooks khuyên người mới vào lệnh bằng lệnh dừng, để lệnh chỉ khớp khi giá đã đi theo hướng mình dự định.
- Trên MetaTrader 5, lệnh "Limit" chờ giá quay lại (mua dưới, bán trên giá hiện tại), lệnh "Stop" chờ giá đi tiếp (mua trên, bán dưới). Sàn hợp đồng crypto của Binance có Stop Market, Stop Limit và Trailing Stop.

## Bài tập

Tự làm trước, rồi mới mở đáp án. Mọi con số giá là **giả định** để luyện tập.

### Câu 1: Chọn loại lệnh

Chọn loại lệnh cho từng việc: (a) muốn mua ngay, chấp nhận giá thị trường; (b) chỉ muốn mua nếu giá từ 3.900 USD trở xuống; (c) đang giữ vàng mua ở 4.000, muốn tự động bán nếu giá xuống 3.950.

**Đáp án:** (a) **Lệnh thị trường**: chắc được khớp, không chắc giá. (b) **Lệnh giới hạn mua ở 3.900** (Buy Limit trên MetaTrader 5): chỉ khớp ở 3.900 hoặc thấp hơn, và có thể không khớp. (c) **Lệnh dừng bán, giá dừng 3.950**, đặt dưới giá thị trường (Sell Stop, hoặc Stop Loss gắn vào vị thế đang mở).

### Câu 2: Giá rơi qua mức dừng

Bạn đặt lệnh dừng bán ở 3.950. Một tin bất ngờ khiến giá rơi thẳng từ 3.960 xuống 3.900. Lệnh của bạn khớp quanh giá nào? Nếu thay bằng lệnh dừng giới hạn với giá giới hạn 3.945 thì sao?

**Đáp án:** Với **lệnh dừng**, giá 3.950 chỉ là điểm kích hoạt. Lệnh thành lệnh thị trường và khớp ở giá đang có lúc đó, có thể thấp hơn 3.950 nhiều. Với **lệnh dừng giới hạn** 3.945, lệnh chỉ được khớp từ 3.945 trở lên. Nếu giá rơi qua 3.945 mà không ai mua ở mức đó, lệnh **không khớp**, và bạn vẫn giữ vị thế khi giá tiếp tục giảm.

### Câu 3: Vào lệnh theo kiểu Brooks

Trên biểu đồ Bitcoin, thanh tín hiệu tăng có đỉnh 95.300 USD. Bạn muốn chỉ mua khi giá vượt đỉnh thanh này. Nên đặt loại lệnh gì, ở đâu? Vì sao Brooks thích cách này?

**Đáp án:** Đặt **lệnh dừng mua** trên đỉnh thanh tín hiệu một bước giá (Stop Market hoặc Stop Limit trên sàn crypto; Buy Stop trên MetaTrader 5), đối xứng với ví dụ bán một bước giá dưới đáy thanh của Brooks. Lệnh chỉ khớp khi giá đã đi theo hướng bạn dự định, nên Brooks khuyên người mới vào lệnh theo cách này.

## Câu hỏi còn mở

- Mỗi nền tảng xét lệnh dừng đã được kích hoạt theo giá nào (giá khớp gần nhất, giá chào mua, chào bán hay giá đánh dấu): kho chưa đối chiếu từng nơi.
- Trang lệnh của sàn giao ngay Binance (có lệnh OCO) kho chưa đọc.

## Câu hỏi thường gặp

### Lệnh thị trường và lệnh giới hạn khác nhau thế nào?

Lệnh thị trường chắc chắn được khớp ngay nhưng không chắc giá. Lệnh giới hạn chắc giá khớp không tệ hơn giá đặt nhưng chỉ khớp nếu giá chạm mức đó (Nguồn [1]).

### Lệnh dừng (stop-loss) là gì?

Lệnh dừng là lệnh chờ giá chạm một mức định trước (giá dừng) rồi mới thành lệnh thị trường. Người đang giữ vị thế mua dùng lệnh dừng bán đặt dưới giá hiện tại để giới hạn thua lỗ. Giá khớp có thể lệch xa giá dừng (Nguồn [1][2]).

### Buy Stop và Buy Limit khác nhau thế nào?

Buy Limit đặt dưới giá hiện tại, mua khi giá xuống tới mức đặt; Buy Stop đặt trên giá hiện tại, mua khi giá vượt lên mức đặt (Nguồn [5]). Bảng đủ sáu lệnh ở mục "Tên lệnh trên MetaTrader 5 và sàn crypto".

## Liên quan

- [[price-action]] — chủ đề trụ cột
- [[quy-trinh-giao-dich-price-action]]
- [[quan-ly-rui-ro-giao-dich]]
- [[price-action-thi-truong-vang]]
- [[price-action-thi-truong-crypto]]
