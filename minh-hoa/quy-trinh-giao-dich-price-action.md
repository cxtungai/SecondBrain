# Hình minh hoạ cho: quy-trinh-giao-dich-price-action

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Bước 3 — Chờ setup hợp bối cảnh

```nen
ten: Phá vỡ – điều chỉnh: thoát khỏi vùng đi ngang, điều chỉnh vài thanh, rồi vào lệnh theo hướng phá vỡ
99 101.5 98.6 101
101 101.8 99 99.4
99.4 101.7 98.8 101.3
101.3 101.9 99.2 99.6
99.6 104.8 99.5 104.5 | Phá vỡ
104.5 104.9 103 103.4
103.4 103.8 102.2 102.8
102.8 105 102.6 104.8 | Vào lệnh
104.8 107.5 104.6 107.2
vung 98.6 102 Vùng đi ngang @1-4
```

## Ví dụ áp dụng

```nen
ten: Ví dụ trong bài: vàng điều chỉnh về 4.080 USD, thanh tín hiệu đóng 4.115 — mua dừng 4.120, dừng lỗ 4.070, mục tiêu 2R và 3R
3900 3935 3895 3930
3930 3990 3925 3985
3985 4060 3980 4055
4055 4150 4050 4145
4145 4200 4120 4130
4130 4135 4100 4105
4105 4110 4085 4090
4090 4095 4075 4082
4082 4119 4071 4115 | Thanh tín hiệu
ngang 4270 Mục tiêu 3R
ngang 4220 Mục tiêu 2R
ngang 4120 Mua dừng
ngang 4070 Dừng lỗ
```
