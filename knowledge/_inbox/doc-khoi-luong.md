---
title: Đọc khối lượng giao dịch
type: concept
summary: Đọc khối lượng là đọc giá cùng số lượng được mua bán để biết lực cầu, lực cung mạnh hay yếu, và một chuyển động giá có được xác nhận hay không.
tags: [trading, phan-tich-ky-thuat, wyckoff]
status: draft
aliases: [Khối lượng giao dịch, Phân tích khối lượng, Volume, Volume analysis, VPA, Volume price analysis]
sources:
  - title: "Studies in Tape Reading"
    url: https://archive.org/details/studiesintapere00wyckgoog
    author: Richard D. Wyckoff (bút danh Rollo Tape)
    publisher: The Ticker Publishing Company (bản quét là bản tái bản của Traders Press)
    date: 1910
    kind: book
    credibility: 4
    primary: true
    credibility_note: Tài liệu gốc của Wyckoff về đọc giá cùng khối lượng trên băng giá; phạm vi công cộng, đã đọc nguyên văn cả 14 chương. Bản chữ nhận dạng từ bản quét có lỗi, nên dẫn theo chương.
    accessed: 2026-11-30
  - title: "Investing with Volume Analysis: Identify, Follow, and Profit from Trends"
    author: Buff Pelz Dormeier
    publisher: FT Press (Pearson)
    date: 2011
    kind: book
    credibility: 3
    credibility_note: Sách chuyên về phân tích khối lượng của nhà nghề có chứng chỉ phân tích kỹ thuật (CMT), có biên tập, dẫn nhiều nghiên cứu; tác giả đặt ra chỉ báo VPCI của riêng mình. Đọc chương 4–7 (tr. 32–91).
    note: "Dùng cho: khối lượng nói lên điều gì, đọc từng cây nến cùng khối lượng, bốn pha của xu hướng, nỗ lực và kết quả"
    accessed: 2026-12-04
  - title: "Forex Trading Using Volume Price Analysis: Over 100 worked examples from the forex market"
    author: Anna Coulling
    publisher: Tác giả tự xuất bản (annacoulling.com)
    date: 2017
    kind: book
    credibility: 2
    credibility_note: Sách tự xuất bản của người dạy và bán khoá học phân tích giá – khối lượng; có nhận định mạnh không kèm dẫn chứng (mọi thị trường đều bị thao túng; nhiều nghiên cứu xác nhận khối lượng tick). Đọc phần giới thiệu (tr. 3–16); chỉ dùng cho cách đọc khối lượng trên thị trường không có sàn tập trung, ghi rõ là ý của tác giả.
    accessed: 2026-12-04
  - title: "Japanese Candlestick Charting Techniques — bản lược dịch tiếng Việt \"Biểu đồ kỹ thuật hình nến Nhật Bản\", phần 2"
    author: Steve Nison (phần 2 do Lê Thu lược dịch)
    publisher: New York Institute of Finance (bản gốc tiếng Anh); bản lược dịch không ghi nhà xuất bản
    date: 1991
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc của người đưa nến Nhật sang phương Tây, qua bản lược dịch tiếng Việt; đọc chương 15 (nến và khối lượng). Dẫn theo chương vì số trang khác bản gốc.
    accessed: 2026-12-04
  - title: "The Stock Market Barometer: A Study of its Forecast Value Based on Charles H. Dow's Theory of the Price Movement"
    url: https://distantreader.org/stacks/trust/uc2/uc2_ark+=13960=t42r3r118.txt
    author: William Peter Hamilton (tổng biên tập The Wall Street Journal)
    publisher: Harper & Brothers
    date: 1922
    kind: book
    credibility: 4
    primary: true
    credibility_note: Tài liệu gốc của lý thuyết Dow; phạm vi công cộng, đọc nguyên văn chương I–XXII (tr. 1–274).
    accessed: 2026-11-30
  - title: "The Wyckoff Method: A Tutorial"
    url: https://chartschool.stockcharts.com/table-of-contents/market-analysis/wyckoff-analysis-articles/the-wyckoff-method-a-tutorial
    author: Roman Bogomazov, Michael Lipsett (Henry O. Pruden biên tập)
    publisher: StockCharts ChartSchool
    kind: education
    credibility: 3
    credibility_note: Bài giảng của người dạy phương pháp Wyckoff (Wyckoff Analytics), có biên tập; cách hệ thống hoá về sau, không phải chữ của chính Wyckoff.
    accessed: 2026-12-04
created: 2026-12-04
updated: 2026-12-04
research:
  keyword: Đọc khối lượng
  date: 2026-12-04
  agent: claude
---

## Định nghĩa

**Khối lượng** (volume) là số đơn vị một tài sản (cổ phiếu, hợp đồng, Bitcoin…) được trao tay giữa người mua và người bán trong một khoảng thời gian, thường là một phiên (Nguồn [2], tr. 33). **Đọc khối lượng** là đọc giá cùng với khối lượng để biết lực cầu, lực cung mạnh hay yếu, và một chuyển động giá có được nhiều người tham gia xác nhận hay không. Cách đọc này có từ những người đọc băng giá đầu thế kỷ 20: Wyckoff đọc giá và khối lượng của từng cổ phiếu trên băng giá để biết bên lớn đang gom hay xả hàng (Nguồn [1]).

Price action thuần chỉ đọc giá; nhiều người theo cách đọc này bỏ hẳn khối lượng (Nguồn [3], tr. 11). Bài này là phần bù cho chỗ đó ([[price-action#Nên kết hợp price action với gì]]).

## Mục tiêu bài học

Sau bài này bạn sẽ:

- giải thích được khối lượng cho biết điều gì mà giá không cho biết, và vì sao "nhiều người mua hơn người bán" là cách hiểu sai;
- đọc được một cây nến cùng khối lượng của nó, và nhận ra lúc nỗ lực lớn mà kết quả nhỏ;
- nhận ra được bốn pha của một xu hướng qua khối lượng, và tâm lý đám đông ở mỗi pha;
- đọc được khối lượng khi giá kiểm tra hỗ trợ, kháng cự và khi giá phá vỡ.

## Giải thích

### Khối lượng nói lên điều gì

Mỗi giao dịch để lại hai thông tin: giá và khối lượng. Khối lượng trả lời câu hỏi "bao nhiêu người, bao nhiêu hàng" đứng sau mức giá đó (Nguồn [2], tr. 33–34):

- **Xác nhận giá.** Càng nhiều hàng được trao tay ở một mức giá thì mức giá đó càng được xác nhận; ít người tham gia thì mức giá đáng ngờ hơn (Nguồn [2], tr. 34).
- **Đo mức quan tâm.** Khối lượng tăng nghĩa là nhiều người thấy cơ hội, dù ở phía mua hay phía bán; khối lượng giảm nghĩa là ít người còn hứng thú và nhiều người đứng ngoài (Nguồn [2], tr. 36).
- **Cho biết tin có quan trọng không.** Tin mới ra mà khối lượng tăng mạnh là thị trường coi trọng tin đó; tin không làm khối lượng thay đổi bao nhiêu là tin ít ý nghĩa với thị trường (Nguồn [2], tr. 35).
- **Đo độ bất đồng.** Khối lượng lớn là hai phe đang bất đồng mạnh và cùng đặt cược; khối lượng nhỏ có thể là cung cầu đang cân bằng, số đông tạm thấy giá "đúng" (Nguồn [2], tr. 36).
- **Bên lớn không giấu được khối lượng.** Tổ chức lớn muốn mua bán mà không bị chú ý, nhưng giao dịch nào cũng phải được ghi lại; khối lượng tăng vọt là dấu hiệu có bên lớn đang tham gia, kể cả khi giá đi rất ít (Nguồn [2], tr. 37). Đây cũng là ý của Wyckoff khi đọc băng giá để biết bên lớn gom hay xả hàng (Nguồn [1]).

Con số khối lượng không quan trọng bằng điều nó cho thấy: lượng hàng đang được hấp thụ (Nguồn [5], tr. 136, 177). Vì vậy khối lượng luôn được đọc **tương đối**: so với mức trung bình gần đây, thường là một đường trung bình của khối lượng (Nguồn [2], tr. 33).

### Mỗi giao dịch có một người mua và một người bán

Câu quen thuộc "giá tăng vì nhiều người mua hơn người bán" là sai. Trong một thị trường khớp lệnh, số hàng người mua mua luôn bằng số hàng người bán bán, và bằng tổng khối lượng; Dormeier viết gọn là B = S = T (Nguồn [2], tr. 41–42). Giá đi lên hay xuống là do bên nào **sốt sắng** hơn: giao dịch khớp ở giá cao hơn trước là cầu đang lấn cung, khớp ở giá thấp hơn là cung đang lấn cầu (Nguồn [2], tr. 42). Vì vậy khối lượng không cho biết bên nào đông hơn; nó cho biết trận giằng co lớn hay nhỏ, và phải đọc cùng hướng đi của giá mới biết bên nào thắng.

### Đọc từng cây nến cùng khối lượng

So giá đóng cửa với phiên trước, rồi xem khối lượng (Nguồn [2], tr. 58–59):

| Giá đóng cửa | Khối lượng | Đọc ra | Nghiêng về |
| --- | --- | --- | --- |
| Tăng | Tăng | Cầu đang lớn lên: nhiều người sẵn sàng mua ở giá cao hơn | Tăng |
| Tăng | Giảm | Cầu yếu dần: ít người còn muốn mua khi giá lên | Giảm |
| Giảm | Tăng | Cung đang lớn lên: nhiều người muốn bán khi giá xuống | Giảm |
| Giảm | Giảm | Cung đang cạn: ít người còn muốn bán | Tăng |

Đọc kỹ hơn thì xem cả **biên độ** của cây nến và **chỗ đóng cửa** trong biên độ đó, giống đọc [[bieu-do-nen-nhat|nến Nhật]] nhưng thêm khối lượng (Nguồn [2], tr. 61):

- **Nến tăng dài, khối lượng lớn, đóng cửa gần đỉnh:** cầu mạnh. Trong thị trường tăng, nó cho thấy xu hướng còn sức; trong thị trường giảm, nó cảnh báo có thể sắp đảo chiều (Nguồn [2], tr. 61).
- **Khối lượng lớn mà giá tăng rất ít:** nỗ lực lớn, kết quả nhỏ. Kiểu thanh này hay gặp ở cuối một xu hướng trung hạn: cầu còn nhiều nhưng bên lớn đang bán ra cho người mua (Nguồn [2], tr. 63–64).
- **Giá chạy nhanh mà khối lượng thấp:** trong thị trường tăng, đó thường là lúc người mua nhỏ lẻ nghe tin tốt và lao vào, còn người hiểu chuyện chờ để bán lại; Dormeier gọi là một thị trường tham lam, và coi đây là dấu hiệu cầu sắp cạn (Nguồn [2], tr. 67). Coulling còn đi xa hơn: giá chạy mạnh mà khối lượng thấp là một cái bẫy, vì bên lớn chỉ đẩy giá mà không tham gia (Nguồn [3], tr. 15).
- **Giá giảm ít, khối lượng thấp, trong thị trường tăng:** chỉ là một quãng nghỉ, xu hướng thường chạy tiếp; câu nói của nghề là "đừng bán khống một thị trường buồn tẻ" (Nguồn [2], tr. 69).
- **Khoảng trống giá và nến trong (inside bar):** khoảng trống đi cùng khối lượng lớn thường đi tiếp theo hướng khoảng trống; khoảng trống thiếu khối lượng có thể quay đầu. Nến trong thường có khối lượng thấp, là quãng nghỉ trước khi xu hướng chạy tiếp; nến trong mà khối lượng lớn là dấu hiệu xu hướng có thể chững lại (Nguồn [2], tr. 69–71).

### Khối lượng trong xu hướng: bốn pha

Một xu hướng khoẻ cần khối lượng đi theo. Như máy bay muốn bay dốc hơn thì phải tăng lực đẩy, giá muốn đi nhanh hơn thì khối lượng ít nhất phải tăng tương ứng; khối lượng thấp báo trước xu hướng sắp đổi, và một lần thủng đường xu hướng với khối lượng thấp thì kém đáng tin (Nguồn [2], tr. 78). Wyckoff mô tả một đợt tăng khoẻ cũng như vậy: khối lượng tăng khi giá lên, nhỏ lại khi giá điều chỉnh, và đỉnh sau cao hơn đỉnh trước (Nguồn [1], chương X).

Từ đó có bốn pha, mỗi pha một trạng thái tâm lý của đám đông (Nguồn [2], tr. 78–85):

| Pha | Giá và khối lượng | Tâm lý | Nghiêng về |
| --- | --- | --- | --- |
| **Cầu mạnh** | Giá tăng, khối lượng tăng | Lòng tham có năng lượng: ngày càng nhiều người chấp nhận giá cao hơn | Xác nhận xu hướng tăng |
| **Cầu yếu** | Giá vẫn tăng, khối lượng giảm | Tự mãn: người giữ hàng không muốn bán, nhưng ngày càng ít người chịu mua ở giá cao; bên lớn bắt đầu rút ra | Cảnh báo đỉnh |
| **Cung mạnh** | Giá giảm, khối lượng tăng | Sợ hãi có năng lượng: ngày càng nhiều người chấp nhận bán rẻ hơn | Xác nhận xu hướng giảm |
| **Cung yếu** | Giá giảm, khối lượng giảm | Thờ ơ: còn ít người muốn bán ở giá đã quá thấp | Cảnh báo đáy |

Nến Nhật cũng đọc khối lượng theo cách đó: khối lượng tăng thì xu hướng hiện tại dễ tiếp tục; giá tăng mà khối lượng giảm thì có rất ít cơ sở để tin xu hướng sẽ tiếp tục (Nguồn [4], chương 15). Bốn pha này khớp với chu kỳ gom hàng – đẩy giá – xả hàng – đạp giá của Wyckoff ([[ket-hop-price-action-voi-phuong-phap-khac#Bốn giai đoạn, bốn trạng thái tâm lý|bốn giai đoạn]]) (tổng hợp của kho).

### Nỗ lực và kết quả

Khối lượng là **nỗ lực**, quãng đường giá là **kết quả**; hai thứ phải tương xứng. Khối lượng lớn thì giá phải đi được một quãng tương xứng; không như vậy là có điều bất thường (Nguồn [6]) (Nguồn [3], tr. 16). Khối lượng lớn bất thường mà giá chỉ chạy trong một khoảng hẹp là dấu hiệu đáng ngờ (Nguồn [1], chương X).

Quy luật này có vẻ trái với ý "xu hướng khoẻ cần khối lượng lớn" ở mục trên. Dormeier gỡ chỗ đó bằng cách xem giá đang ở đâu (Nguồn [2], tr. 85–89):

- **Trong vùng đi ngang, gần hỗ trợ hay kháng cự:** dùng quy luật nỗ lực và kết quả. Khối lượng lớn mà giá không đi được bao xa là bên lớn đang bán ra cho những người mua theo, chờ một cú phá vỡ.
- **Khi xu hướng đã chạy xa:** khối lượng phải tăng ít nhất nhanh như giá. Giá tăng tốc mà khối lượng không theo kịp là bên lớn đang chuyển hàng sang tay người mua nhỏ lẻ.
- Cái khó là phân biệt **tay mạnh** (tổ chức lớn, đủ vốn, đi theo xu hướng lớn) với **tay yếu** (người giao dịch nhỏ lẻ, bị lòng tham và nỗi sợ dẫn dắt). Ở đầu một xu hướng tăng thường là tay mạnh đang mua; ở chỗ xu hướng đã đi quá đà thường là tay yếu (Nguồn [2], tr. 86–88).

Cách đọc các sự kiện trong một vùng gom hàng, xả hàng (bán tháo, cú rũ, đỉnh mua…) bằng khối lượng ở bài [[cau-truc-wyckoff]].

### Khối lượng ở hỗ trợ, kháng cự và khi phá vỡ

- **Lần kiểm tra lại với khối lượng thấp.** Giá về kiểm tra hỗ trợ mà khối lượng thấp là bên bán đã yếu, nghiêng về tăng; giá lên kiểm tra kháng cự mà khối lượng thấp là bên mua đã yếu, nghiêng về giảm (Nguồn [4], chương 15). Một đỉnh được kiểm tra lại với khối lượng nhỏ hơn hẳn lần đầu có thể thành hai đỉnh, nhất là khi có thêm tín hiệu nến (Nguồn [4], chương 15).
- **Phá vỡ cần khối lượng.** Một cú vượt kháng cự hay thủng hỗ trợ nên đi cùng khối lượng lớn bất thường thì mới đáng tin (Nguồn [2], tr. 89); phần lớn phá vỡ giả có khối lượng thấp ([[mau-hinh-gia-co-dien#Phá vỡ giả và cách tự vệ]]).
- **Hỗ trợ, kháng cự là nơi người mua, người bán chờ sẵn.** Giá về hỗ trợ thì người mua cho là rẻ và mua vào, vô tình đỡ giá; giá lên kháng cự thì người bán cho là đắt và bán ra (Nguồn [2], tr. 43). Khối lượng ở đó cho biết họ còn đông hay đã thưa ([[ho-tro-va-khang-cu]]).

### Giới hạn

- **Khối lượng là số tương đối.** Cùng một con số có thể lớn với cổ phiếu này, nhỏ với cổ phiếu khác, nên luôn so với mức trung bình gần đây (Nguồn [2], tr. 33). Khối lượng cũng thấp theo mùa, quanh ngày lễ, và trong ngày thường cao lúc mở cửa và đóng cửa, thấp vào giữa trưa (Nguồn [2], tr. 91).
- **Thị trường không có sàn tập trung thì không có khối lượng thật.** Với ngoại hối giao ngay và vàng giao ngay, phần mềm thường hiện số lần giá thay đổi (khối lượng tick) để thay. Coulling cho rằng số thay thế này dùng tốt như khối lượng thật, và khuyên chỉ so khối lượng trong cùng một phiên giao dịch, vì khối lượng các phiên chênh nhau rất nhiều (Nguồn [3], tr. 3–4, 14). Đó là ý kiến của tác giả; kho chưa đọc nghiên cứu nào kiểm chứng. Với vàng và Bitcoin có hợp đồng tương lai trên sàn, khối lượng của hợp đồng là số đếm thật (tổng hợp của kho).
- **Đọc khối lượng vẫn là đọc chủ quan.** Cùng một thanh khối lượng lớn có thể là tay mạnh đang mua hay đang xả; phải xem giá đang ở đâu trong xu hướng mới đọc được ([[#Nỗ lực và kết quả]]).
- **Nhận định của từng tác giả là nhận định.** Coulling coi mọi thị trường đều bị bên trong điều khiển và khối lượng là thứ để thấy họ (Nguồn [3], tr. 12–14); Dormeier dẫn một số nghiên cứu cho thấy cổ phiếu có khối lượng cao bất thường thường tăng tốt hơn sau đó (Nguồn [2], tr. 39–40). Kho chưa đọc trực tiếp các nghiên cứu này.

## Ví dụ

Ví dụ giả định với Bitcoin (USD): giá đi ngang 90.000–96.000 trong năm tuần, mỗi lần về gần 90.000 khối lượng nhỏ dần (cung đang cạn).

- **Trường hợp A.** Một phiên vượt 96.000, đóng cửa ở 97.800, gần giá cao nhất phiên, khối lượng gấp đôi trung bình năm tuần: cầu mạnh, lần phá vỡ được xác nhận. Vài phiên sau giá lùi về 96.300 với khối lượng nhỏ, rồi đi lên: kháng cự cũ thành hỗ trợ, lần lùi về là chỗ price action tìm nến tín hiệu để mua.
- **Trường hợp B.** Cũng vượt 96.000, nhưng khối lượng chỉ bằng một nửa trung bình, và phiên đóng cửa ở 96.400, xa giá cao nhất: nỗ lực nhỏ, chưa có bên lớn tham gia. Hai phiên sau giá rơi lại dưới 96.000 với khối lượng tăng: phá vỡ giả.

Cách đọc hai trường hợp theo các mục [[#Đọc từng cây nến cùng khối lượng]] và [[#Khối lượng ở hỗ trợ, kháng cự và khi phá vỡ]] (tổng hợp của kho).

## Hiểu sai thường gặp

- **"Giá tăng vì nhiều người mua hơn người bán."** Số mua luôn bằng số bán; giá tăng vì bên mua sốt sắng hơn ([[#Mỗi giao dịch có một người mua và một người bán]]).
- **"Khối lượng lớn là tốt."** Khối lượng lớn chỉ cho biết trận giằng co lớn. Đi cùng giá tăng mạnh thì xác nhận; đi cùng giá không nhúc nhích sau một đợt tăng dài thì là dấu hiệu xả hàng (Nguồn [2], tr. 63–64).
- **"Giá tăng là đủ, không cần xem khối lượng."** Giá tăng mà khối lượng giảm dần là cầu đang yếu đi, thường báo trước đỉnh (Nguồn [2], tr. 79–80) (Nguồn [4], chương 15).
- **"Khối lượng ở mọi nơi đều là số đếm thật."** Ngoại hối và vàng giao ngay chỉ có khối lượng tick để thay ([[#Giới hạn]]).

## Ý chính cần nhớ

- Khối lượng là số hàng được trao tay; nó cho biết bao nhiêu người đứng sau một mức giá, và luôn được đọc so với mức trung bình gần đây.
- Số mua luôn bằng số bán; giá đi theo bên sốt sắng hơn. Khối lượng cho biết trận giằng co lớn hay nhỏ, hướng giá cho biết bên nào thắng.
- Giá và khối lượng cùng tăng hay cùng giảm theo xu hướng là xác nhận; giá đi một đằng, khối lượng một nẻo là cảnh báo. Bốn pha cầu mạnh, cầu yếu, cung mạnh, cung yếu ứng với tham lam, tự mãn, sợ hãi, thờ ơ.
- Nỗ lực (khối lượng) phải tương xứng với kết quả (quãng đường giá); khối lượng lớn mà giá không đi được bao xa sau một đợt tăng dài là dấu hiệu xả hàng.
- Lần kiểm tra hỗ trợ với khối lượng thấp nghiêng về tăng; phá vỡ cần khối lượng lớn mới đáng tin.

## Bài tập

Tự làm trước, rồi mới mở đáp án. Mọi con số là **giả định** để luyện tập.

### Câu 1: Bốn ô của bảng

Gọi tên ý nghĩa của mỗi trường hợp trên hình: (1) giá đóng cửa tăng, khối lượng tăng; (2) tăng, khối lượng giảm; (3) giảm, khối lượng tăng; (4) giảm, khối lượng giảm.

**Đáp án:** (1) Cầu đang lớn lên, nghiêng về tăng. (2) Cầu yếu dần, nghiêng về giảm. (3) Cung đang lớn lên, nghiêng về giảm. (4) Cung đang cạn, nghiêng về tăng.

### Câu 2: Xu hướng tăng mà khối lượng giảm

Giá vàng tăng liên tục ba tuần, đỉnh sau vẫn cao hơn đỉnh trước, nhưng khối lượng của các phiên tăng nhỏ dần. Đây là pha nào? Tâm lý đám đông lúc này ra sao?

**Đáp án:** Pha **cầu yếu**. Giá vẫn tăng nhưng ngày càng ít người chịu mua ở giá cao; người đang giữ hàng tự mãn, không muốn bán, còn bên lớn bắt đầu rút ra. Đây là cảnh báo đỉnh, chưa phải tín hiệu bán: cần thêm dấu hiệu như giá thủng hỗ trợ với khối lượng tăng.

### Câu 3: Lần kiểm tra hỗ trợ

Vàng có hỗ trợ ở 3.800 USD. Lần đầu giá về 3.800 với khối lượng lớn rồi bật lên. Lần thứ hai giá về 3.805 với khối lượng chỉ bằng một nửa lần đầu. Lần thứ hai nói gì?

**Đáp án:** Bên bán đã yếu: giá về kiểm tra hỗ trợ mà khối lượng thấp là lực bán cạn, nghiêng về tăng. Vẫn nên chờ một tín hiệu nến hay một phiên tăng có khối lượng xác nhận rồi mới mua.

### Câu 4: Phá vỡ với khối lượng thấp

Bitcoin vượt kháng cự 96.000 với khối lượng bằng một nửa trung bình, đóng cửa ở 96.400, xa giá cao nhất phiên. Bạn có mua theo không? Vì sao?

**Đáp án:** Chưa nên. Phá vỡ đáng tin thường đi cùng khối lượng lớn bất thường; phá vỡ khối lượng thấp, đóng cửa xa đỉnh là nỗ lực nhỏ, dễ thành phá vỡ giả. Chờ giá đóng cửa vững trên 96.000 với khối lượng tăng, hoặc một lần lùi về kiểm tra 96.000 với khối lượng nhỏ.

### Câu 5: Khối lượng trên biểu đồ ngoại hối

Trên biểu đồ một giờ của vàng giao ngay (XAU/USD), cột khối lượng lúc 15 giờ (phiên London và New York chồng nhau) cao gấp ba cột lúc 3 giờ sáng (phiên châu Á). Có thể kết luận lúc 15 giờ có bên lớn tham gia không?

**Đáp án:** Chưa. Đây là khối lượng tick, không phải số hợp đồng thật, và khối lượng các phiên chênh nhau rất nhiều. Nên so cột đó với các cột cùng khung giờ của những ngày trước, chứ không so với phiên châu Á.

## Câu hỏi thường gặp

### Giá tăng mà khối lượng giảm nghĩa là gì?

Cầu đang yếu đi: ngày càng ít người chịu mua ở giá cao, thường báo trước một đỉnh (Nguồn [2], tr. 79–80). Xem [[#Khối lượng trong xu hướng: bốn pha]].

### Khối lượng lớn là tín hiệu tăng hay giảm?

Tuỳ giá đi cùng nó: khối lượng lớn với giá tăng mạnh là xác nhận, khối lượng lớn mà giá không đi được bao xa sau đợt tăng dài là dấu hiệu xả hàng (Nguồn [2], tr. 61–64). Xem [[#Nỗ lực và kết quả]].

### Khối lượng trong forex và vàng có đáng tin không?

Ngoại hối và vàng giao ngay không có sàn tập trung, nên phần mềm chỉ hiện khối lượng tick để thay; có người dạy phương pháp này cho rằng số đó dùng được nếu so trong cùng phiên (Nguồn [3], tr. 3–4, 14). Xem [[#Giới hạn]].

## Câu hỏi còn mở

- Các nghiên cứu về khối lượng mà Dormeier dẫn (Gervais, Kaniel và Mingelgrin; Blume, Easley và O'Hara 1994) chưa đọc trực tiếp.
- Chưa có nghiên cứu nào trong kho kiểm chứng khối lượng tick so với khối lượng thật; ý "dùng tốt" là của Coulling.
- Sách *A Complete Guide To Volume Price Analysis* của Coulling và tài liệu VSA (Tom Williams) chưa đọc; chương 10–17 của Dormeier (các chỉ báo khối lượng như OBV) chưa đọc kỹ.

## Liên quan

- [[price-action]]: chủ đề trụ cột; khối lượng là phần bù cho price action thuần.
- [[cau-truc-wyckoff]]: đọc các sự kiện trong vùng gom hàng, xả hàng bằng khối lượng.
- [[ket-hop-price-action-voi-phuong-phap-khac]]: ghép price action với chu kỳ Wyckoff.
- [[ho-tro-va-khang-cu]], [[mau-hinh-gia-co-dien]], [[bieu-do-nen-nhat]]
- [[chi-bao-ky-thuat]]: các chỉ báo tính từ khối lượng.
