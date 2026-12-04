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
102.8 105 102.6 104.8 | _Vào lệnh
104.8 107.5 104.6 107.2
vung 98.6 102 Vùng đi ngang @1-4
```

```nen
ten: Đảo chiều có kiểm tra (giá vàng giả định): sau đợt giảm dài, giá phá đường xu hướng giảm, rồi quay về kiểm tra đáy cũ 3.800 và có thanh đảo chiều tăng mạnh — lúc đó mới tính mua
4200 4210 4140 4150
4150 4160 4080 4090
4090 4100 4020 4030
4030 4040 3960 3970
3970 3980 3880 3890
3890 3900 3800 3820 | _Đáy cũ
3820 3880 3815 3875
3875 3925 3870 3920 | ^Phá đường xu hướng
3920 3925 3870 3880
3880 3885 3830 3840
3840 3880 3805 3875 | _Thanh đảo chiều
3875 3940 3870 3935
3935 3990 3930 3985
ngang 3800 Đáy cũ
```

## Ví dụ áp dụng

```nen
ten: Ví dụ trong bài: vàng điều chỉnh về 4.080 USD, thanh tín hiệu đóng 4.115 — mua dừng 4.120 (khớp ở thanh kế tiếp), dừng lỗ 4.070, mục tiêu 2R và 3R
3900 3935 3895 3930
3930 3990 3925 3985
3985 4060 3980 4055
4055 4150 4050 4145
4145 4200 4120 4130
4130 4135 4100 4105
4105 4110 4085 4090
4090 4095 4075 4082
4082 4119 4071 4115 | _Thanh tín hiệu
4115 4150 4105 4145
ngang 4270 Mục tiêu 3R
ngang 4220 Mục tiêu 2R
ngang 4120 Mua dừng
ngang 4070 Dừng lỗ
```

```nen
ten: Tiếp ví dụ: mua dừng khớp ở 4.120; khi giá lên 4.170, dời dừng lỗ từ dưới thanh tín hiệu (4.070) lên dưới thanh vào lệnh (4.104); chốt một nửa quanh 4.200
4082 4119 4071 4115 | Thanh tín hiệu
4115 4150 4105 4145
4145 4175 4135 4170
4170 4205 4160 4200 | ^Chốt một nửa
ngang 4120 Mua dừng
ngang 4104 Dừng lỗ mới
ngang 4070 Dừng lỗ ban đầu
```

## Bước 1 — Đọc bối cảnh

```nen
ten: Xu hướng mạnh (giá vàng giả định): thanh tăng thân dài, đóng cửa sát đỉnh — gần như không có bóng ở phía đóng cửa; các thanh ít chồng lên nhau
3800 3842 3798 3840
3840 3881 3836 3880
3880 3925 3876 3924
3924 3960 3918 3958
3958 4002 3954 4000
4000 4041 3996 4040
```

```nen
ten: Để so sánh: thanh chồng chéo, bóng dài ở phía đóng cửa — giá có lên nhưng không một chiều như hình trên (giá vàng giả định)
3800 3850 3780 3820
3820 3860 3790 3805
3805 3870 3795 3850
3850 3880 3810 3830
3830 3900 3820 3860
3860 3910 3840 3850
3850 3930 3845 3900
```

## Bước 4 — Chờ thanh tín hiệu

```nen
ten: Thanh tín hiệu là thanh cuối của setup, ngay trước thanh vào lệnh (giá vàng giả định): nhịp điều chỉnh trong xu hướng tăng, thanh tín hiệu là thanh tăng; lệnh mua dừng đặt trên đỉnh thanh đó khớp ở thanh kế tiếp
3900 3950 3895 3945
3945 4000 3940 3995
3995 4005 3960 3965
3965 3975 3950 3955
3955 3985 3935 3982 | _Thanh tín hiệu
3982 4020 3978 4015 | ^Thanh vào lệnh
ngang 3986 Mua dừng
```

## Câu 1: Tính rủi ro và mục tiêu

```nen
ten: Bitcoin trong xu hướng tăng (giả định): thanh tín hiệu cao 95.300, thấp 94.500; mua dừng 95.400, dừng lỗ 94.400; đỉnh cũ 96.500
92000 93500 91800 93300
93300 95500 93200 95300
95300 96500 95100 96000
96000 96100 94900 95000
95000 95100 94550 94650
94650 95300 94500 95200 | _Thanh tín hiệu
95200 95600 95000 95500
ngang 96500 Đỉnh cũ
ngang 95400 Mua dừng
ngang 94400 Dừng lỗ
```

## Bước 2 — Đánh dấu vùng giá

```nen
ten: Đánh dấu vùng giá (giá vàng giả định): cạnh trên, cạnh dưới của vùng đi ngang cũ, và đỉnh sóng gần nhất — những chỗ giá có thể dừng lại hay quay đầu
3900 3950 3890 3940
3940 3960 3905 3910
3910 3955 3900 3950
3950 3962 3912 3920
3920 3958 3902 3952
3952 4020 3948 4015
4015 4080 4010 4075
4075 4120 4070 4110
4110 4115 4050 4060
4060 4070 4030 4040
ngang 4120 Đỉnh sóng gần nhất
ngang 3960 Cạnh trên vùng cũ
ngang 3900 Cạnh dưới vùng cũ
```

## Bước 5 — Đặt lệnh: vào, dừng lỗ, mục tiêu

```nen
ten: Điểm kháng cự (ví dụ của Wyckoff, đơn vị điểm): bán khống ở 130, giá xuống 128, hồi lên 129 rồi quay xuống — điểm kháng cự là 129, dừng lỗ đặt ngay trên đó
131.5 132 130.5 131
131 131.2 129.6 130 | ^Bán
130 130.2 127.9 128.2 | _128
128.2 129 128 128.8
128.8 129 128.1 128.3 | ^129
128.3 128.4 126.5 126.8
ngang 129.2 Dừng lỗ
```

## Câu 3: Chọn setup theo bối cảnh

```nen
ten: (a) Xu hướng tăng rõ, giá vừa điều chỉnh vài thanh (giá vàng giả định)
3800 3850 3795 3845
3845 3900 3840 3895
3895 3950 3890 3945
3945 3955 3920 3925
3925 3935 3905 3910
3910 3920 3895 3915
```

```nen
ten: (b) Giá đi ngang, các thanh chồng lên nhau, nhiều doji (giá vàng giả định)
3900 3930 3880 3910
3910 3925 3885 3910
3910 3935 3890 3900
3900 3920 3882 3900
3900 3928 3888 3912
3912 3930 3890 3912
3912 3922 3884 3895
```

```nen
ten: (c) Sau một xu hướng giảm dài, giá vừa phá đường xu hướng giảm (giá vàng giả định)
4200 4210 4140 4150
4150 4160 4080 4090
4090 4100 4020 4030
4030 4040 3960 3970
3970 3980 3900 3910
3910 3920 3850 3860
3860 3930 3855 3925
3925 3985 3920 3980 | ^Phá đường xu hướng
3980 3995 3960 3970
3970 3990 3955 3985
```
