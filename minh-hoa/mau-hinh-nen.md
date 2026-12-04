# Hình minh hoạ cho: mau-hinh-nen

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Nhóm 1 — nến bóng dài (một cây): búa, người treo cổ, sao băng, búa ngược

```nen
ten: Búa — bóng dưới dài, sau đà giảm
112 113 106 107
107 108 102 103
103 104 98 99
97.5 99 91 98.5 | Búa
```

```nen
ten: Người treo cổ — cùng hình dạng, nhưng sau đà tăng
88 93 87 92
92 97 91 96
96 101 95 100
102 102.3 95.5 101.6 | Người treo cổ
```

```nen
ten: Sao băng — bóng trên dài, sau đà tăng
88 93 87 92
92 97 91 96
96 101 95 100
101 108 100.6 101.5 | Sao băng
```

```nen
ten: Búa ngược — cùng hình dạng, nhưng sau đà giảm
112 113 106 107
107 108 102 103
103 104 98 99
98 104.5 97.6 98.6 | Búa ngược
```

## Nhóm 2 — nhấn chìm (hai cây)

```nen
ten: Nhấn chìm tăng — thân nến tăng bao trùm thân nến giảm trước
112 113 106 107
107 108 102 103
102.5 103 100 100.8
100.2 106 99.5 105.5 | Nhấn chìm tăng
```

```nen
ten: Nhấn chìm giảm — đối xứng, sau đà tăng
88 93 87 92
92 97 91 96
97.5 100 97 99.2
99.8 100.5 94 94.5 | Nhấn chìm giảm
```

```nen
ten: Xuyên đường — mở dưới giá thấp nhất phiên trước, đóng trên điểm giữa thân nến giảm
112 113 106 107
107 108 101 102
100.5 106 100 105.2 | Xuyên đường
ngang 104.5 Điểm giữa thân
```

```nen
ten: Mây đen che phủ — mở trên giá cao nhất phiên trước, đóng dưới điểm giữa thân nến tăng
88 93 87 92
93 99 92.5 98
99.5 100 94.5 95 | Mây đen
ngang 95.5 Điểm giữa thân
```

## Nhóm 3 — harami (hai cây, gần với "inside bar")

```nen
ten: Harami — thân nhỏ nằm trọn trong thân lớn trước đó
112 113 106 107
108 108.5 99 99.5
102 103.5 100 103 | Harami
```

```nen
ten: Inside bar — cả biên độ nằm trong biên độ thanh trước
100 110 95 105
103 107 99 101 | Inside
```

## Nhóm 4 — sao mai, sao hôm (ba cây)

```nen
ten: Sao mai — nến giảm dài, nến nhỏ mở thấp hơn, rồi nến tăng dài
112 113 107 108
108 108.5 100 100.5
99 100 97.5 99.4 | Sao mai
100 107.5 99.5 107
```

```nen
ten: Sao hôm — đối xứng, sau đà tăng
88 93 87 92
92 99.5 91.5 99
100.5 102 100 100.8 | Sao hôm
100 100.5 93 93.5
```

## Nhóm 5 — doji

```nen
ten: Doji — mở bằng đóng
100 106 94 100
```

```nen
ten: Doji chuồn chuồn
100 100 92 100
```

```nen
ten: Doji bia mộ
100 108 100 100
```

## Đánh giá một thanh tín hiệu mạnh hay yếu

```nen
ten: Thanh đảo chiều tăng tốt — thân tăng rõ, đóng cửa gần đỉnh
112 113 107 108
108 109 103 104
103 104 99 100
100 105.5 98.5 105.2 | Thanh tốt
```

```nen
ten: Thanh yếu — thân nhỏ, bóng dài ở phía đối diện
112 113 107 108
108 109 103 104
103 104 99 100
100.5 103 99 100.8 | Thanh yếu
```

## Ví dụ áp dụng

```nen
ten: Giá vàng: nến búa ở hỗ trợ 5.000 USD, phiên sau xác nhận (giả định)
5600 5630 5460 5480
5480 5500 5320 5340
5340 5360 5180 5200
5200 5230 5040 5060
4980 5030 4850 5020 | Búa
5020 5250 5010 5240 | ^Xác nhận
ngang 5000 Hỗ trợ cũ
```

## Dùng tín hiệu theo xu hướng chính

```nen
ten: Tín hiệu theo xu hướng chính (giá vàng giả định): xu hướng chính đang giảm; nến búa xuất hiện nhưng không dùng để mua. Nhịp hồi lên tới khoảng trống giá thì kết thúc bằng một nhấn chìm giảm — lúc đó mới bán, dừng lỗ ngay trên khoảng trống
4250 4260 4190 4200
4200 4210 4110 4120
4060 4070 4000 4010
4010 4020 3960 3970
3970 3975 3900 3910
3910 3920 3860 3870
3870 3890 3810 3880 | _Búa
3880 3960 3875 3950
3950 4030 3945 4020
4020 4065 4010 4055
4060 4068 3990 4000 | _Nhấn chìm
vung 4070 4110 @3-11
ngang 4115 Dừng lỗ
```

## Câu 1: Cùng hình dạng, khác tên

```nen
ten: (a) Sau ba tuần giảm, tại vùng hỗ trợ
3900 3910 3850 3860
3860 3870 3810 3820
3820 3830 3770 3780
3780 3790 3740 3750
3735 3755 3690 3750 | a
ngang 3700 Hỗ trợ
```

```nen
ten: (b) Sau một đợt tăng dài
3600 3650 3595 3645
3645 3700 3640 3695
3695 3750 3690 3745
3745 3800 3740 3795
3795 3850 3790 3845
3835 3855 3790 3850 | b
```

## Câu 2: Đủ ba điều kiện chưa?

```nen
ten: Giá vàng đang lập đỉnh mới thì xuất hiện một nhấn chìm tăng (giả định)
3800 3850 3795 3845
3845 3900 3840 3895
3895 3950 3890 3945
3945 3960 3920 3930
3925 3990 3920 3985 | Nhấn chìm tăng
```

## Câu 3: Nhấn chìm hay harami?

```nen
ten: Sau một đợt giảm: nến 1 mở 105, đóng 100; nến 2 mở 101, đóng 104
115 116 109 110
110 111 104 105
105 106 99 100 | _1
101 105 100 104 | _2
```

## Câu 4: Chờ xác nhận và đặt dừng lỗ

```nen
ten: Bitcoin giảm hai tuần về vùng hỗ trợ 90.000; nến búa có đáy bóng 87.600, đóng cửa 90.300 (giả định)
98000 98500 95500 96000
96000 96500 93500 94000
94000 94500 91500 92000
92000 92300 90200 90500
90000 90500 87600 90300 | _Búa
ngang 90000 Hỗ trợ
```

## Câu 5: Thanh tín hiệu nào tốt hơn?

```nen
ten: Thanh X (giá vàng giả định)

3900 3910 3850 3860
3860 3870 3810 3820
3820 3830 3770 3780
3780 3830 3760 3825 | X
```

```nen
ten: Thanh Y (giá vàng giả định)

3900 3910 3850 3860
3860 3870 3810 3820
3820 3830 3770 3780
3780 3810 3772 3786 | Y
```

## Câu 6: Xuyên đường hay chưa?

```nen
ten: (a) Nến 2 mở 3.940, đóng 4.000 (giả định)

4140 4150 4080 4090
4090 4095 4020 4030
4020 4025 3950 3960 | _1
3940 4005 3935 4000 | 2
ngang 3990 Điểm giữa thân nến 1
```

```nen
ten: (b) Nến 2 mở 3.940, chỉ đóng 3.975 (giả định)

4140 4150 4080 4090
4090 4095 4020 4030
4020 4025 3950 3960 | _1
3940 3980 3935 3975 | 2
ngang 3990 Điểm giữa thân nến 1
```
