# Hình minh hoạ cho: cac-loai-lenh-giao-dich

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Lệnh dừng trong price action

```nen
ten: Vào lệnh bán bằng lệnh dừng (giá vàng giả định): thanh tín hiệu giảm có đáy 4.005, lệnh dừng bán đặt một bước giá bên dưới (4.004,99); lệnh chỉ khớp khi giá đi xuống đúng hướng dự định
4100 4110 4040 4050
4050 4060 3980 3990
3990 4030 3985 4025
4025 4045 4020 4040
4040 4050 4005 4010 | ^Thanh tín hiệu
4010 4012 3960 3970 | _Khớp
3970 3975 3920 3930
ngang 4004.99 Lệnh dừng bán
```

## Ví dụ

```nen
ten: Mua vàng ở 4.000, dừng lỗ 3.950 (giả định). Giá rơi một mạch xuống 3.900: lệnh dừng khớp ở giá thị trường lúc đó, có thể 3.940 hay thấp hơn; lệnh dừng giới hạn 3.945 thì không khớp và vị thế vẫn lỗ
3980 4010 3975 4000 | Mua 4.000
4000 4015 3985 3990
3990 3995 3960 3965
3965 3970 3900 3905 | _Rơi
3905 3920 3880 3890
ngang 4000 Giá mua
ngang 3950 Giá dừng (giới hạn 3.945)
```

## Tên lệnh trên MetaTrader 5 và sàn crypto

```nen
ten: Vị trí các lệnh chờ so với giá hiện tại (giá vàng giả định): trên giá là Sell Limit (bán khi giá lên tới) và Buy Stop (mua khi giá vượt lên); dưới giá là Buy Limit (mua khi giá về tới) và Sell Stop (bán khi giá rơi xuống)
3980 4010 3965 3995
3995 4015 3975 3985
3985 4005 3970 4000
ngang 4080 Sell Limit
ngang 4040 Buy Stop
ngang 4000 Giá hiện tại
ngang 3960 Buy Limit
ngang 3920 Sell Stop
```

## Câu 3: Vào lệnh khi giá vượt thanh tín hiệu

```nen
ten: Bitcoin trong xu hướng tăng (giả định): thanh tín hiệu tăng có đỉnh 95.300 — chỉ muốn mua khi giá vượt đỉnh thanh này
90000 92500 89800 92300
92300 95000 92000 94800
94800 96000 94200 94500
94500 94700 93200 93400
93400 95300 93100 95100 | _Thanh tín hiệu
```
