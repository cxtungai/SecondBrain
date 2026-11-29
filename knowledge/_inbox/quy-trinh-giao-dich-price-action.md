---
title: Quy trình giao dịch price action
type: framework
summary: Quy trình giao dịch price action theo tài liệu gốc của Al Brooks và Wyckoff — đọc bối cảnh, đánh dấu vùng giá, chờ setup hợp bối cảnh, chờ thanh tín hiệu, vào lệnh kèm dừng lỗ và mục tiêu ít nhất gấp đôi tới gấp ba rủi ro, rồi quản lý lệnh.
tags: [trading, phan-tich-ky-thuat]
status: draft
aliases: [Cách giao dịch price action, Setup price action, Price action setup, Cách vào lệnh price action]
sources:
  - title: "Reading Price Charts Bar by Bar — Chapter 1: Price Action (trích đoạn của nhà xuất bản)"
    url: https://media.wiley.com/product_data/excerpt/52/04704439/0470443952.pdf
    author: Al Brooks
    publisher: Wiley
    date: 2009
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc của tác giả price action hiện đại, đọc toàn văn chương 1; tác giả bán khoá học, tỷ lệ thắng là ước tính cá nhân.
    accessed: 2026-11-25
  - title: "Trading Price Action Trends — Chapter 1 (trích đoạn của nhà xuất bản)"
    url: https://media.wiley.com/product_data/excerpt/10/11180665/1118066510-72.pdf
    author: Al Brooks
    publisher: Wiley
    date: 2011
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc, đọc toàn văn chương 1; cùng giới hạn như trên.
    accessed: 2026-11-25
  - title: "How to Trade Price Action Manual (trang giới thiệu)"
    url: https://www.brookstradingcourse.com/how-to-trade-price-action-manual/
    author: Al Brooks
    publisher: Brooks Trading Course
    kind: blog
    credibility: 2
    primary: true
    credibility_note: Của chính tác giả, trên trang bán khoá học; chỉ đọc được phần mở, phần còn lại dành cho người mua.
    accessed: 2026-11-25
  - title: "Price Action Trading Terms Glossary"
    url: https://www.brookstradingcourse.com/price-action-trading-terms-glossary/
    author: Al Brooks
    publisher: Brooks Trading Course
    kind: blog
    credibility: 2
    primary: true
    credibility_note: Bảng thuật ngữ của chính tác giả, trên trang bán khoá học.
    accessed: 2026-11-25
  - title: "How I Trade and Invest in Stocks and Bonds"
    url: https://archive.org/details/cu31924031269552
    author: Richard D. Wyckoff
    publisher: The Magazine of Wall Street
    date: 1922
    kind: book
    credibility: 4
    primary: true
    credibility_note: Tài liệu gốc của Wyckoff, không còn hạn chế bản quyền; đọc trọn 14 chương (bản in lần thứ 5, 1925), số trang theo bản này. Bản đồ sách ở ghi chú riêng.
    accessed: 2026-11-25
  - title: "Studies in Tape Reading"
    url: https://archive.org/details/studiesintapere00wyckgoog
    author: Richard D. Wyckoff (bút danh Rollo Tape)
    publisher: The Ticker Publishing Company (bản quét là bản tái bản của Traders Press)
    date: 1910
    kind: book
    credibility: 4
    primary: true
    credibility_note: Tài liệu gốc của Wyckoff, phạm vi công cộng; đọc nguyên văn chương I–VI.
    accessed: 2026-11-25
  - title: "Trading Price Action Reversals — Chapter 25: Trading Guidelines (phần xem trước)"
    url: https://www.oreilly.com/library/view/trading-price-action/9781118172308/OEBPS/9781118172308_epub_ch_25.htm
    author: Al Brooks
    publisher: Wiley (qua O'Reilly)
    date: 2012
    kind: book
    credibility: 3
    primary: true
    credibility_note: Tài liệu gốc; chỉ đọc được phần mở đầu chương.
    accessed: 2026-11-25
created: 2026-11-25
updated: 2026-11-26
research:
  keyword: Price action
  date: 2026-11-25
  agent: claude
---

## Mục đích

Quy trình này biến các nguyên lý của [[price-action]] thành các bước ra quyết định: **khi nào** vào lệnh, **ở đâu** dừng lỗ, **bao nhiêu** là mục tiêu. Brooks tóm tắt cách làm của mình như sau: trước hết xác định thị trường đang có xu hướng hay đi ngang; nếu có xu hướng thì đó là pha bứt phá hay pha kênh giá; rồi mới cấu trúc lệnh với dừng lỗ và mục tiêu. Ông nhấn mạnh **quản lý lệnh quan trọng hơn chọn tín hiệu** (Nguồn [3]). Ông cũng gọi những gì mình viết là "nguyên tắc" chứ không phải "quy tắc", vì giao dịch là chủ quan và lợi thế luôn nhỏ (Nguồn [7]).

## Mục tiêu bài học

Sau bài này bạn sẽ:

- làm được sáu bước của quy trình, từ đọc bối cảnh tới quản lý lệnh;
- chọn được setup hợp với bối cảnh: đang có xu hướng, đang đi ngang, hay vừa hết một xu hướng dài;
- tính được rủi ro, mục tiêu và tỷ lệ lời/lỗ của một lệnh, và biết khi nào nên bỏ qua lệnh;
- nêu được các quy tắc quản lý lệnh của Wyckoff và Brooks.

## Các bước / thành phần

### Bước 1 — Đọc bối cảnh

- Thị trường đang có [[xu-huong-gia|xu hướng]] hay đi ngang? Xem cả **khung lớn hơn** (tổng hợp của kho), vì theo Brooks xu hướng ở khung nhỏ có thể chỉ là một nhịp trong vùng đi ngang của khung lớn (Nguồn [2]).
- Xu hướng mạnh hay yếu? Thanh xu hướng không có bóng ở phía đóng cửa cho thấy thị trường một chiều và mạnh (Nguồn [1]).
- Wyckoff coi xu hướng là "yếu tố chính" (Nguồn [5], tr. 48) và gọi xu hướng dài hạn là "chiếc la bàn" (Nguồn [5], tr. 91).
- Với cổ phiếu, Wyckoff xét theo thứ tự: xu hướng dài hạn của thị trường → ngành → tình hình công ty → ban lãnh đạo → tài chính và lợi nhuận → **cuối cùng** mới là vị trí của cổ phiếu trong sóng trung hạn 30–60 ngày (Nguồn [5], tr. 90). Chi tiết ở [[wyckoff-how-i-trade-and-invest]].

### Bước 2 — Đánh dấu vùng giá

- Đỉnh/đáy sóng gần nhất, cạnh trên/dưới của vùng đi ngang, đường xu hướng. Chi tiết ở [[ho-tro-va-khang-cu]].

### Bước 3 — Chờ setup hợp bối cảnh

Theo Brooks, setup = bối cảnh (các thanh bên trái) + thanh tín hiệu (Nguồn [4]). Các setup chính trong tài liệu gốc:

| Bối cảnh | Setup | Theo tài liệu gốc |
| --- | --- | --- |
| Xu hướng | **Vào lệnh thuận chiều ở nhịp điều chỉnh** | Brooks đếm H1, H2 (xu hướng tăng) hoặc L1, L2 (xu hướng giảm) để tìm điểm vào (Nguồn [4]). |
| Vừa phá vỡ | **Phá vỡ – điều chỉnh** (breakout pullback) | Một nhịp điều chỉnh nhỏ khoảng 1–5 thanh ngay sau phá vỡ là cơ hội vào theo hướng phá vỡ (Nguồn [4]). |
| Đi ngang | **Mua gần cạnh dưới, bán gần cạnh trên** | Brooks mua thấp bán cao, chốt lời nhanh trong vùng đi ngang (Nguồn [3]); không mua ở đỉnh vùng, không bán ở đáy vùng (Nguồn [1]). |
| Sau xu hướng dài | **Đảo chiều có kiểm tra** | Chỉ giao dịch ngược xu hướng mạnh khi giá đã phá đường xu hướng, rồi có thanh đảo chiều mạnh lúc giá quay lại kiểm tra đỉnh/đáy cũ (Nguồn [1]). |
| Sau nhịp giảm trong xu hướng tăng | **Chờ giá chống đỡ trước áp lực bán (Wyckoff)** | Cổ phiếu tăng từ 100 lên 150 rồi bị đánh xuống 110 trong khi nền tảng không đổi: nếu ở 110 nó chống đỡ mạnh trước áp lực bán thì đáng mua hơn mã vừa tăng nóng và còn trong vùng xả hàng (Nguồn [5], tr. 97–98). Ông gọi đây là đọc "vị thế kỹ thuật": ai đang giữ cổ phiếu, sức mua hay sức bán đã cạn (Nguồn [5], tr. 100–101). |
| Khi có tin quan trọng | **Đọc phản ứng của giá (Wyckoff)** | Sức mạnh hay yếu kém kỹ thuật của thị trường và từng cổ phiếu lộ ra qua cách giá phản ứng trước tin quan trọng. Theo Wyckoff, tiền kiếm được nhờ đón trước điều sắp xảy ra, không phải chờ nó xảy ra rồi chạy theo đám đông (Nguồn [6]). |

**Vào lệnh lần hai.** Brooks coi lần thứ hai giá cho cùng một tín hiệu trong vài thanh là tín hiệu tốt hơn lần đầu (Nguồn [1][4]).

### Bước 4 — Chờ thanh tín hiệu

- Thanh tín hiệu là thanh cuối của setup, ngay trước thanh vào lệnh (Nguồn [4]).
- Brooks cho rằng thanh cuối của setup nên là thanh xu hướng theo hướng định vào lệnh (Nguồn [1]). Cách đọc độ mạnh của thanh tín hiệu có ở [[mau-hinh-nen]].

### Bước 5 — Đặt lệnh: vào, dừng lỗ, mục tiêu

- **Vào lệnh bằng [[cac-loai-lenh-giao-dich|lệnh dừng]]** (stop order): lệnh chỉ khớp khi giá đã đi theo hướng bạn dự định. Brooks khuyên người mới vào lệnh bằng lệnh dừng (Nguồn [3]). Ví dụ của ông: bán ở một tick (bước giá nhỏ nhất) dưới đáy thanh tín hiệu (Nguồn [1]).
- **Dừng lỗ ngay khi vào lệnh.** Wyckoff: rủi ro hầu như luôn phải được giới hạn; cách tốt nhất là tập thói quen đặt dừng lỗ 2–3 điểm sau mỗi lệnh giao dịch ngắn hạn. Ông coi đây là quy tắc mà những người giao dịch thành công nhất đều theo (Nguồn [5], tr. 48). Ông cũng tự nhận phần lớn khoản lỗ lớn của mình là do không đặt dừng lỗ ngay lúc vào lệnh, để lỗ 5–10 điểm thay vì 2–3 điểm (Nguồn [5], tr. 120). Trong sách năm 1910, ông chỉ cách đặt dừng lỗ sát hơn bằng "điểm kháng cự", tức mức giá thị trường quay đầu sau một nhịp hồi. Ví dụ của ông: bán khống ở 130, giá xuống 128, hồi lên 129 rồi quay xuống, thì điểm kháng cự là 129 và dừng lỗ đặt ngay trên đó. Mức rủi ro phải quyết định từ đầu, và chỉ được thay đổi theo hướng có lợi (Nguồn [6]). Với thanh tín hiệu nhỏ mà mạnh, Brooks cho rằng rủi ro chỉ là một tick bên kia thanh đó (Nguồn [1]).
- **Mục tiêu so với rủi ro:**
  - Wyckoff: lợi nhuận dự kiến **ít nhất gấp ba, bốn lần** mức rủi ro, vì chắc chắn sẽ có một phần lệnh thua lỗ (Nguồn [5], tr. 49).
  - Brooks: với lệnh theo sóng, nhắm mức lời **ít nhất gấp đôi** rủi ro (Nguồn [3]).
- **Phương trình của người giao dịch** (trader's equation): theo Brooks, phần lớn lệnh chỉ có xác suất thắng khoảng 40–60% (Nguồn [3]). Nếu lời bằng lỗ thì phải thắng trên 60% số lệnh mới đáng giao dịch (Nguồn [2]).

### Bước 6 — Quản lý lệnh

- **Bảo vệ lợi nhuận:** Wyckoff dời lệnh dừng lên, hoặc bán một nửa để hạ giá vốn của nửa còn lại (Nguồn [5], tr. 49). Brooks dời dừng lỗ từ bên kia thanh tín hiệu lên bên kia thanh vào lệnh, chốt lời từng phần và để phần còn lại chạy (Nguồn [2]).
- **Chỉ thêm khi đang đúng.** Ví dụ của Wyckoff với U.S. Steel: mua 300 cổ phiếu kèm dừng lỗ 3 điểm. Mỗi lần giá lên 2 điểm thì mua thêm 100 cổ, mỗi lô cũng kèm dừng lỗ 3 điểm. Sau khoảng 10 điểm thì ngưng mua, rồi chốt lời hoặc dời dừng lỗ lên để khoá lãi (Nguồn [5], tr. 43–44).
- **Lệnh không chạy thì thoát.** Wyckoff thuật lại quy tắc của Jesse Livermore: thoát lệnh nếu sau hai ba ngày mà lệnh chưa có lãi, vì phán đoán về diễn biến trước mắt đã sai. Livermore còn dặn: hễ thấy mình đang *hy vọng* lệnh sẽ ổn là thoát. Như vậy ông có cả dừng lỗ theo thời gian lẫn theo giá (Nguồn [5], tr. 118–119).
- **Chốt lời theo hành vi của bên lớn, không theo con số cố định.** Wyckoff không chốt vì đã lãi bao nhiêu điểm hay bao nhiêu phần trăm. Ông chờ tới lúc thấy người nội bộ bắt đầu bán: "khi người trong cuộc bán là lúc người ngoài nên bán" (Nguồn [5], tr. 102, 112).
- **Giữ kỷ luật với dừng lỗ ban đầu.** Brooks kể ví dụ người giao dịch hoảng, kéo dừng lỗ sát lại, bị quét ra ngay trước khi giá chạy đúng hướng (Nguồn [1]).
- **Dùng khối lượng nhỏ** để không bị chi phối bởi nỗi lo thua lỗ (Nguồn [3]).
- **Không bình quân giá xuống với lệnh giao dịch.** Wyckoff gọi việc mua thêm khi lệnh đang lỗ là "mò mẫm tìm đỉnh hay đáy" (Nguồn [6]). Trong sách 1922, ông chỉ bình quân giá với khoản **đầu tư** đã biết rõ vì sao giá giảm, và cảnh báo hai lỗi phổ biến là bắt đầu quá sớm và thiếu vốn (Nguồn [5], tr. 134–137).

## Ví dụ áp dụng

Ví dụ giả định: vàng (XAU/USD) đang tăng (đỉnh sau vượt đỉnh trước) trên biểu đồ ngày. Sau đỉnh 4.200 USD/ounce, giá điều chỉnh ba ngày về 4.080 USD.

1. **Bối cảnh:** xu hướng tăng, đây là nhịp điều chỉnh. Setup: vào lệnh thuận chiều ở nhịp điều chỉnh.
2. **Vùng giá:** 4.060–4.100 USD (đỉnh cũ trước đợt tăng gần nhất).
3. **Thanh tín hiệu:** nến ngày hôm nay là nến tăng thân dài, đóng cửa ở 4.115 USD, gần giá cao nhất 4.119 USD; giá thấp nhất là 4.071 USD.
4. **Lệnh:** mua dừng ở 4.120 USD (trên đỉnh thanh tín hiệu). Dừng lỗ 4.070 USD (dưới đáy thanh tín hiệu). Rủi ro 50 USD mỗi ounce.
5. **Mục tiêu:** theo Brooks ít nhất gấp đôi rủi ro, khoảng 4.220 USD; theo Wyckoff ít nhất gấp ba, khoảng 4.270 USD. Nếu mục tiêu hợp lý (vd. đỉnh cũ 4.200 USD) không đạt tỷ lệ này thì bỏ qua lệnh.
6. **Quản lý:** giá lên 4.170 USD thì dời dừng lỗ lên dưới đáy thanh vào lệnh; chốt một nửa quanh 4.200 USD.

Ví dụ chỉ để minh hoạ cách đặt các mức, **không phải khuyến nghị**. Với vàng, giờ cắt nến ngày tuỳ từng phần mềm, nên các mức trên biểu đồ của bạn có thể lệch vài đô la so với nơi khác: xem [[price-action-thi-truong-vang]]. Với crypto, xem [[price-action-thi-truong-crypto]].

## Lưu ý & giới hạn

Các lỗi thường gặp mà tác giả gốc cảnh báo:

- **Giao dịch ngược xu hướng mạnh** là cách thua lỗ của phần lớn người giao dịch (Brooks, Nguồn [4]).
- **Giao dịch trong vùng đi ngang chồng chéo**, nơi các thanh chồng lên nhau và có nhiều doji: người mới nên đứng ngoài tới khi có phá vỡ rõ ràng (Brooks, Nguồn [4]).
- **Dùng thanh đảo chiều ở khung 1 phút**: phần lớn thất bại (Brooks, Nguồn [1]).
- **Lướt sóng ăn ít** đòi tỷ lệ thắng khoảng 70%, điều Brooks cho là không thực tế với phần lớn người giao dịch (Nguồn [4]).
- **Giao dịch quá nhiều:** Wyckoff nêu việc vốn bị hao mòn vì giao dịch quá nhiều hoặc phán đoán kém là một trong những lý do người đọc băng giá thất bại (Nguồn [6]).
- **Giao dịch như thú vui tay trái:** Wyckoff cho rằng hoặc làm giao dịch như một nghề có đào tạo, hoặc đừng làm; không hợp thì nên làm nhà đầu tư (Nguồn [5], tr. 50).
- **Lướt sóng trong ngày:** Wyckoff thấy mua bán liên tục trong ngày chủ yếu làm lợi cho môi giới vì phí. Ông có kết quả tốt nhất khi chờ điểm ngoặt quan trọng và giao dịch theo sóng 10–20 điểm (Nguồn [5], tr. 120–121).
- **Dùng quá nhiều vốn:** ông chỉ dùng 5–10% vốn nhàn rỗi để giao dịch, và cho rằng 85–90% thất bại là do giao dịch quá sức hoặc thiếu vốn (Nguồn [5], tr. 42, 137).

Giới hạn chung:

- Các tỷ lệ (40–60%, 70%, "ba bốn lần") là **kinh nghiệm cá nhân** của các tác giả, không phải số liệu kiểm chứng. Bằng chứng nghiên cứu ở [[nghien-cuu-hieu-qua-phan-tich-ky-thuat]].
- Dừng lỗ "2–3 điểm" của Wyckoff là cho cổ phiếu Mỹ những năm 1920; ngày nay cần đổi theo biến động của từng thị trường.
- Khối lượng lệnh và giới hạn thua lỗ trên toàn tài khoản thuộc về [[quan-ly-rui-ro-giao-dich]].

## Ý chính cần nhớ

- Quy trình gồm sáu bước: đọc bối cảnh, đánh dấu vùng giá, chờ setup hợp bối cảnh, chờ thanh tín hiệu, đặt lệnh (vào lệnh, dừng lỗ, mục tiêu), rồi quản lý lệnh. Brooks nhấn mạnh quản lý lệnh quan trọng hơn chọn tín hiệu.
- Setup phải hợp bối cảnh: trong xu hướng thì vào thuận chiều ở nhịp điều chỉnh; trong vùng đi ngang thì mua gần cạnh dưới, bán gần cạnh trên. Brooks chỉ giao dịch ngược xu hướng mạnh khi giá đã phá đường xu hướng rồi có thanh đảo chiều mạnh lúc quay lại kiểm tra đỉnh hoặc đáy cũ.
- Đặt dừng lỗ ngay khi vào lệnh, và chỉ dời theo hướng có lợi. Wyckoff tự nhận phần lớn khoản lỗ lớn của ông là do không đặt dừng lỗ ngay lúc vào lệnh.
- Mục tiêu phải đủ lớn so với rủi ro: Wyckoff đòi ít nhất gấp ba, bốn lần; Brooks nhắm ít nhất gấp đôi với lệnh theo sóng. Như ví dụ trong bài, mục tiêu hợp lý không đạt tỷ lệ này thì bỏ qua lệnh.
- Các tỷ lệ trong bài (40–60%, 70%, "ba bốn lần") là kinh nghiệm cá nhân của các tác giả, không phải số liệu đã kiểm chứng.

## Bài tập

Tự làm trước, rồi mới mở đáp án. Mọi con số giá là **giả định** để luyện cách tính, **không phải khuyến nghị**.

### Câu 1: Tính rủi ro và mục tiêu

Trong một xu hướng tăng của Bitcoin, thanh tín hiệu có giá cao nhất 95.300 và thấp nhất 94.500 USD. Bạn đặt mua dừng ở 95.400 (trên đỉnh thanh) và dừng lỗ ở 94.400 (dưới đáy thanh). (a) Rủi ro cho mỗi Bitcoin là bao nhiêu? Mục tiêu tối thiểu theo Brooks và theo Wyckoff là bao nhiêu? (b) Đỉnh cũ gần nhất, nơi giá dễ bị chặn lại, là 96.500. Có nên vào lệnh không?

**Gợi ý:** Rủi ro = giá vào − giá dừng lỗ. Brooks: lời ít nhất gấp đôi rủi ro; Wyckoff: ít nhất gấp ba.

**Đáp án:** (a) Rủi ro là 95.400 − 94.400 = **1.000 USD cho mỗi Bitcoin**. Theo Brooks, mục tiêu ít nhất gấp đôi rủi ro, tức từ **97.400** trở lên. Theo Wyckoff, ít nhất gấp ba, tức từ **98.400** trở lên. (b) Tới đỉnh cũ 96.500 chỉ lời được 1.100 USD, chưa tới gấp đôi rủi ro. Theo cách làm ở phần "Ví dụ áp dụng", mục tiêu hợp lý không đạt tỷ lệ thì **bỏ qua lệnh**.

### Câu 2: Phương trình của người giao dịch

Bạn định giao dịch kiểu lời bằng lỗ (mục tiêu bằng đúng mức rủi ro). Theo Brooks, phải thắng bao nhiêu phần trăm số lệnh thì mới đáng? Điều đó nói gì, khi ông cho rằng phần lớn lệnh chỉ có xác suất thắng khoảng 40–60%?

**Đáp án:** Theo Brooks, lời bằng lỗ thì phải thắng **trên 60%** số lệnh mới đáng giao dịch. Phần lớn lệnh chỉ có xác suất thắng khoảng 40–60%, nên kiểu lời bằng lỗ hiếm khi đáng làm; cần mục tiêu lớn hơn rủi ro. Các tỷ lệ này là kinh nghiệm cá nhân của Brooks, không phải số liệu kiểm chứng.

### Câu 3: Chọn setup theo bối cảnh

Với mỗi bối cảnh sau, setup nào phù hợp theo tài liệu gốc? (a) Xu hướng tăng rõ, giá vừa điều chỉnh vài thanh. (b) Giá đi ngang, các thanh chồng lên nhau, nhiều doji. (c) Sau một xu hướng giảm dài, giá vừa phá đường xu hướng giảm.

**Đáp án:** (a) **Vào lệnh thuận chiều ở nhịp điều chỉnh**; Brooks đếm H1, H2 để tìm điểm vào. (b) Người mới nên **đứng ngoài** tới khi có phá vỡ rõ ràng. Nếu giao dịch thì mua gần cạnh dưới, bán gần cạnh trên, và không mua ở đỉnh vùng. (c) **Đảo chiều có kiểm tra**: chưa mua ngay, chờ thanh đảo chiều mạnh lúc giá quay lại kiểm tra đáy cũ.

### Câu 4: Lệnh không chạy, lệnh đang lỗ

(a) Bạn đã mua ba ngày mà lệnh vẫn chưa có lãi, và thấy mình đang *hy vọng* giá sẽ lên. Theo quy tắc của Livermore mà Wyckoff thuật lại, nên làm gì? (b) Lệnh đang lỗ, có nên mua thêm để bình quân giá xuống không?

**Đáp án:** (a) **Thoát lệnh.** Quy tắc của Livermore: thoát nếu sau hai ba ngày mà lệnh chưa có lãi, vì phán đoán về diễn biến trước mắt đã sai; hễ thấy mình đang hy vọng là thoát. (b) **Không**, với lệnh giao dịch. Wyckoff gọi việc mua thêm khi lệnh đang lỗ là "mò mẫm tìm đỉnh hay đáy". Ông chỉ thêm khi đang đúng, như ví dụ U.S. Steel.

### Câu 5: Thứ tự Wyckoff xét một cổ phiếu

Sắp xếp lại theo thứ tự Wyckoff xét trước khi mua một cổ phiếu: tình hình công ty, vị trí của cổ phiếu trong sóng trung hạn, xu hướng dài hạn của thị trường, tài chính và lợi nhuận, ngành, ban lãnh đạo.

**Đáp án:** Xu hướng dài hạn của thị trường → ngành → tình hình công ty → ban lãnh đạo → tài chính và lợi nhuận → **cuối cùng** mới là vị trí của cổ phiếu trong sóng trung hạn 30–60 ngày.

## Câu hỏi thường gặp

### Giao dịch price action gồm những bước nào?

Sáu bước: đọc bối cảnh (xu hướng hay đi ngang), đánh dấu vùng giá, chờ setup hợp bối cảnh, chờ thanh tín hiệu, đặt lệnh kèm dừng lỗ và mục tiêu, rồi quản lý lệnh (Nguồn [3][4]).

### Đặt dừng lỗ ở đâu?

Ở chỗ mà nếu giá tới thì ý tưởng giao dịch đã sai: phía bên kia thanh tín hiệu (Brooks), hoặc ngay sau "điểm kháng cự", tức mức giá thị trường quay đầu sau nhịp hồi gần nhất (Wyckoff). Mức rủi ro quyết định từ đầu và chỉ thay đổi theo hướng có lợi (Nguồn [1][6]).

### Tỷ lệ lời/lỗ bao nhiêu là hợp lý?

Wyckoff đòi lợi nhuận dự kiến ít nhất gấp ba, bốn lần rủi ro (Nguồn [5]). Brooks nhắm ít nhất gấp đôi với lệnh theo sóng (Nguồn [3]). Nếu lời bằng lỗ thì phải thắng trên 60% số lệnh (Nguồn [2]).

### Vì sao nên vào lệnh bằng lệnh dừng?

Lệnh dừng chỉ khớp khi giá đã đi theo hướng bạn dự định, nên tránh được việc vào lệnh khi tín hiệu chưa được xác nhận. Brooks khuyên người mới dùng cách này (Nguồn [3]).

### Khi nào nên thoát lệnh?

Khi chạm dừng lỗ, khi đạt mục tiêu, hoặc khi lệnh không chạy. Wyckoff thuật lại quy tắc của Livermore: thoát nếu sau hai ba ngày mà chưa có lãi, và thoát ngay khi thấy mình chỉ còn hy vọng (Nguồn [5], tr. 118–119).

## Liên quan

- [[price-action]] — chủ đề trụ cột
- [[xu-huong-gia]]
- [[ho-tro-va-khang-cu]]
- [[mau-hinh-nen]]
- [[quan-ly-rui-ro-giao-dich]]
- [[cac-loai-lenh-giao-dich]]
- [[kiem-chung-phuong-phap-giao-dich]]
- [[wyckoff-how-i-trade-and-invest]]: bản đồ sách gốc của Wyckoff
