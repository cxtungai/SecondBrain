---
title: Mô hình giá cổ điển
type: framework
summary: Mô hình giá cổ điển là các hình lặp lại trên biểu đồ (vai đầu vai, hai đỉnh, tam giác, cờ) báo xu hướng sắp đảo chiều hay chạy tiếp.
tags: [trading, phan-tich-ky-thuat]
status: draft
aliases: [Mẫu hình giá cổ điển, Mô hình giá, Chart patterns, Mô hình vai đầu vai, Mô hình hai đỉnh, Mô hình tam giác, Mô hình cờ]
sources:
  - title: "Technical Analysis and Stock Market Profits: A Course in Forecasting"
    author: Richard W. Schabacker (bản tái bản do Donald Mack biên tập)
    publisher: Harriman House (bản Harriman House Classics 2005; in lần đầu ở Mỹ năm 1932, tái bản 1937)
    date: 1932
    kind: book
    credibility: 4
    primary: true
    note: "Dùng cho: định nghĩa, tâm lý, từng mô hình, quy tắc đo, phá vỡ giả"
    credibility_note: Sách gốc của phân tích mô hình giá trên biểu đồ; đọc nguyên văn Study II–IV, VI, X và các đoạn liên quan của Study III, V. Số trang là trang in của bản Harriman House. Ví dụ là cổ phiếu Mỹ 1924–1937; các đánh giá độ tin cậy là kinh nghiệm của tác giả trên các biểu đồ ông chọn, không phải thống kê.
    accessed: 2026-12-01
  - title: "Japanese Candlestick Charting Techniques — bản lược dịch tiếng Việt \"Biểu đồ kỹ thuật hình nến Nhật Bản\", phần 2"
    author: Steve Nison (phần 2 do Lê Thu lược dịch)
    publisher: New York Institute of Finance (bản gốc tiếng Anh); bản lược dịch không ghi nhà xuất bản
    date: 1991
    kind: book
    credibility: 3
    primary: true
    note: "Dùng cho: ví dụ ghép nến với mô hình vai đầu vai"
    credibility_note: Tài liệu gốc về nến Nhật ở phương Tây, qua bản lược dịch; dùng chương 20. Bản lược dịch ghi nhầm "mua" ở chỗ mạch ví dụ là lệnh bán (dừng lỗ trên đường cổ, mục tiêu thấp hơn), kho đọc theo mạch ví dụ.
    accessed: 2026-12-01
  - title: "Foundations of Technical Analysis: Computational Algorithms, Statistical Inference, and Empirical Implementation"
    url: https://www.nber.org/papers/w7613
    author: Andrew W. Lo, Harry Mamaysky, Jiang Wang
    publisher: National Bureau of Economic Research — Working Paper 7613
    date: 2000-03
    kind: paper
    credibility: 5
    credibility_note: Nghiên cứu định lượng của các nhà kinh tế MIT trên cổ phiếu Mỹ 1962–1996, phương pháp công khai; đọc toàn văn bản NBER.
    accessed: 2026-11-25
created: 2026-12-01
updated: 2026-12-01
research:
  keyword: Mô hình giá cổ điển
  date: 2026-12-01
  agent: claude
---

## Mục đích

**Mô hình giá cổ điển** (chart patterns) là những hình dạng mà giá vẽ ra trên biểu đồ, lặp lại đủ thường để được đặt tên, và giúp dự báo chuyển động kế tiếp. Có hai nhóm: **mô hình đảo chiều** báo xu hướng trước đó sắp đổi chiều, và **mô hình tiếp diễn** chỉ tạm ngắt xu hướng rồi báo nó sẽ chạy tiếp khi mô hình hoàn tất (Nguồn [1], tr. 35, 179). Những hình có ý nghĩa dự báo không xuất hiện thường xuyên, nhưng khi có thì rất quan trọng (Nguồn [1], tr. 34–35). Khác với [[mau-hinh-nen|mô hình nến]] chỉ gồm 1–3 cây nến, một mô hình giá thường kéo dài từ vài tuần tới nhiều tháng (tổng hợp của kho).

Schabacker trình bày có hệ thống các mô hình này trong sách năm 1932; Edwards và Magee ghi rằng phần một cuốn sách năm 1948 của họ dựa phần lớn vào sách đó (Nguồn [1], lời giới thiệu ở bìa sách). Đây là một nhánh của [[phan-tich-ky-thuat|phân tích kỹ thuật]], và là một phần của những gì người giao dịch [[price-action]] đọc trên biểu đồ.

Ba nguyên tắc chung cho mọi mô hình:

1. **Phải có xu hướng trước đó.** Mô hình đỉnh chỉ có thể xuất hiện sau một đợt tăng, mô hình đáy chỉ sau một đợt giảm đáng kể. Một hình vai đầu vai giữa lúc giá đi ngang không có ý nghĩa kỹ thuật; còn hình vai đầu vai xuất hiện thuận chiều trong một đà giảm thường lại thành mô hình tiếp diễn (Nguồn [1], tr. 58).
2. **Mô hình chưa hoàn tất thì chưa có tín hiệu.** Dự báo chỉ được coi là xác lập khi giá phá rõ đường ranh giới của mô hình, thường kèm khối lượng tăng. Chờ như vậy có thể mất một ít lời, nhưng tránh được nhiều cú phá giả (Nguồn [1], tr. 60).
3. **Mô hình càng lớn, càng rõ thì chuyển động sau đó càng đáng kể**, và giá đi theo chiều xu hướng lớn của cả thị trường dễ hơn đi ngược nó (Nguồn [1], tr. 337).

## Mục tiêu bài học

Sau bài này bạn sẽ:

- nhận ra được các mô hình đảo chiều chính (vai đầu vai, hai đỉnh, đỉnh tròn) và tiếp diễn (tam giác, cờ, cờ đuôi nheo);
- giải thích được vì sao mô hình hình thành, theo hành vi của đám đông và của nhóm giao dịch chuyên nghiệp;
- kiểm tra được ba điều trước khi tin một mô hình: có xu hướng trước đó, giá phá vỡ rõ, khối lượng xác nhận;
- tính được mục tiêu giá tối thiểu theo quy tắc đo, và biết giới hạn của nó.

## Các bước / thành phần

### Tâm lý đứng sau mô hình

- **Công chúng và người trong cuộc.** Hai nhóm ảnh hưởng nhiều nhất tới giá là công chúng, tức đông đảo người mua bán lẻ, và người trong cuộc, tức các nhóm giao dịch chuyên nghiệp. Người trong cuộc ít người hơn, vốn có lẽ nhỏ hơn, nhưng có tổ chức nên đồng vốn của họ hiệu quả hơn nhiều lần (Nguồn [1], tr. 31–32). Vì vậy công chúng thường thua; nhưng không tuyệt đối: người trong cuộc cũng sai, công chúng không phải lúc nào cũng thua, và nhiều khi cả hai cùng có lãi (Nguồn [1], tr. 32–33). Người biên tập bản tái bản ghi chú rằng kiểu thao túng mô tả trong sách đã khó hơn nhiều sau luật chứng khoán Mỹ năm 1934 (Nguồn [1], tr. 31).
- **Biểu đồ ghi lại dấu vết.** Theo vị trí so với đợt giá trước, có thể đọc một mô hình là gom hàng, xả hàng, đẩy giá hay đạp giá (Nguồn [1], tr. 35). Đây cũng là cách Wyckoff đọc biểu đồ: [[wyckoff-how-i-trade-and-invest]].
- **Đảo chiều thường đến từ từ.** Xu hướng lớn ít khi đảo đột ngột mà không báo trước; dấu hiệu quan trọng nhất là những nhịp đảo chiều nhỏ bắt đầu xuất hiện (Nguồn [1], tr. 35–36).
- **Khối lượng tăng ở điểm đảo chiều.** Xu hướng có quán tính, nên muốn bẻ ngược nó cần nhiều lệnh hơn bình thường; vì vậy khối lượng thường tăng ở những điểm đảo chiều lớn. Người bán ra lúc giá đã thấp thường chỉ nhận ra mình sai khi xu hướng đã đảo xong từ lâu (Nguồn [1], tr. 36–37).

### Vai đầu vai

- **Hình dạng.** Ba đỉnh liền nhau theo chiều xu hướng cũ; đỉnh giữa (đầu) vượt quá đỉnh thứ nhất (vai trái), đỉnh thứ ba (vai phải) không tới được mức của đầu. Vai phải là nỗ lực cuối cùng của xu hướng cũ (Nguồn [1], tr. 42). Đường nối các đáy giữa ba đỉnh là **đường cổ** (neck line) (Nguồn [1], tr. 45). Vai đầu vai đáy là hình lật ngược, sau một đợt giảm (Nguồn [1], tr. 42).
- **Khối lượng.** Thường cao hơn ở đầu và chỉ tăng nhẹ ở vai phải, nhưng thứ tự này không cố định: đôi khi vai phải có khối lượng lớn hơn vai trái, hiếm khi lớn hơn cả đầu (Nguồn [1], tr. 43–44).
- **Tín hiệu.** Mô hình chỉ hoàn tất khi giá **phá đường cổ**, thường kèm khối lượng tăng; lúc đặt lệnh bán là ngay khi đường cổ bị phá rõ. Trong phần lớn trường hợp, tín hiệu này đến trước khi đà giảm kịp tăng tốc. Bán sớm ở vai phải là chấp nhận rủi ro mô hình không thành (Nguồn [1], tr. 45, 50). Đường cổ chúc xuống ở mô hình đỉnh thường báo thế yếu đang tới rất nhanh (Nguồn [1], tr. 50).
- **"Phá rõ" là bao nhiêu.** Giá nên đóng cửa vượt đường ranh giới một khoảng an toàn: khoảng 1 điểm với cổ phiếu giá 50–100 USD (tức 1–2% giá), gấp đôi với cổ phiếu dao động mạnh, nửa điểm với cổ phiếu giá thấp và ổn định (Nguồn [1], tr. 60).
- **Độ tin cậy.** Trong các mô hình đảo chiều, vai đầu vai là mô hình thường gặp và quen thuộc nhất, và theo tác giả cũng quan trọng, đáng tin nhất trong thực hành, dù không phải không bao giờ sai (Nguồn [1], tr. 61).

### Hai đỉnh, hai đáy

- **Kém tin cậy hơn nhiều người nghĩ.** Hai đỉnh, hai đáy không báo đảo chiều lớn đáng tin như người ta thường nói; theo ước tính của tác giả, có lẽ không quá một phần ba số hình như vậy thật sự báo đảo chiều (Nguồn [1], tr. 107).
- **Khi nào dễ thành đảo chiều.** Đợt tăng trước đó càng dài thì hai đỉnh càng dễ là đảo chiều; đợt tăng ngắn thì "hai đỉnh" thường bị vượt và xu hướng chạy tiếp (Nguồn [1], tr. 107–108). Khoảng cách thời gian giữa hai đỉnh càng dài, nhịp giảm giữa hai đỉnh càng sâu thì mô hình càng có ý nghĩa (Nguồn [1], tr. 109).
- **Cách hình thành điển hình.** Giá lên đỉnh thứ nhất với khối lượng lớn, lùi vài điểm rồi nằm im vài tuần. Lần tăng thứ hai lên gần cùng mức, gặp khối lượng bán lớn, rồi lại bị đẩy lùi. Giá giảm về mức đáy giữa hai đỉnh, thường ngập ngừng ở đó một thời gian, rồi rơi vào xu hướng giảm mới với khối lượng tăng dần (Nguồn [1], tr. 108).
- **Hai đỉnh giả.** Hai đỉnh sát nhau, nhịp lùi giữa chúng nông, thì không phải hai đỉnh; nhiều khi đó lại là cạnh trên nằm ngang của một tam giác tăng, báo giá còn lên (Nguồn [1], tr. 117–118).

### Đỉnh tròn, đáy tròn

Đỉnh tròn, đáy tròn là kiểu đảo chiều từ từ và gần đối xứng. Nó phản ánh cán cân mua bán dịch chuyển dần: bên bán mạnh lên chút một trong khi bên mua yếu đi hoặc đứng yên, tới lúc hai bên cân bằng và giá đứng yên, rồi bên bán lấn hẳn (Nguồn [1], tr. 66–67). Kiểu đảo chiều này gặp ở đáy nhiều hơn ở đỉnh (Nguồn [1], tr. 74).

### Tam giác

- **Hình dạng.** Giá dao động với biên độ hẹp dần như một lò xo bị nén. Tới gần đỉnh tam giác, biên độ mỗi phiên rất nhỏ và khối lượng cũng xuống thấp, vì người mua bán mất dần hứng thú (Nguồn [1], tr. 74–75).
- **Tam giác cân là mô hình hai mặt.** Nó có thể là đảo chiều hay tiếp diễn, và lúc đang hình thành thì không biết chắc. Vì tam giác là mô hình tiếp diễn thường hơn, nên cứ coi nó là tiếp diễn cho tới khi giá chứng minh ngược lại; hướng phá vỡ cho biết hướng đi tiếp (Nguồn [1], tr. 75–76).
- **Phá vỡ.** Giá hiếm khi chạy hẳn tới đỉnh tam giác mới phá; với cổ phiếu sôi động, phá vỡ thường đến sớm. Phá vỡ sớm, khi giá chưa đi được nửa đường tới đỉnh, gần như luôn là thật. Sau phá vỡ, giá hay quay về kiểm tra mức phá vỡ (Nguồn [1], tr. 79, 82).
- **Tam giác vuông** (một cạnh nằm ngang) có giá trị dự báo hơn tam giác cân, vì cạnh xiên chỉ hướng: cạnh xiên chúc xuống báo giảm, hướng lên báo tăng (Nguồn [1], tr. 88–89).
- **Dễ bị phá giả nhất.** Vì tam giác có hai mặt, phải chờ phá vỡ mới biết hướng, nên đây là mô hình dễ bị cú phá giả đánh lừa nhất (Nguồn [1], tr. 352).

### Cờ và cờ đuôi nheo

- **Cờ** (flag): một đợt giá gần như thẳng đứng (cán cờ) dừng đột ngột, thường bằng một phiên giao dịch sôi động. Sau đó giá đi ngang vài ngày tới vài tuần giữa hai đường song song, thường nghiêng ngược chiều xu hướng, với khối lượng giảm rõ. Lá cờ kết thúc bằng một cú phá vỡ mạnh, khối lượng tăng, và giá chạy tiếp theo xu hướng cũ (Nguồn [1], tr. 205).
- **Cờ đuôi nheo** (pennant) là lá cờ có hai đường hội tụ thay vì song song, cách đọc như cờ (Nguồn [1], tr. 210).

### Hình chữ nhật và các mô hình khác

Giá đi ngang giữa hai đường nằm ngang là hình chữ nhật; nó có thể là đảo chiều hay tiếp diễn, và được đọc như tam giác. Sách còn mô tả nêm, mô hình mở rộng, kim cương, đảo chiều hòn đảo (Nguồn [1], tr. 65–176), và các loại [[khoang-trong-gia|khoảng trống giá]] (Nguồn [1], tr. 219–262).

### Đo mục tiêu giá

- **Vai đầu vai:** sau khi phá đường cổ, giá thường đi ít nhất bằng khoảng cách từ đỉnh đầu tới đường cổ. Tới đó giá có thể chỉ dừng chút rồi đi tiếp, có thể hồi về đường cổ, hoặc đảo chiều hẳn. Quy tắc này đúng khá nhiều nhưng có nhiều ngoại lệ, nên chỉ nên dùng như gợi ý chỗ chốt lời (Nguồn [1], tr. 338–339).
- **Cờ, cờ đuôi nheo:** trong phần lớn trường hợp, chiều dài cán cờ (từ vùng đi ngang trước đó tới chỗ cờ bắt đầu) cho biết quãng giá chạy tiếp, tính từ điểm đảo chiều cuối cùng của lá cờ. Chỉ đo chính cán cờ, không tính đợt giá trước đó. Quy tắc này chỉ cho mục tiêu gần, không báo đảo chiều: tới mục tiêu, giá có thể chỉ dừng rất ngắn rồi chạy tiếp (Nguồn [1], tr. 340–341).
- **Tam giác:** qua hàng trăm ví dụ, chưa có công thức đo nào cho tam giác đáng để dựa vào (Nguồn [1], tr. 339).
- **Thời gian:** tác giả đã thử hàng trăm cách dự báo thời điểm và chưa thấy cách nào đáng tin (Nguồn [1], tr. 61).

Mục tiêu giá còn có thể lấy từ vùng [[ho-tro-va-khang-cu|hỗ trợ, kháng cự]] cũ nằm trên đường đi của giá.

### Phá vỡ giả và cách tự vệ

- Phần lớn cú phá vỡ qua được các phép thử của một phá vỡ hợp lệ thì không đánh lừa người đọc biểu đồ; cú phá giả thật sự đưa ra dự báo sai thì hiếm hơn (Nguồn [1], tr. 351–352).
- **Phần lớn phá vỡ giả có khối lượng thấp:** giá đi sai hướng trong khi khối lượng vẫn thấp, rồi khối lượng tăng khi xu hướng thật bắt đầu (Nguồn [1], tr. 354).
- **Ngoại lệ là cú rũ bỏ** (shake-out): một phiên khối lượng lớn, giá chạy ra một phía rồi quay ngược ngay trong phiên. Chính sự đảo chiều trong phiên cho thấy cú chạy ban đầu là giả, và giá gần đây nhiều khả năng đi theo chiều ngược lại (Nguồn [1], tr. 359).
- **Cách tự vệ:** xét mọi phá vỡ thật chặt, đóng cửa ra ngoài mô hình một khoảng rõ, kèm khối lượng; có thêm một khoảng trống phá vỡ thì càng tin. Và luôn dùng lệnh dừng lỗ (Nguồn [1], tr. 359–360). Các loại phá vỡ giả trên vùng giá: [[ho-tro-va-khang-cu#Cách dùng trong giao dịch price action]].

### Ghép với tín hiệu nến

Mô hình giá cho bối cảnh và mục tiêu, nến cho điểm vào lệnh. Một ví dụ trong sách của Nison: sau khi đường cổ của một mô hình vai đầu vai bị phá, giá hồi lên gần đường cổ. Một nến tăng dài xuất hiện, rồi phiên sau là một nến giảm nhỏ cho thấy nhịp hồi đã hụt hơi; lệnh bán vào lúc đó, dừng lỗ đặt ngay trên đường cổ, mục tiêu là vùng hỗ trợ đầu năm (Nguồn [2], chương 20). Cách đọc từng mô hình nến: [[mau-hinh-nen]].

## Ví dụ áp dụng

Ví dụ giả định: giá vàng tăng từ 3.200 lên 4.000 USD/ounce trong bốn tháng. Giá lên đỉnh 3.850 (vai trái) rồi lùi về 3.700; lên đỉnh 4.000 (đầu) rồi lùi về 3.700; lên đỉnh 3.860 (vai phải) với khối lượng thấp hơn lúc tạo đầu, rồi giảm. Đường cổ nằm ngang ở 3.700.

1. **Có xu hướng trước đó:** đợt tăng 3.200 → 4.000 đủ để nói tới một mô hình đỉnh.
2. **Chờ phá vỡ rõ:** một phiên đóng cửa ở 3.660, dưới đường cổ khoảng 1%, khối lượng tăng. Mô hình hoàn tất.
3. **Đo mục tiêu:** từ đỉnh đầu tới đường cổ là 4.000 − 3.700 = 300 USD, nên mục tiêu tối thiểu là 3.700 − 300 = 3.400 USD. Đây chỉ là gợi ý chỗ chốt lời, không phải chắc chắn.
4. **Dừng lỗ:** trên đường cổ một khoảng an toàn, hoặc trên vai phải 3.860 nếu muốn chắc hơn.
5. **Nếu giá hồi về 3.700:** đường cổ giờ là kháng cự; một nến giảm ở đó là cơ hội bán thứ hai ([[ho-tro-va-khang-cu#Đổi vai khi bị phá]]).

## Lưu ý & giới hạn

- **Bằng chứng còn hạn chế.** Lo, Mamaysky và Wang (2000) dùng thuật toán tự nhận diện các mô hình như vai đầu vai, hai đáy trên cổ phiếu Mỹ 1962–1996: một số mô hình mang thêm thông tin, nhất là với cổ phiếu Nasdaq, nhưng các tác giả nói rõ điều này không có nghĩa là chúng tạo được lợi nhuận vượt trội (Nguồn [3]). Xem [[nghien-cuu-hieu-qua-phan-tich-ky-thuat]].
- **Nhận diện chủ quan.** Hình dạng trên biểu đồ thường "nằm trong mắt người xem", nên rất khó kiểm chứng bằng nghiên cứu (Nguồn [3]).
- **Bối cảnh của sách gốc.** Ví dụ trong sách là cổ phiếu Mỹ những năm 1920–1930, khi các nhóm thao túng còn hoạt động mạnh (Nguồn [1], tr. 31). Đánh giá độ tin cậy trong sách là kinh nghiệm của tác giả, không phải thống kê.
- **Ngưỡng tính bằng điểm.** Các khoảng an toàn tính bằng "điểm" trong sách gắn với giá cổ phiếu thời đó; áp vào vàng hay Bitcoin thì nên đổi ra phần trăm giá (tổng hợp của kho).

## Ý chính cần nhớ

- Mô hình giá cổ điển chia hai nhóm: đảo chiều (vai đầu vai, hai đỉnh, đỉnh tròn) và tiếp diễn (tam giác, cờ, cờ đuôi nheo, hình chữ nhật). Mô hình đỉnh chỉ có nghĩa sau một đợt tăng, mô hình đáy chỉ sau một đợt giảm.
- Mô hình chỉ hoàn tất khi giá phá rõ đường ranh giới, thường kèm khối lượng tăng. Phần lớn cú phá giả có khối lượng thấp; ngoại lệ là cú rũ bỏ quay đầu ngay trong phiên.
- Vai đầu vai được tác giả coi là mô hình đảo chiều đáng tin nhất; hai đỉnh thì kém tin cậy hơn nhiều người nghĩ. Tam giác cân là tiếp diễn thường hơn đảo chiều và dễ bị phá giả nhất.
- Quy tắc đo: vai đầu vai đi ít nhất bằng khoảng cách từ đầu tới đường cổ; cờ đi tiếp khoảng bằng chiều dài cán cờ. Cả hai chỉ là gợi ý chỗ chốt lời, có nhiều ngoại lệ.
- Mô hình hình thành vì hành vi mua bán của đám đông và các nhóm chuyên nghiệp. Bằng chứng nghiên cứu cho thấy một số mô hình mang thêm thông tin, nhưng chưa chứng minh được là có lãi.

## Bài tập

Tự làm trước, rồi mới mở đáp án. Mọi con số giá là **giả định** để luyện tập.

### Câu 1: Vai đầu vai giữa vùng đi ngang

Giá vàng đi ngang trong vùng 3.900–4.100 USD suốt bốn tháng. Trong vùng đó, bạn thấy ba đỉnh, đỉnh giữa cao nhất. Đây có phải tín hiệu đảo chiều giảm không?

**Đáp án:** **Không.** Mô hình đỉnh chỉ có ý nghĩa sau một đợt tăng; một hình vai đầu vai giữa lúc giá đi ngang không có ý nghĩa kỹ thuật đặc biệt. Ngoài ra, mô hình chỉ hoàn tất khi giá phá rõ đường cổ.

### Câu 2: Tính mục tiêu của vai đầu vai đáy

Bitcoin giảm dài rồi tạo vai đầu vai đáy: đáy của đầu ở 80.000 USD, đường cổ nằm ngang ở 92.000. Giá đóng cửa vượt lên 93.500 với khối lượng tăng. Mục tiêu tối thiểu theo quy tắc đo là bao nhiêu? Quy tắc này đáng tin tới đâu?

**Đáp án:** Khoảng cách từ đầu tới đường cổ là 92.000 − 80.000 = 12.000 USD, nên mục tiêu tối thiểu là 92.000 + 12.000 = **104.000 USD**. Quy tắc đúng khá nhiều nhưng có nhiều ngoại lệ: tới đó giá có thể đi tiếp, hồi về đường cổ, hoặc đảo chiều. Chỉ nên coi là gợi ý chỗ chốt lời.

### Câu 3: Tam giác đang hình thành

Sau một đợt tăng, giá vàng dao động với biên độ hẹp dần, khối lượng giảm. Hai đường biên hội tụ đều nhau (tam giác cân). Bạn nên đoán giá sẽ phá lên hay phá xuống?

**Đáp án:** Không đoán trước. Tam giác cân có thể là tiếp diễn hay đảo chiều, nhưng là tiếp diễn thường hơn, nên cứ coi là tiếp diễn (tăng tiếp) cho tới khi giá chứng minh ngược lại. Hướng phá vỡ rõ, kèm khối lượng, mới cho biết hướng đi tiếp. Tam giác cũng là mô hình dễ bị phá giả nhất, nên càng phải xét phá vỡ chặt.

### Câu 4: Đo mục tiêu của lá cờ

Giá vàng đi ngang quanh 3.500 USD, rồi tăng gần như thẳng đứng lên 3.800 trong năm phiên. Sau đó giá đi ngang hơi dốc xuống trong hai tuần, khối lượng giảm, đáy cuối của lá cờ là 3.720, rồi phá lên mạnh với khối lượng tăng. Mục tiêu theo quy tắc cờ là bao nhiêu?

**Đáp án:** Cán cờ dài 3.800 − 3.500 = 300 USD. Quãng chạy tiếp tính từ điểm đảo chiều cuối của lá cờ (3.720), nên mục tiêu khoảng 3.720 + 300 = **4.020 USD**. Quy tắc này không báo đảo chiều: tới đó giá có thể chỉ dừng ngắn rồi chạy tiếp.

### Câu 5: Phá vỡ thật hay giả?

Hai lần giá phá xuống khỏi một tam giác. Lần A: giá đóng cửa dưới cạnh dưới 2%, khối lượng gấp đôi trung bình. Lần B: giá trượt nhẹ dưới cạnh dưới, khối lượng thấp hơn trung bình. Lần nào đáng nghi là phá giả?

**Đáp án:** **Lần B.** Phần lớn phá vỡ giả có khối lượng thấp; phá vỡ thật thường đóng cửa ra ngoài mô hình một khoảng rõ, kèm khối lượng tăng. Lần A đạt cả hai điều kiện, dù vẫn cần dừng lỗ.

## Câu hỏi thường gặp

### Mô hình giá cổ điển còn hiệu quả không?

Chưa có bằng chứng chắc chắn: một nghiên cứu trên cổ phiếu Mỹ 1962–1996 thấy một số mô hình mang thêm thông tin, nhưng không chứng minh được là có lãi (Nguồn [3]). Xem [[#Lưu ý & giới hạn]].

### Mô hình hai đỉnh có đáng tin không?

Kém hơn nhiều người nghĩ: theo ước tính của Schabacker, có lẽ không quá một phần ba số hình hai đỉnh thật sự báo đảo chiều (Nguồn [1], tr. 107). Điều kiện để nó đáng tin hơn ở [[#Hai đỉnh, hai đáy]].

### Mô hình giá và mô hình nến khác nhau thế nào?

Mô hình nến gồm 1–3 cây nến, báo tâm lý vài phiên gần nhất; mô hình giá kéo dài nhiều tuần, nhiều tháng và có quy tắc đo mục tiêu. Hai loại thường được ghép với nhau ([[#Ghép với tín hiệu nến]]).

## Câu hỏi còn mở

- Đọc nguyên văn Study II–IV, VI, X của Schabacker; Study V (tam giác ngược, kim cương, hình chữ nhật, hòn đảo) và Study VII (khoảng trống giá) mới đọc mục lục. Chưa đọc Edwards & Magee (1948). Sách của Murphy mới có bản quét không có chữ, chưa đọc được.
- Nên viết riêng bài [[khoang-trong-gia]] (Study VII) và bài về phá vỡ giả.
- Ngưỡng "khoảng 1 điểm" ở trang 60 bị lỗi chữ trong bản điện tử; con số đọc theo câu kế tiếp (nửa điểm với cổ phiếu giá thấp), cần đối chiếu bản in.

## Liên quan

- [[price-action]] — chủ đề trụ cột
- [[phan-tich-ky-thuat]]
- [[mau-hinh-nen]]
- [[ho-tro-va-khang-cu]]
- [[xu-huong-gia]]
- [[wyckoff-how-i-trade-and-invest]]
- [[nghien-cuu-hieu-qua-phan-tich-ky-thuat]]
