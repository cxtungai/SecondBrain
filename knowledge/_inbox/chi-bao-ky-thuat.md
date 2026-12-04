---
title: Chỉ báo kỹ thuật
type: concept
summary: Chỉ báo kỹ thuật là phép tính từ giá và khối lượng (đường trung bình, MACD, RSI, dải Bollinger) giúp đọc xu hướng, đà và độ quá đà, nhưng đi sau giá.
tags: [trading, phan-tich-ky-thuat]
status: draft
aliases: [Technical indicator, Chỉ báo dao động, Oscillator, Đường trung bình động, Moving average, RSI, MACD, Dải Bollinger, Bollinger Bands, Phân kỳ]
sources:
  - title: "Japanese Candlestick Charting Techniques — bản lược dịch tiếng Việt \"Biểu đồ kỹ thuật hình nến Nhật Bản\", phần 2"
    author: Steve Nison (phần 2 do Lê Thu lược dịch)
    publisher: New York Institute of Finance (bản gốc tiếng Anh); bản lược dịch không ghi nhà xuất bản
    date: 1991
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc của người đưa nến Nhật sang phương Tây, qua bản lược dịch tiếng Việt; đọc chương 13 (nến và đường trung bình) và 14 (nến và các chỉ số). Dẫn theo chương vì số trang khác bản gốc. Không phải tài liệu gốc của từng chỉ báo.
    note: "Dùng cho: định nghĩa chỉ báo, đường trung bình, RSI, quá mua quá bán, phân kỳ, dùng chỉ báo theo xu hướng chính"
    accessed: 2026-12-04
  - title: "Bollinger Band Rules"
    url: https://www.bollingerbands.com/bollinger-band-rules
    author: John Bollinger
    publisher: Bollinger Bands (trang của tác giả)
    kind: official
    credibility: 3
    primary: true
    credibility_note: Quy tắc dùng dải Bollinger do chính người tạo ra nó viết, rút từ hơn 30 năm dùng; trang của tác giả, có bán sản phẩm. Đọc toàn văn 22 quy tắc ngày 2026-12-04.
    note: "Dùng cho: dải Bollinger, chạm dải không phải tín hiệu, không ghép hai chỉ báo cùng loại"
    accessed: 2026-12-04
  - title: "The Handbook of Technical Analysis: The Practitioner's Comprehensive Guide to Technical Analysis"
    author: Mark Andrew Lim
    publisher: Wiley
    date: 2015
    kind: book
    credibility: 4
    credibility_note: Sách giáo khoa luyện thi các chứng chỉ phân tích kỹ thuật (CFTe, CMT), có biên tập; tổng hợp lại, không phải tài liệu gốc của từng chỉ báo. Đọc chương 8 (tr. 235–262). Tài liệu gốc của RSI (Wilder 1978) và MACD (Appel) chưa đọc.
    note: "Dùng cho: hai nhóm chỉ báo, cách tính MACD, RSI, stochastic, quá mua quá bán, độ trễ, tín hiệu và điểm kích hoạt"
    accessed: 2026-12-04
  - title: "Hai con đường riêng: Giao dịch phân kỳ (Two Roads Diverged: Trading Divergences), bản dịch tiếng Việt"
    author: Alexander Elder
    publisher: elder.com
    date: 2012
    kind: book
    credibility: 3
    credibility_note: Sách điện tử của tác giả sách giao dịch có tiếng, người bán khoá học và phần mềm; định nghĩa phân kỳ chặt theo MACD-Histogram của riêng ông. Đọc qua bản dịch tiếng Việt, tr. 3–14.
    note: "Dùng cho: định nghĩa phân kỳ, điều kiện của một phân kỳ thật, đường trung bình là đồng thuận trung bình"
    accessed: 2026-12-04
  - title: "Moving Averages Simplified"
    author: Clif Droke
    publisher: Marketplace Books
    date: 2001
    kind: book
    credibility: 3
    credibility_note: Sách nhập môn về đường trung bình của người viết bản tin phân tích kỹ thuật; đọc phần giới thiệu và chương 1 (tr. 7–11).
    accessed: 2026-12-04
  - title: "What is price action? 6 aspects"
    url: https://www.brookstradingcourse.com/price-action/what-is-price-action-6-aspects/
    author: Al Brooks
    publisher: Brooks Trading Course
    date: 2020-08-30
    kind: blog
    credibility: 2
    primary: true
    credibility_note: Bài của chính tác giả price action nhưng trên trang bán khoá học; chỉ dùng để nêu quan điểm của Brooks về chỉ báo.
    accessed: 2026-11-25
created: 2026-12-04
updated: 2026-12-04
research:
  keyword: Chỉ báo kỹ thuật
  date: 2026-12-04
  agent: claude
---

## Định nghĩa

**Chỉ báo kỹ thuật** (technical indicator) là phép tính toán học trên dữ liệu giao dịch, giá và có khi cả khối lượng, vẽ thành đường hay cột trên biểu đồ để đọc xu hướng, đà của giá, hay mức giá đã đi quá đà. Việc nhận ra mô hình giá, kể cả mô hình nến, mang tính chủ quan; chỉ báo dựa trên công thức nên cho một cách phân tích khách quan hơn (Nguồn [1], chương 14). Các chỉ báo hay gặp là đường trung bình động, MACD, RSI, stochastic và dải Bollinger (Nguồn [3], tr. 235–262).

Vì tính từ giá, chỉ báo thường đi sau giá (Nguồn [3], tr. 253). Đó là lý do nhiều người theo price action bỏ hẳn chỉ báo ([[price-action#Vì sao bỏ chỉ báo]]), trong khi Nison ghép nến với chúng (Nguồn [1], chương 13–14).

## Mục tiêu bài học

Sau bài này bạn sẽ:

- phân biệt được chỉ báo vẽ đè lên giá và chỉ báo dao động vẽ ở khung riêng;
- giải thích được đường trung bình, MACD, RSI và dải Bollinger được tính ra sao và đọc thế nào;
- giải thích được vì sao "quá mua" không phải tín hiệu bán, và thế nào mới là một phân kỳ;
- dùng được chỉ báo như một tín hiệu phụ, để giá quyết định điểm vào lệnh, và tránh ghép hai chỉ báo cùng nói một điều.

## Giải thích

### Hai nhóm chỉ báo

- **Chỉ báo vẽ đè lên giá** (overlay): đường trung bình, dải Bollinger, đường xu hướng, hỗ trợ và kháng cự. Chúng nằm trên cùng biểu đồ giá và đóng vai rào chắn: giá có thể dừng lại hay bật ra ở đó (Nguồn [3], tr. 235–236).
- **Chỉ báo dao động vẽ ở khung riêng** (window oscillator), dưới biểu đồ giá. Loại **có biên** chạy trong khoảng 0–100, như RSI và stochastic; loại **không biên** không có trần, sàn cố định, như MACD hay OBV (Nguồn [3], tr. 236–237). Chỉ báo đo đà (momentum) theo dõi giá đang tăng tốc hay chậm lại; đà thường yếu đi hoặc mạnh lên trước khi giá đổi hướng (Nguồn [3], tr. 255).

### Đường trung bình động

- **Là gì.** Đường trung bình động là giá trung bình của một khoảng thời gian gần nhất, mỗi phiên mới vào thì phiên cũ nhất bị bỏ ra, nên đường luôn "động" (Nguồn [5], tr. 11) (Nguồn [1], chương 13). Nó làm trơn các dao động để thấy xu hướng bằng mắt dễ hơn (Nguồn [5], tr. 7).
- **Trung bình cộng và trung bình mũ.** Trung bình cộng (SMA) 5 phiên cho mỗi phiên trọng số 1/5. Trung bình mũ (EMA) cho phiên gần đây trọng số lớn hơn phiên cũ. Đường càng ngắn thì càng sát giá và càng nhạy (Nguồn [1], chương 13).
- **Cách dùng.** Dùng làm hỗ trợ, kháng cự; giá đóng cửa trên đường trung bình là tín hiệu tăng, dưới là tín hiệu giảm; xem độ dốc của đường; dùng hai đường cùng lúc (Nguồn [1], chương 13).
- **Giới hạn.** Đây là công cụ đi theo xu hướng, chạy tốt nhất khi thị trường có xu hướng rõ, và vì có độ trễ nên nó chỉ phản ánh xu hướng khi xu hướng đã diễn ra (Nguồn [1], chương 13).
- **Tâm lý.** Mỗi mức giá là một bức ảnh chụp sự đồng thuận lúc đó; đường trung bình là ảnh ghép, cho thấy đồng thuận trung bình về giá trị trong khoảng thời gian của nó. Đường trung bình đi lên cho thấy đám đông lạc quan, đi xuống cho thấy đám đông bi quan (Nguồn [4], tr. 7).

### MACD

MACD (moving average convergence divergence) do Gerald Appel tạo ra: lấy EMA 12 phiên trừ EMA 26 phiên. Đường tín hiệu là EMA 9 phiên của MACD, và cột MACD (MACD-Histogram) là MACD trừ đường tín hiệu (Nguồn [3], tr. 257–258) (Nguồn [1], chương 13). Hai đường trung bình cắt nhau thì MACD về 0; tách xa nhau thì MACD đi xa khỏi 0. Cột MACD phản ứng nhanh hơn MACD và thường đổi hướng trước (Nguồn [3], tr. 257–258). Bộ số 12–26–9 không có gì thần kỳ; Elder dùng nó nhưng khuyên tự thử số lớn hơn hay nhỏ hơn một chút (Nguồn [4], tr. 7).

### RSI và stochastic

- **RSI** (relative strength index) do Welles Wilder tạo ra: so trung bình mức tăng với trung bình mức giảm của n phiên gần nhất (thường 14), quy về thang 0–100 (Nguồn [3], tr. 262). Nison dùng RSI 9 hoặc 14 ngày (Nguồn [1], chương 14).
- **Stochastic** do George Lane tạo ra: cho biết giá đóng cửa đang nằm ở đâu trong biên độ cao – thấp của n phiên gần nhất, cũng trên thang 0–100 (Nguồn [3], tr. 259–261).
- **Mức quá mua, quá bán mặc định:** RSI 70 và 30, stochastic 80 và 20 (Nguồn [3], tr. 241, 262); Nison nêu RSI 70 hoặc 80 là quá mua, 30 hoặc 20 là quá bán (Nguồn [1], chương 14).

### Dải Bollinger

Dải Bollinger gồm đường trung bình ở giữa và hai dải trên, dưới cách nó một số lần độ lệch chuẩn; mặc định là 20 phiên và 2 độ lệch chuẩn, nhưng đó "chỉ là mặc định" (Nguồn [2], quy tắc 9). Dải cho một định nghĩa tương đối: giá chạm dải trên là "cao", chạm dải dưới là "thấp" (Nguồn [2], quy tắc 1). Với mặc định, khoảng 90% chứ không phải 95% dữ liệu nằm trong dải, vì giá không phân bố chuẩn (Nguồn [2], quy tắc 14).

### Quá mua, quá bán không phải tín hiệu đảo chiều

- **Quá mua trước hết là dấu hiệu xu hướng tăng mạnh.** Nó cho biết khả năng đảo chiều cao hơn, nhưng vẫn cần giá xác nhận (Nguồn [3], tr. 241). Trong xu hướng mạnh và kéo dài, chỉ báo dao động có biên có thể nằm ở vùng quá mua hay quá bán rất lâu, và lúc đó nó gần như chỉ cho biết là xu hướng đang mạnh (Nguồn [3], tr. 237, 255).
- **Chỉ báo dao động hợp với thị trường đi ngang.** Dùng mức quá mua, quá bán khi một xu hướng chính vừa bắt đầu dễ dẫn tới sai lầm: giá vừa phá lên khỏi vùng đi ngang thì chỉ báo đã ở vùng quá mua, trong khi giá còn lên tiếp (Nguồn [1], chương 14).
- **Chạm dải Bollinger cũng chỉ là chạm.** Giá chạm dải trên không tự nó là tín hiệu bán, chạm dải dưới không tự nó là tín hiệu mua. Trong xu hướng, giá có thể "đi dọc" theo dải trên hay dải dưới, và giá đóng cửa ra ngoài dải thường là tín hiệu chạy tiếp chứ chưa phải đảo chiều (Nguồn [2], quy tắc 6–8).

Tâm lý ở đây là quán tính của đám đông: khi số đông đang hăng hái mua, giá có thể "quá mua" rất lâu trước khi người mua cạn ([[xu-huong-gia#Giao dịch thuận xu hướng|xu hướng có quán tính]]) (tổng hợp của kho).

### Phân kỳ

- **Là gì.** Phân kỳ là chỗ hình dạng của chỉ báo và của giá không đồng ý với nhau. Phân kỳ tăng xuất hiện gần đáy, phân kỳ giảm gần đỉnh (Nguồn [4], tr. 5). Phân kỳ giảm (Nison gọi là phân kỳ âm) là khi giá lên đỉnh cao hơn mà chỉ báo không lên theo: thị trường đang yếu đi bên trong. Phân kỳ tăng (phân kỳ dương) là khi giá xuống đáy thấp hơn mà chỉ báo lại cao hơn: áp lực bán đang yếu dần. Phân kỳ của RSI có ý nghĩa hơn khi RSI đang ở vùng quá mua, quá bán (Nguồn [1], chương 14).
- **Phân kỳ là một trong ít cách đọc chỉ báo đi trước giá** (Nguồn [3], tr. 253).
- **Thế nào mới là phân kỳ thật.** Elder đặt điều kiện chặt cho phân kỳ tăng trên cột MACD: phải có hai đáy giá rõ, cách nhau bởi một nhịp hồi, đáy sau thấp hơn; hai đáy của cột MACD, đáy sau nông hơn; và giữa hai đáy đó cột MACD phải vượt lên trên 0, mà ông gọi là "bẻ gãy lưng con gấu". Thiếu một điều kiện là không có phân kỳ; giá chỉ trượt dần mà chỉ báo nông dần thì mới là xu hướng giảm yếu đi. Tín hiệu mua xuất hiện khi cột MACD nhích lên từ đáy thứ hai, dừng lỗ đặt gần đáy giá mới nhất (Nguồn [4], tr. 9–12). Phân kỳ giảm thì đối xứng (Nguồn [4], tr. 13–14). Ngay cả tín hiệu tốt nhất đôi khi cũng hỏng (Nguồn [4], tr. 11).

### Dùng chỉ báo cùng price action

- **Chỉ báo cho tín hiệu, giá cho điểm kích hoạt.** Một tín hiệu của chỉ báo chỉ báo trước khả năng tăng hay giảm; điểm vào và thoát lệnh phải dựa trên hành động của giá, ví dụ giá vượt một hỗ trợ, kháng cự, đường xu hướng hay đường trung bình (Nguồn [3], tr. 241, 256).
- **Theo xu hướng lớn hơn.** Nên dùng chỉ báo để vào lệnh theo hướng của xu hướng lớn: trong xu hướng tăng, tìm tín hiệu mua của chỉ báo, như chỉ báo trở lên từ vùng quá bán (Nguồn [3], tr. 255). Tín hiệu giảm của chỉ báo trong một xu hướng tăng chỉ nên dùng để chốt lời (Nguồn [1], chương 14); cùng quy tắc với tín hiệu nến ([[mau-hinh-nen#Dùng tín hiệu theo xu hướng chính]]).
- **Đừng ghép hai chỉ báo cùng loại.** Hai chỉ báo đo đà không tốt hơn một; nếu dùng nhiều chỉ báo thì chọn những chỉ báo không liên quan trực tiếp với nhau, ví dụ một chỉ báo đo đà với một chỉ báo khối lượng (Nguồn [2], quy tắc 3–4) ([[doc-khoi-luong]]).
- **Hai quan điểm về chỉ báo.** Brooks cho rằng phủ chỉ báo lên biểu đồ làm người giao dịch khó thấy giá hơn (Nguồn [6]); Nison thì ghép nến với đường trung bình, chỉ báo dao động và các công cụ phương Tây khác (Nguồn [1], chương 13–14). Cách ghép một chỉ báo dao động vào price action ở [[ket-hop-price-action-voi-phuong-phap-khac#Chỉ báo dao động: biết đâu là đỉnh, đáy]].

### Giới hạn

- **Đi sau giá.** Chỉ báo tính từ giá nên thường đi sau giá; đường trung bình chỉ phản ánh xu hướng khi nó đã diễn ra (Nguồn [3], tr. 253) (Nguồn [1], chương 13).
- **Không có bộ số thần kỳ.** Mặc định 14, 12–26–9, 20 và 2 chỉ là điểm bắt đầu (Nguồn [2], quy tắc 9) (Nguồn [4], tr. 7). Chọn tham số "đẹp nhất" trên dữ liệu cũ dễ thành khớp quá mức với quá khứ ([[kiem-chung-phuong-phap-giao-dich]]).
- **Chỉ báo không phải lời khuyên liên tục.** Nó chỉ giúp nhận ra những lúc xác suất có thể nghiêng về phía mình (Nguồn [2], quy tắc 22). Bằng chứng nghiên cứu về hiệu quả của phân tích kỹ thuật còn trái chiều ([[nghien-cuu-hieu-qua-phan-tich-ky-thuat]]).

## Ví dụ

Ví dụ giả định với giá vàng (USD/ounce), RSI 9 phiên:

1. **Quá mua mà chưa phải đỉnh.** Giá phá lên khỏi vùng đi ngang 3.600–3.700 và tăng một mạch tới 4.000; RSI vượt 70 từ khi giá mới ở 3.840 và nằm trên 70 suốt đoạn đó, lên tới khoảng 81. Ai bán chỉ vì "quá mua" ở 3.840 đã bán quá sớm.
2. **Phân kỳ giảm.** Giá điều chỉnh về 3.925, rồi lên đỉnh mới 4.020, cao hơn đỉnh 4.000, nhưng RSI ở đỉnh mới chỉ khoảng 71, thấp hơn hẳn mức 81 ở đỉnh trước: đà mua đã yếu đi.
3. **Giá xác nhận.** Chỉ khi giá thủng đáy của nhịp điều chỉnh vừa rồi, quanh 3.920, thì người dùng chỉ báo theo cách trên mới coi là tín hiệu thoát lệnh mua hay chốt lời; trong xu hướng tăng, đó chưa phải tín hiệu bán khống (tổng hợp của kho, dựa trên Nguồn [1][3]).

## Hiểu sai thường gặp

- **"RSI trên 70 là phải bán."** Quá mua trước hết là dấu hiệu xu hướng tăng mạnh, và có thể kéo dài ([[#Quá mua, quá bán không phải tín hiệu đảo chiều]]).
- **"Giá chạm dải Bollinger trên là đỉnh."** Chạm dải chỉ là chạm; trong xu hướng giá đi dọc theo dải (Nguồn [2], quy tắc 6–7).
- **"Càng nhiều chỉ báo càng chắc."** Các chỉ báo cùng loại cùng tính từ một dữ liệu, nên chúng thường cùng nói một điều (Nguồn [2], quy tắc 4).
- **"Cứ chỉ báo đi ngược giá là phân kỳ."** Phân kỳ thật cần đủ điều kiện; giá trượt dần mà chỉ báo nông dần chưa phải phân kỳ (Nguồn [4], tr. 11–12).

## Ý chính cần nhớ

- Chỉ báo kỹ thuật là phép tính từ giá (có khi cả khối lượng); nó khách quan hơn việc nhận mô hình bằng mắt, nhưng thường đi sau giá.
- Có hai nhóm: chỉ báo vẽ đè lên giá (đường trung bình, dải Bollinger) và chỉ báo dao động ở khung riêng (RSI, stochastic, MACD).
- Quá mua, quá bán trước hết là dấu hiệu xu hướng mạnh; chỉ báo dao động hợp với thị trường đi ngang, và chạm dải Bollinger không tự nó là tín hiệu.
- Phân kỳ là chỗ chỉ báo không đi theo giá; theo Elder, phân kỳ thật cần đủ điều kiện, và kể cả khi đủ vẫn có lúc hỏng.
- Chỉ báo cho tín hiệu, giá cho điểm kích hoạt; dùng theo xu hướng lớn, và không ghép hai chỉ báo cùng loại.

## Bài tập

Tự làm trước, rồi mới mở đáp án. Mọi con số là **giả định** để luyện tập.

### Câu 1: RSI trên 70 trong xu hướng tăng

Bitcoin vừa phá lên khỏi vùng đi ngang 93.000–95.000 và tăng tiếp lên 101.500; RSI 14 đã ở khoảng 79. Bạn đang giữ lệnh mua từ 95.600. Có nên bán ngay vì RSI "quá mua" không?

**Đáp án:** Chưa. Quá mua trước hết cho thấy xu hướng tăng đang mạnh, và RSI có thể nằm trên 70 rất lâu; ngay sau khi giá phá lên khỏi vùng đi ngang, dùng mức quá mua càng dễ sai. Chỉ báo cho tín hiệu, giá mới cho điểm kích hoạt: chờ giá cho dấu hiệu, như thủng đáy của nhịp điều chỉnh gần nhất, rồi mới thoát hay chốt lời.

### Câu 2: Có phải phân kỳ không?

Giá vàng lần lượt tạo đáy 3.700, hồi lên 3.780, rồi xuống đáy 3.680. Cột MACD ở đáy thứ hai nông hơn đáy thứ nhất, nhưng giữa hai đáy, cột MACD chưa lần nào lên trên 0. Theo cách định nghĩa của Elder, đây có phải phân kỳ tăng không?

**Đáp án:** Không. Phân kỳ tăng thật cần cột MACD vượt lên trên 0 giữa hai đáy ("bẻ gãy lưng con gấu"). Đáy sau nông hơn mà không có lần vượt 0 chỉ cho thấy xu hướng giảm yếu đi, bên bán vẫn đang kiểm soát.

### Câu 3: Hai chỉ báo cùng báo quá mua

Trên biểu đồ của bạn có RSI, stochastic và một chỉ báo đo đà khác, cả ba cùng báo quá mua. Bạn có ba lần xác nhận không? Nên ghép chỉ báo thế nào?

**Đáp án:** Không hẳn. Ba chỉ báo đo đà cùng tính từ giá nên thường cùng nói một điều; hai chỉ báo đo đà không tốt hơn một. Nên ghép những thứ không liên quan trực tiếp, ví dụ một chỉ báo đo đà với khối lượng, và vẫn để giá quyết định điểm vào lệnh.

### Câu 4: Giá trên đường trung bình

Giá vàng đóng cửa trên đường trung bình 20 phiên, và đường đang dốc lên. Hai điều này cho biết gì về tâm lý đám đông? Đường trung bình có cho biết trước đỉnh không?

**Đáp án:** Giá đóng cửa trên đường trung bình là tín hiệu tăng, và đường dốc lên cho thấy đồng thuận trung bình về giá trị đang tăng: đám đông lạc quan. Nhưng đường trung bình là công cụ đi theo xu hướng và có độ trễ, nên nó chỉ phản ánh xu hướng khi đã diễn ra, không báo trước đỉnh.

## Câu hỏi thường gặp

### RSI bao nhiêu là quá mua, quá bán?

Mặc định là 70 và 30 (Nguồn [3], tr. 262); có người dùng 80 và 20 (Nguồn [1], chương 14). Quá mua không tự nó là tín hiệu bán, xem [[#Quá mua, quá bán không phải tín hiệu đảo chiều]].

### Phân kỳ là gì?

Phân kỳ là chỗ hình dạng của chỉ báo và của giá không đồng ý với nhau, ví dụ giá lên đỉnh cao hơn mà chỉ báo không lên theo (Nguồn [4], tr. 5). Xem [[#Phân kỳ]].

### Price action có dùng chỉ báo không?

Tuỳ người: Brooks cho rằng chỉ báo làm khó thấy giá hơn (Nguồn [6]), còn Nison ghép nến với chỉ báo (Nguồn [1], chương 14). Xem [[#Dùng chỉ báo cùng price action]].

## Câu hỏi còn mở

- Tài liệu gốc của từng chỉ báo chưa đọc: *New Concepts in Technical Trading Systems* (Wilder, 1978) cho RSI và ATR, sách của Gerald Appel cho MACD, của George Lane cho stochastic; cách tính và người tạo ra lấy qua sách của Lim.
- Chương 9 (phân kỳ, 90 trang) và chương 11 (đường trung bình) sách của Lim, phần còn lại sách của Droke chưa đọc kỹ.
- Chỉ báo dao động thường được ghép với price action ra sao đã có ở bài kết hợp; chưa có nghiên cứu kiểm chứng riêng cho từng chỉ báo trong kho.

## Liên quan

- [[price-action]]: chủ đề trụ cột; vì sao nhiều người theo price action bỏ chỉ báo.
- [[doc-khoi-luong]]: chỉ báo đo đà nên ghép với khối lượng hơn là với chỉ báo đo đà khác.
- [[mau-hinh-nen]], [[xu-huong-gia]], [[ho-tro-va-khang-cu]]
- [[ket-hop-price-action-voi-phuong-phap-khac]]: ghép một chỉ báo dao động vào price action.
- [[nghien-cuu-hieu-qua-phan-tich-ky-thuat]], [[kiem-chung-phuong-phap-giao-dich]]
