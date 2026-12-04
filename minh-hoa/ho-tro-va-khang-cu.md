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

## Vì sao hỗ trợ và kháng cự hình thành

```nen
ten: Giá vàng đi ngang lâu trong vùng 4.200–4.300 (nhiều người đã mua bán ở đây), chạy nhanh lên 4.600, rồi quay lại vùng cũ và được đỡ — người lỡ mua lần trước thấy cơ hội thứ hai (giả định)
4250 4290 4210 4230 90
4230 4280 4200 4270 100
4270 4300 4240 4250 95
4250 4290 4215 4280 100
4280 4300 4230 4240 90
4240 4285 4205 4275 95
4275 4300 4250 4260 90
4260 4295 4225 4290 100
4290 4380 4285 4370 110
4370 4470 4365 4460 80
4460 4600 4455 4580 70
4580 4590 4480 4490 60
4490 4500 4380 4390 60
4390 4400 4300 4320 70
4320 4340 4285 4335 120 | Quay lại vùng cũ
4335 4420 4330 4410 100
4410 4500 4400 4490 90
vung 4200 4300 Giá đứng lâu, khối lượng lớn @1-9
```

## Cách xác định

```nen
ten: Đỉnh, đáy phản ứng lặp lại quanh 4.000 và 3.800: cạnh trên, cạnh dưới của vùng đi ngang là kháng cự, hỗ trợ. Có lần giá chưa chạm đã quay đầu, có lần xuyên nhẹ qua đường, nên coi chúng là vùng (giá vàng giả định)
3950 3960 3880 3890
3890 3900 3820 3830
3830 3840 3800 3835 | _Đáy 1
3835 3900 3830 3890
3890 3960 3880 3950
3950 4000 3940 3960 | ^Đỉnh 1
3960 3965 3880 3890
3890 3895 3820 3830
3830 3840 3805 3838 | _Đáy 2
3838 3920 3835 3910
3910 3995 3905 3985 | ^Đỉnh 2
3985 3990 3900 3910
3910 3915 3830 3840
3840 3850 3792 3845 | _Đáy 3
3845 3900 3840 3895
ngang 4000 Kháng cự
ngang 3800 Hỗ trợ
```

## Đổi vai khi bị phá

```nen
ten: Hỗ trợ đổi vai: giá vàng được đỡ ở 4.000 hai lần, rồi thủng xuống 3.850; nhịp hồi lên gần 4.000 bị chặn — hỗ trợ cũ thành kháng cự mới (giả định)
4150 4160 4080 4090
4090 4100 4010 4020
4020 4030 4000 4025 | _Được đỡ
4025 4120 4020 4110
4110 4130 4060 4070
4070 4080 4005 4015
4015 4020 3920 3930 | Thủng
3930 3940 3850 3860
3860 3940 3855 3930
3930 3995 3925 3960 | ^Bị chặn
3960 3965 3880 3890
3890 3900 3790 3800
ngang 4000 Hỗ trợ cũ, kháng cự mới
```

## Một mức cũ còn tác dụng bao lâu

```nen
ten: Mức cũ không giữ được cũng là thông tin: giá vàng xuyên thẳng qua hỗ trợ 4.000 mà không dừng — đà giảm rất mạnh, giá chạy tới mức kế tiếp 3.700 (giả định)
4200 4210 4120 4130
4130 4140 4050 4060
4060 4065 3900 3910 | Xuyên
3910 3920 3800 3810
3810 3820 3710 3720
3720 3740 3700 3735 | _Dừng ở mức kế tiếp
3735 3790 3730 3780
ngang 4000 Hỗ trợ cũ
ngang 3700 Mức kế tiếp
```

## Cách dùng trong giao dịch price action

```nen
ten: Phá vỡ giả rồi phá vỡ thất bại: giá vàng vượt kháng cự 4.100 rồi quay ngay vào vùng; sau đó phá xuống dưới hỗ trợ 3.900 — cái bẫy với người đã mua theo cú phá lên (giả định)
4000 4080 3990 4070
4070 4100 4020 4030
4030 4040 3910 3920
3920 3990 3900 3980
3980 4060 3975 4050
4050 4095 4040 4090
4090 4140 4085 4130
4130 4135 4040 4050 | ^Phá vỡ giả
4050 4060 3960 3970
3970 3980 3880 3890
3890 3900 3820 3830 | _Phá vỡ thất bại
ngang 4100 Kháng cự
ngang 3900 Hỗ trợ
```

## Câu 3: Phá vỡ thật hay giả?

```nen
ten: Giá vàng đi ngang 2.000–2.200; một phiên vượt lên 2.230 nhưng đóng cửa 2.180, phiên sau về 2.100 (giả định)

2100 2180 2090 2170
2170 2195 2120 2130
2130 2140 2020 2030
2030 2080 2005 2070
2070 2150 2060 2140
2140 2190 2130 2185
2185 2230 2170 2180 | ^Vượt 2.230
2180 2185 2095 2100
ngang 2200 Cạnh trên
ngang 2000 Cạnh dưới
```

## Câu 4: Kháng cự cũ đổi vai

```nen
ten: Lần này giá vàng vượt 2.200 và đóng cửa phía trên nhiều phiên liền, rồi quay về 2.210 (giả định)

2100 2180 2090 2170
2170 2195 2120 2130
2130 2140 2020 2030
2030 2080 2005 2070
2070 2150 2060 2140
2140 2190 2130 2185
2185 2250 2180 2240
2240 2270 2225 2260
2260 2280 2235 2245
2245 2250 2210 2220 | _2.210
ngang 2200 Cạnh trên cũ
ngang 2000 Cạnh dưới
```

## Câu 2: Vì sao đỉnh cũ thành kháng cự?

```nen
ten: Giá vàng từng đi ngang hai tháng quanh đỉnh 5.000, giảm sâu, nay hồi lên gần 5.000 thì chững lại (giả định)
4850 4980 4840 4960
4960 5010 4930 4950
4950 5000 4920 4990
4990 5010 4940 4955
4955 5005 4935 4985
4985 5000 4920 4930
4930 4940 4800 4810
4810 4820 4650 4660
4660 4680 4520 4540
4540 4650 4530 4640
4640 4800 4630 4790
4790 4920 4780 4910
4910 4985 4880 4900 | ^Chững lại
vung 4920 5010 @1-6
```
