# Thư viện tài liệu phân tích kỹ thuật trên máy người dùng

Lập ngày 2026-11-30, theo lời người dùng: "thống kê lại toàn bộ kiến thức từ các tài liệu này để làm nguồn viết bài cho các chủ đề sau này". Đây là bản đồ nguồn để viết bài, không phải tri thức đã duyệt. Mọi ý lấy từ đây vẫn phải đọc lại đúng trang và chấm nguồn theo AGENTS.md.

## Nằm ở đâu, dùng thế nào

- **Tệp gốc:** 87 tệp (PDF, docx, pptx, xlsx) và 2 tệp nén đã giải nén, trên máy người dùng tại `C:\Users\Admin\Downloads\Telegram Desktop\` (các tệp sửa ngày 30/11/2026) và `...\Telegram Desktop\giai-nen\`. Nguồn: một chủ đề trong nhóm Telegram kín của người dùng. Không ghi link hay tên nhóm vào repo.
- **Chữ đã lấy ra:** `...\Telegram Desktop\_chu-trich-xuat\tai-lieu\<id>.txt`, kèm `index.tsv` (id ↔ tên tệp, số trang, số ký tự), và `...\_chu-trich-xuat\flipping-markets\`. PDF có mốc `=== Trang n ===`, là số trang PDF, khác số trang in trong sách. Lấy lại bằng `scripts/doc-thu-muc.mjs … --tu 2026-11-30T08:30:00+07:00`.
- **Chỉ có trên máy người dùng.** Phiên cloud không đọc được các tệp này; khi đó chỉ dùng bản đồ dưới đây để biết nên tìm sách nào.
- **Quy tắc dùng:** người dùng xác nhận đây là tài liệu chuẩn (2026-11-30). Trong bài chỉ dẫn sách (tên, tác giả, NXB, năm, trang in), không dẫn tệp. Chấm uy tín theo tác giả và loại sách (thang trong AGENTS.md):
  - sách gốc của người đặt ra phương pháp là tài liệu gốc;
  - sách chuyên môn có NXB là mức 3–4;
  - ghi chép, bản dịch tóm tắt, tài liệu nhóm cộng đồng là mức 1–2: chỉ làm ý tưởng, cách gọi tên, câu hỏi người đọc Việt Nam.
- **Đã đọc tới đâu (2026-11-30):**
  - đọc hết: 7 bài giảng price action (Chris Capre), kế hoạch giao dịch của khoá Flipping Markets, phần đầu tài liệu Precision Markets;
  - các tệp khác: mới đọc trang đầu, mục lục và vài đoạn;
  - khi viết một chủ đề, đọc kỹ đúng chương ghi dưới đây rồi mới dẫn.
- **Đã đọc thêm (2026-12-01), khi cập nhật Price action:**
  - Nison phần 1 (068): chương 3–6, 8; phần 2 (061): lời mở phần 2, chương 11 (đổi cực), 15 (khối lượng), 20 (cách tác giả dùng nến). Đã dùng cho `mau-hinh-nen`, `ho-tro-va-khang-cu`, `so-sanh-cac-truong-phai-price-action`, `price-action`, `mau-hinh-gia-co-dien`.
  - Schabacker (074): Study II, III (đỉnh tròn, tam giác), IV (hai đỉnh, vai đầu vai phức, mở rộng), VI (định nghĩa tiếp diễn, cờ, cờ đuôi nheo), IX (cả chương), X (quy tắc đo, phá vỡ giả, rũ bỏ). Đã dùng cho bài mới `mau-hinh-gia-co-dien` và `ho-tro-va-khang-cu`. Chưa đọc kỹ: Study V, VII, VIII, XI, XII.
- **Cách dẫn trang:**
  - **Schabacker (074):** trang in = trang PDF − 21 (Study I ở tr. PDF 22 = tr. in 1). Chữ trong PDF bị mã hoá lệch vài ký tự: `Õ` là dấu nháy đơn, `Þ` là "fi", `ß` là "fl", `Ò Ó` là ngoặc kép, `Ð` là gạch ngang. Một số câu bị mất chữ ở chỗ xuống dòng (vd. ngưỡng "khoảng 1 điểm" ở tr. 60): đọc theo câu trước và sau, ghi vào "Câu hỏi còn mở" nếu không chắc.
  - **Nison (068, 061):** bản lược dịch, số trang khác bản gốc, nên dẫn theo chương ("Nguồn [n], chương 4"). Phần 1 do Lê Trung Dũng, Nguyễn Thanh Quế lược dịch; phần 2 do Lê Thu lược dịch. Chương 20 có chỗ dịch nhầm "mua" trong khi mạch ví dụ là lệnh bán (dừng lỗ trên đường cổ, mục tiêu thấp hơn): đọc theo mạch ví dụ và ghi ở `credibility_note`.

## Danh mục tài liệu chính

Cột "id" là số tệp trong `index.tsv`. Cột "Uy tín" là gợi ý ban đầu; chấm lại khi dùng.

| id | Tài liệu | Loại | Uy tín | Ghi chú |
| --- | --- | --- | --- | --- |
| 074 | Richard W. Schabacker, *Technical Analysis and Stock Market Profits* (1932; bản Harriman House Classics, Donald Mack biên tập) | Sách gốc mô hình giá | 4, gốc | 472 trang PDF có chữ. Edwards & Magee (1948) ghi phần một của họ dựa phần lớn vào sách này |
| 068, 061 | Steve Nison, *Japanese Candlestick Charting Techniques*, bản lược dịch tiếng Việt "Biểu đồ kỹ thuật hình nến Nhật Bản" (phần 1: Lê Trung Dũng, Nguyễn Thanh Quế; phần 2: Lê Thu) | Sách gốc nến Nhật (bản dịch) | 4, gốc | 068 là phần 1 (cơ bản, hơn 50 mẫu hình); 061 là phần 2, chương 10–20 (kết hợp với kỹ thuật phương Tây). Bản lược dịch: đối chiếu khi trích chi tiết |
| 078 | Mark Andrew Lim, *The Handbook of Technical Analysis* (Wiley 2015), kèm Test Bank | Giáo trình tổng hợp | 4 | 980 trang PDF, 29 chương có câu hỏi ôn tập. Trang bắt đầu từng chương ở mục chủ đề |
| 081 | Mark Douglas, *Trading in the Zone* (2000), bản tiếng Việt "Tâm lý giao dịch" | Sách gốc tâm lý giao dịch | 4, gốc | 11 chương |
| 077 | Jared Tendler, *The Mental Game of Trading* (2021) | Sách tâm lý giao dịch | 3–4 | Chỉ 40 trang (phần đầu) |
| 001 | Alexander Elder, *Two Roads Diverged: Trading Divergences* (2012), bản tiếng Việt "Hai con đường riêng" | Sách về phân kỳ | 3–4 | 46 trang, phân kỳ MACD |
| 054 | Clif Droke, *Moving Averages Simplified* (Traders' Library) | Sách về đường trung bình | 3 | 7 chương |
| 048 | Buff Pelz Dormeier, *Investing with Volume Analysis* (FT Press 2011) | Sách về khối lượng | 4 | 22 chương: khối lượng trong xu hướng và mô hình, các chỉ báo khối lượng, VPCI |
| 042 | Anna Coulling, *Forex Trading Using Volume Price Analysis* | Sách VPA | 3 | Khối lượng tick trên forex, khung ngày, giờ, 4 giờ |
| 043 | Ed Ponsi, *Forex Patterns & Probabilities* (Wiley 2007) | Sách chiến lược | 3 | Xu hướng, đa khung, cờ và cờ đuôi nheo, phá vỡ |
| 053 | Manesh Patel, *Trading with Ichimoku Clouds* (Wiley 2010) | Sách Ichimoku | 3 | Thành phần, kế hoạch giao dịch, kiểm chứng ngược 2 năm EURUSD |
| 079 | Raoul Hunter, *Trading Forex With Ichimoku Kinko Hyo* | Ebook Ichimoku | 2 | 5 chương, có thống kê |
| 013 | *Advanced Candlesticks and Ichimoku Strategies* | Ebook | 2 | Fibonacci, nến, Ichimoku, ví dụ lệnh |
| 002 | Hoàng Gia Vị (dịch và tổng hợp), *Phương pháp Wyckoff* | Tổng hợp tiếng Việt | 2 | Phần A–D: quy tắc, quy luật, chọn cổ phiếu dẫn dắt, giai đoạn giá, JAC, SOS, thuật ngữ VSA |
| 003 | Muhammad Uneeb, *The Wyckoff's VSA Methodology*, bản lược dịch (Nguyễn Quang Hòa, Hoàng Gia Vị) | Tổng hợp từ diễn đàn | 1–2 | 349 trang: nến, VSA, hỗ trợ kháng cự, Dow, chỉ báo, Wyckoff. Gốc là bài "Trading using VSA" trên Forex Factory |
| 050 | Ths. Đặng Tài An Trang, *Phân tích kỹ thuật và sử dụng phần mềm Metastock* (bài giảng) | Slide bài giảng | 2–3 | Dow, đồ thị, chỉ báo, ví dụ cổ phiếu Việt Nam |
| 051 | "Lý thuyết Dow tóm tắt chi tiết" | Bản dịch bài của StockCharts (dựa trên Rhea, *The Dow Theory*) | 2 | Ví dụ Coca-Cola, Yahoo khoảng 1999 |
| 027–029, 080, 084 | Bộ khoá forex price action tiếng Việt "Cuốn 1–3" (không ghi tác giả) | Khoá học | 1–2 | Cuốn 1: sóng, điểm chốt, trendline, dự báo xu hướng. Cuốn 2: 8 setup, mỗi setup có mục "tâm lý đằng sau setup". Cuốn 3: dừng lỗ, chốt lời, tư duy xác suất |
| 015–021 | Bài giảng price action của Chris Capre (2ndSkies Forex), một thành viên dịch và chú thích | Ghi chép khoá học | 1–2 | Đọc hết; ý chính ở mục chủ đề |
| 026, 038, 044, 076 | Tài liệu cung cầu, Quasimodo do OTL Team dịch: Compression Price Action, Failure To Return, Nazmier Amzar "Cung-cầu chuyên sâu", Tradeguider "The Market Makers Hacks" | Tài liệu cộng đồng | 1 | Nhiều từ viết tắt: QML, MPL, FTR, FTB, DBR/RBR, CPLQ |
| 070, 071, 049, 075 | EmperorBTC: S/R Masterclass, Support and Resistance Zones, Level to Level Trading, thuật ngữ | Tài liệu miễn phí của người dạy trên mạng xã hội | 1–2 | Ví dụ Bitcoin; ghi tham khảo Al Brooks, Bob Volman, Trader Dante, Martin Pring |
| 041, 066 | "Finding Supply and Demand Zones That WORK" (phê bình cách của Sam Seiden); "Supply and Demand Trading" | Ebook cộng đồng | 1–2 | |
| 010 | Danh mục chỉ báo tiếng Việt (theo MetaStock): ATR, Bollinger, CCI, RSI… | Tài liệu dịch | 1–2 | Liệt kê và cách dùng, ví dụ cổ phiếu REE |
| 005, 012 | Tóm tắt Wyckoff–VSA, AKVSA "Accumulation/Distribution" | Tài liệu cộng đồng | 1 | Các bước PS, SC, AR, ST, Spring, JAC, SOS |
| 037 | Elliott Waves Advanced Applying, bản dịch máy | Bản dịch máy | 1 | Elliott Oscillator, setup "Loại hai" ở sóng 4, 5. Câu chữ khó hiểu |
| Flipping Markets (rar) | Khoá Smart Money "Flipping Markets Trading" | Khoá học bán lẻ | 1 | 44 video chưa chép lời; 3 PDF (trading plan 2.0, Precision Markets "Trading Bible", "My Favor Setups"). PDF có link giới thiệu sàn |
| Fail Breakout (rar) | 31 ảnh bài giảng tiếng Việt về phá vỡ thất bại trên vàng khung 5 phút | Ảnh bài giảng | 1 | Mẫu Bob Volman, 3 drive, max pain level, stopping volume, stop hunt, OTLR |

**Bản quét, không có chữ (cần OCR):**
- Murphy, *Technical Analysis of the Financial Markets* (585 trang, id 085);
- *High-Profit Elliott Wave Trades in Real Time* (045);
- *Ichimoku Winners* (047);
- *Efficacy of Supply Demand Swap Zones* (036);
- *Volume Profile Pass* (082);
- *Supply and Demand full guide* (069);
- *Mẫu nến đảo chiều* (056), *Mô hình 2 đỉnh 2 đáy* (055), *Cấu trúc sóng OTL* (024);
- phần lớn *Bí quyết đầu tư và kinh doanh chứng khoán* (014), *Zero Float Entry* (008).

*Fakeout to the Quasimodo Level* (039) có chữ nhưng bị mã hoá lệch 3 ký tự ("W K H" = "the"); giải được nếu cần.

**Ngoài trọng tâm phân tích kỹ thuật** (không dùng cho kho trading, theo AGENTS.md):
- vĩ mô: CPI, PMI, FOMC, NFP, lạm phát, bài The Economist, slide phân tích cơ bản (025, 031, 040, 052, 058, 060, 062, 063, 083);
- crypto: on-chain, PoS (059, 065);
- giờ phiên forex (032);
- sách tiếng Trung về hợp đồng Bitcoin (087);
- ghi chép cá nhân Sensei Dewey (067), mẹo Telegram và TradingView (034, 057).

## Theo chủ đề: nguồn cho bài sau này

Mỗi chủ đề ghi: kho đã có gì, nguồn gốc, nguồn tốt khác, tài liệu cộng đồng, và ý chính đã đọc được. "tr. PDF" là số trang trong tệp; "tr." là số trang in của sách.

### 1. Lý thuyết Dow, xu hướng, ba cấp xu thế
- **Kho:** `xu-huong-gia` (đã có, dẫn Hamilton 1922).
- **Thêm được:**
  - Schabacker, Study I "Major, Intermediate and Minor Movements" (từ tr. 1);
  - mục "The Dow Theory: Its Major Tenets · Limitations of Dow Theory in Practical Trading" nằm cuối Study VIII (quanh tr. 263–300);
  - Handbook, chương 2 Dow (tr. PDF 71) và chương 5 Trend Analysis (tr. PDF 151).
- **Cộng đồng:**
  - bản dịch StockCharts (051) có các giả định của Rhea: xu hướng chính không thể bị thao túng; giá phản ánh mọi thứ; "mua tin đồn, bán tin tức";
  - slide Đặng Tài An Trang (050);
  - Cuốn 1: sóng, ba loại điểm chốt (cơ bản, thứ cấp, vững bền).

### 2. Đường xu hướng và kênh giá
- **Kho:** chưa có bài riêng.
- **Gốc:** Schabacker Study VIII "Trend Line Action" (tr. 263), gồm:
  - định nghĩa, lý thuyết, cách vẽ;
  - kênh xu hướng kép;
  - thế nào là một lần phá đường có ý nghĩa;
  - khối lượng khi phá;
  - các đường xoè quạt (fanning);
  - nhịp quay lại kiểm tra sau khi phá (throwback);
  - ước lượng quãng đường;
  - thang log và thang số học.
- **Thêm:**
  - Handbook chương 5 (tr. PDF 151);
  - Nison chương 11 "Candlesticks và đường xu hướng" (061, tr. PDF 13).
- **Cộng đồng:** Cuốn 1 chương 3–4 (vẽ trendline, đường mới, khi nào dừng chỉnh, đừng vẽ quá nhiều; dự báo xu hướng khi trendline bị phá), cùng tệp Trendline (080) và Xu hướng thị trường (084).

### 3. Hỗ trợ và kháng cự
- **Kho:** `ho-tro-va-khang-cu` (đã có; ngày 2026-12-01 đã thêm định nghĩa, trí nhớ đám đông, đổi vai, thời hạn tác dụng theo Study IX và nguyên lý "đổi cực" của Nison). Schabacker Study IX "Support and Resistance Levels" (tr. 301) gồm:
  - "Tops Become Bottoms";
  - giá trị của biểu đồ tuần;
  - yếu tố khối lượng khi ước lượng ảnh hưởng về sau;
  - kháng cự tạo bởi đường xu hướng.

  Study X "Measuring Rules and Formations" (tr. 333) dùng hỗ trợ, kháng cự để đo mục tiêu.
- **Cộng đồng:**
  - EmperorBTC (070, 071, 049): vùng hỗ trợ, kháng cự, giao dịch từ mức này tới mức kia;
  - 10 mẹo của Capre (mục 14);
  - Cuốn 2 chương 3 "Vùng giằng co", mỗi setup có mục tâm lý.

### 4. Mô hình giá cổ điển
- **Kho:** `mau-hinh-gia-co-dien` (bản nháp 2026-12-01, theo Study II–IV, VI, X). Còn có thể thêm: Study V (tam giác ngược, kim cương, hình chữ nhật, hòn đảo) và Handbook chương 13.
- **Gốc:** Schabacker:
  - Study II (tr. 29): người trong cuộc và công chúng, khối lượng ở điểm đảo chiều, đảo chiều một ngày, vai đầu vai, đường cổ, độ tin cậy, "logic của mô hình";
  - Study III (tr. 65): đáy tròn, tam giác cân, tam giác vuông, tam giác tăng và giảm, nêm, độ tin cậy của phá vỡ sớm và muộn, quan hệ giữa cỡ mô hình và quãng đường giá;
  - Study IV (tr. 105): hai đỉnh, hai đáy, điều kiện hợp lệ, hai đỉnh giả, mô hình phức hợp, mô hình mở rộng (broadening top);
  - Study V (tr. 143): tam giác ngược, kim cương, hình chữ nhật, đảo chiều hòn đảo;
  - Study VI (tr. 177): mô hình tiếp diễn (tam giác, chữ nhật, cờ, cờ đuôi nheo, vai đầu vai tiếp diễn);
  - Study VII (tr. 219): các khoảng trống giá (xem mục 5);
  - Study X (tr. 333): quy tắc đo.
- **Thêm:**
  - Handbook chương 13 Chart Pattern Analysis (tr. PDF 521) và chương 7 Bar Chart Analysis (tr. PDF 235);
  - Ponsi chương 12 "Flags and Pennants" (tr. PDF 174).
- **Tâm lý đám đông:** Schabacker mở Study II bằng "Public vs. Insiders · Detecting Professional Operations". Đây là cách ông giải thích mô hình theo hành vi người mua bán, hợp với sợi chỉ tâm lý của kho.

### 5. Khoảng trống giá (gap)
- **Kho:** chưa có.
- **Gốc:** Schabacker Study VII: khoảng trống phá vỡ (break-away gap), tiếp diễn (continuation gap), kiệt sức (exhaustion gap), các biến thể của hòn đảo, khoảng trống ngày chia cổ tức. Nến Nhật có "window" (Nison, chương về mô hình tiếp diễn).

### 6. Biểu đồ nến và mô hình nến
- **Kho:** `bieu-do-nen-nhat`, `mau-hinh-nen` (đã có). Ngày 2026-12-01, `mau-hinh-nen` đã đối chiếu tiêu chí từng mô hình với bản dịch Nison (chương 4–6, 8); `bieu-do-nen-nhat` chưa thêm gì từ chương 3. Bản dịch Nison (068) có:
  - cấu tạo nến (chương 3);
  - các mô hình đảo chiều: búa, người treo cổ, nhấn chìm, sao mai, sao hôm, doji, harami…;
  - mô hình tiếp diễn (chương 7: rising, falling three methods, mat-hold).

  Phần 2 (061): kết hợp nến với đường xu hướng (tr. PDF 13), mức thoái lui (37), MA (42), dao động (51), khối lượng (62), sóng Elliott (66), "Tôi đã dùng nến thế nào" (70). Bản lược dịch nên đối chiếu số trang với bản gốc khi dẫn.
- **Thêm:** Handbook chương 14 (tr. PDF 567).
- **Cộng đồng:** sổ tay mô hình nến (086), "Bắt đáy cùng nến đảo chiều + phân kỳ RSI" (022).

### 7. Chỉ báo kỹ thuật
- **Kho:** `chi-bao-ky-thuat` (bản nháp 2026-12-04). Đã đọc: Handbook chương 8 (tr. in 235–262; trang in = trang PDF − 26), Elder *Two Roads Diverged* bản dịch tr. 3–14, Droke phần giới thiệu và chương 1 (tr. 7–11), Nison phần 2 chương 13–14, và trang "Bollinger Band Rules" của chính Bollinger (tài liệu gốc, 22 quy tắc). Chưa đọc: Handbook chương 9, 11, 12, 21; tài liệu gốc của Wilder (RSI) và Appel (MACD).
- **Nguồn:** Handbook có các chương:
  - 8 "Window Oscillators and Overlay Indicators" (tr. PDF 261);
  - 9 "Divergence Analysis" (293);
  - 11 "Moving Averages" (459);
  - 12 "Envelopes and Methods of Price Containment", tức các dải như Bollinger (491);
  - 21 "Volatility Analysis" (759).

  Thêm: Droke *Moving Averages Simplified* (MA đơn, hai MA, chu kỳ giá, MA làm hỗ trợ kháng cự); Elder *Two Roads Diverged* (phân kỳ MACD).
- **Thiếu tài liệu gốc của từng chỉ báo:** Wilder 1978 (RSI, ATR, ADX), Appel (MACD), Bollinger. Khi viết cần tìm thêm; không lấy định nghĩa gốc từ tài liệu cộng đồng.
- **Cộng đồng:** danh mục chỉ báo theo MetaStock (010), EMA34/EMA89 (035), "10 điều về đường trung bình" (007).

### 8. Fibonacci
- Handbook chương 10 (tr. PDF 383).
- Nison phần 2 chương 12.
- *Advanced Candlesticks and Ichimoku* chương 2 (tr. PDF 25).

Gốc của các tỉ lệ (Elliott, Frost & Prechter) đã có trong kho qua EWI.

### 9. Ichimoku
- Handbook chương 16 (tr. PDF 653).
- Patel (Wiley): thành phần Tenkan, Kijun, Chikou, Kumo; kế hoạch giao dịch; kiểm chứng ngược 2 năm EURUSD; yếu tố thời gian.
- Hunter: có thống kê ở chương 5.
- *Advanced Candlesticks and Ichimoku* chương 4.

Gốc là Goichi Hosoda: không có trong thư viện.

### 10. Khối lượng, VSA
- **Kho:** `doc-khoi-luong` (bản nháp 2026-12-04). Đã đọc: Dormeier chương 4–7 (tr. in 32–91; trang in = trang PDF − 19), Coulling phần giới thiệu (tr. in 3–16; trang in = trang PDF − 1), Nison phần 2 chương 15. Chưa đọc: Dormeier chương 8–17 (khối lượng trong mô hình, OBV, VPCI), Handbook chương 6, Schabacker "General Review of Volume".
- **Nguồn:**
  - Dormeier: khối lượng trong xu hướng (chương 7) và trong mô hình (chương 8), OBV và các chỉ báo tích luỹ, VPCI (chương 17), độ rộng thị trường;
  - Coulling: VPA trên forex với khối lượng tick;
  - Handbook chương 6 "Volume and Open Interest" (tr. PDF 199), chương 17 Market Profile (677);
  - Nison phần 2: nến và khối lượng;
  - Schabacker: "General Review of Volume", cuối Study VIII.
- **Cộng đồng:** Uneeb VSA (003), "Market Makers Hacks" của Tradeguider (076), ảnh "stopping volume" (Fail Breakout).

### 11. Wyckoff
- **Kho:** bài nguồn `wyckoff-how-i-trade-and-invest`, bài `ket-hop-…` (đã có).
- **Thêm, mức 2:**
  - Hoàng Gia Vị (002): hai quy tắc, ba quy luật, chu kỳ kinh tế và chứng khoán, chọn cổ phiếu dẫn dắt bằng sức mạnh tương đối, vào tiền từng bước, JAC, SOS, thuật ngữ VSA ở Phần D;
  - Uneeb, các trang Wyckoff (tr. in 169–243);
  - tóm tắt (005) và AKVSA (012) liệt kê từng bước PS, SC, ST, AR, ST pha B, Spring, JAC, SOS.

### 12. Sóng Elliott
- **Kho:** có trong `ket-hop-…`.
- **Thêm:** Handbook chương 18 (tr. PDF 699); Nison phần 2 "nến và sóng Elliott" (061, tr. PDF 66).
- Bản 037 là dịch máy, chỉ tham khảo.

### 13. Cung cầu (SnD), Quasimodo, Smart Money (SMC): các trường phái phổ biến trong cộng đồng
- **Kho:** chưa có. Nếu viết, nên là bài so sánh trường phái, nêu rõ gốc và mức bằng chứng: SnD bắt nguồn từ cách dạy của Sam Seiden (Online Trading Academy); SMC từ ICT (Michael J. Huddleston). Cả hai gốc đều chưa có trong thư viện, và tài liệu ở đây đều mức 1.
- **Ý chính đã đọc**, khoá Flipping Markets, kế hoạch giao dịch 2.0:
  - vùng cung, cầu là nơi giá rời đi nhanh, để lại vùng mất cân bằng (IFC) và phá cấu trúc (BOS) hoặc đổi tính chất (CHoCH);
  - vùng chưa bị chạm lại là "unmitigated";
  - xét bên nào đang kiểm soát;
  - các kiểu vào lệnh: flip, CHoCH, tiếp diễn, vào ở 50% (equilibrium);
  - thanh khoản là các cụm dừng lỗ ở đỉnh, đáy bằng nhau;
  - quản lý: rủi ro 1% mỗi lệnh, nghỉ sau khi thua 2%, dừng lỗ 1,5–2 pip, chỉ giao dịch phiên New York.

  Precision Markets: vùng đắt và rẻ (premium, discount), các "kill zone" theo giờ London.
- **Tài liệu khác:**
  - OTL Team (026, 038, 044): Compression, Failure To Return, Quasimodo, DBR/RBR, Maximum Pain Level;
  - 041 phê bình cách giao dịch vùng cung cầu phổ biến.

### 14. Price action theo Chris Capre (đã đọc hết 7 bài, ghi chép của thành viên Thịnh)
- **"Kim tự tháp price action"** ba tầng: giai đoạn đẩy và điều chỉnh (impulsive, corrective); xu hướng biến động mạnh hay êm (volatile, non-volatile); vùng hỗ trợ kháng cự. Gốc của cả ba là dòng lệnh (order flow).
- **Nhận ra giai đoạn đẩy:** thân nến dài, một màu chủ đạo, giá đóng cửa sau thuận chiều. Giai đoạn điều chỉnh thì ngược lại.
- **Đo đà bằng độ chồng lấn:** nến sau chồng lên nến trước càng ít thì đà càng mạnh.
- **Xu hướng êm và biến động:** xu hướng êm (non-volatile) có kênh hẹp, một bên áp đảo. Xu hướng biến động (volatile) có kênh rộng; chia làm "sạch" (phá rồi quay lại kiểm tra mức cũ) và "không sạch".
- **10 mẹo về hỗ trợ, kháng cự.** Ví dụ: mức ở khung lớn giữ tốt hơn; lần kiểm tra đầu thường tốt nhất; vùng chứ không phải đường; bị từ chối nhanh là dấu hiệu tổ chức lớn; cách giá tấn công một mức là thông tin, không phải xác nhận.
- **Vùng mua bán (Long Short Zone)** xác định theo cấu trúc điều chỉnh dài hạn, theo điểm phá vỡ, hoặc theo cấu trúc điều chỉnh ngắn hạn.
- **Dùng thế nào:** gốc là khoá của Capre (2ndSkies Forex), uy tín 2. Hợp để thêm một dòng vào `so-sanh-cac-truong-phai-price-action` nếu đọc được tài liệu của chính Capre. Ý "đo đà bằng độ chồng lấn" giống cách Brooks đọc thanh xu hướng: đối chiếu trước khi viết.

### 15. Phá vỡ giả, phá vỡ thất bại
- **Kho:** rải rác trong `price-action`, `ho-tro-va-khang-cu`, `ket-hop-…` (cú rũ, vượt đỉnh giả).
- **Bài riêng nên dựa vào gốc đã có trong kho:**
  - Brooks: phần lớn nỗ lực phá vỡ thất bại;
  - Volman: phá vỡ lần đầu, lần hai;
  - Wyckoff: spring, upthrust;
  - thêm Schabacker "Illustration of a False Double Top" (Study IV) và "What Constitutes a Significant Break" (Study VIII).
- **Cộng đồng:**
  - Cuốn 2 chương 2 "Phá vỡ vùng giằng co thất bại", chương 4 "Nến xu hướng thất bại", có mục tâm lý;
  - 31 ảnh Fail Breakout;
  - Ponsi chương 11 "Keys to Intraday Breakouts" (tr. PDF 166).

### 16. Quản lý rủi ro, dừng lỗ, chốt lời
- **Kho:** `quan-ly-rui-ro-giao-dich` (đã có).
- **Thêm:**
  - Handbook chương 26 "Trader Risk Profiling and Position Analysis" (tr. PDF 851);
  - Cuốn 3: dừng lỗ ban đầu, dời dừng lỗ, sai lầm khi đặt; chốt lời, thoát lệnh khi có dấu hiệu đảo chiều; tư duy xác suất; "vòng tròn phân tích" (viết ra và đánh giá lại);
  - bảng tính khối lượng lệnh (064).

### 17. Tâm lý người giao dịch
- **Kho:** chưa có bài.
- **Gốc:** Mark Douglas, *Trading in the Zone* (081), các chương và trang PDF:

  | Chương | Nội dung | Trang PDF |
  | --- | --- | --- |
  | 1 | Phân tích cơ bản, kỹ thuật hay tâm lý | 13 |
  | 2 | Sức hấp dẫn và nguy hiểm của trading | 23 |
  | 3 | Chịu trách nhiệm | 33 |
  | 4 | Kiên định | 50 |
  | 5 | Sự năng động của nhận thức | 57 |
  | 6 | Quan điểm của thị trường: nguyên tắc "không xác định" | 69 |
  | 7 | Luôn nghĩ theo xác suất | 77 |
  | 8–10 | Niềm tin | 93, 100, 109 |
  | 11 | Tư duy của người chuyên nghiệp | 120 |

- **Thêm:**
  - Tendler: mục lục gồm tham lam, sợ hãi, mất bình tĩnh (tilt), tự tin, kỷ luật, nhưng tệp chỉ có 40 trang đầu;
  - Handbook chương 25 "Investor Psychology" (tr. PDF 839).
- **Cộng đồng:** 35 nguyên nhân thua lỗ (tóm từ Steve Burns), 7 bước luyện tâm lý, FOMO và FUD, các tâm lý thường gặp, "Tự sự trader".

### 18. Tâm lý số đông, chỉ báo tâm lý thị trường
- **Kho:** mục "Đọc biểu đồ là đọc tâm lý đám đông" trong `phan-tich-ky-thuat`.
- **Đào sâu thêm:**
  - Handbook chương 23 "Sentiment Indicators and Contrary Opinion" (tr. PDF 805) và chương 4 "Market Phase Analysis" (tr. PDF 125);
  - Dormeier mục "Fear and Greed";
  - Schabacker "Public vs. Insiders".

### 19. Kiểm chứng và hệ thống giao dịch
- **Kho:** `kiem-chung-phuong-phap-giao-dich` (đã có).
- **Thêm:** Handbook chương 27 "Integrated Technical Analysis" (tr. PDF 875) và "Technical Trading Systems" (tr. PDF 939); Patel chương kiểm chứng ngược.

### 20. Các chủ đề khác trong Handbook (chưa có kế hoạch)
- Point and figure: chương 15 (tr. PDF 615).
- Gann: chương 19 (713).
- Chu kỳ: chương 20 (739).
- Độ rộng thị trường: chương 22 (785).
- Sức mạnh tương đối: chương 24 (819).

## Gợi ý thứ tự viết bài (đề xuất của agent, người dùng quyết)

1. ~~Mô hình giá cổ điển~~ (đã viết 2026-12-01). Còn lại: Study V, VII; Handbook chương 13.
2. ~~Cập nhật `mau-hinh-nen` theo bản dịch Nison, `ho-tro-va-khang-cu` theo Schabacker IX~~ (đã làm 2026-12-01); ~~`bieu-do-nen-nhat` theo chương 3 của Nison~~ (2026-12-04).
3. Đường xu hướng: Schabacker VIII.
4. ~~Chỉ báo kỹ thuật~~ (đã viết 2026-12-04). Còn lại: tài liệu gốc Wilder, Appel; Handbook chương 9, 11, 12.
5. ~~Đọc khối lượng~~ (đã viết 2026-12-04). Còn lại: Dormeier chương 8–17, Handbook chương 6.
6. Khoảng trống giá: Schabacker VII.
7. Phá vỡ giả: dựa vào gốc đã có trong kho.
8. Tâm lý người giao dịch: Douglas.
9. Các trường phái cộng đồng (SnD, SMC, Capre): chỉ khi tìm được tài liệu của chính người đặt ra.
