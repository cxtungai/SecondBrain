# Hình minh hoạ cho: ho-tro-va-khang-cu

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Trong tài liệu gốc của các phương pháp

```nen
ten: "Điểm kháng cự" của Wyckoff (1910): bán khống ở 130, giá về 128, hồi lên 129 rồi quay xuống — dừng lỗ đặt ngay trên 129
130.8 131.2 129.8 130.1 | Bán khống
130.1 130.3 127.8 128.1
128.1 129 127.9 128.8
128.8 128.95 126.8 127.1
ngang 129 Điểm kháng cự
```

```nen
ten: Wyckoff (1922): lên từ 100 tới 150, bị đánh xuống 110, rồi chống đỡ được trước áp lực bán
100 112 99 111
111 124 110 123
123 137 122 136
136 150 135 148
148 149 136 138
138 139 124 126
126 127 112 114
114 117 109.8 116
116 118 110.2 113
113 116 110 115.5 | Chống đỡ
ngang 110 Hỗ trợ
```

## Ví dụ

```nen
ten: Giá vàng đi ngang 4.000–4.600 USD, phá lên 4.750, quay lại kiểm tra 4.600 rồi bật lên — kháng cự cũ thành hỗ trợ mới (giả định)
4100 4350 4030 4300
4300 4580 4280 4520
4520 4560 4300 4340
4340 4380 4040 4100
4100 4390 4020 4360
4360 4590 4340 4550
4550 4570 4290 4320
4320 4580 4280 4560
4560 4780 4540 4750 | Phá vỡ
4740 4790 4680 4750
4750 4760 4650 4670
4670 4690 4620 4660
4660 4820 4640 4800 | Kiểm tra lại
ngang 4600 Kháng cự cũ
ngang 4000 Hỗ trợ
```
