# Hình minh hoạ cho: mau-hinh-gia-co-dien

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Ví dụ thực tế

```nen
ten: Ví dụ trong bài (giá vàng giả định): vai đầu vai đỉnh, vai phải khối lượng thấp hơn đầu; phiên đóng cửa 3.660 phá đường cổ 3.700 với khối lượng tăng; đo từ đỉnh đầu 4.000 tới đường cổ được 300, nên mục tiêu tối thiểu là 3.400; giá hồi về đường cổ là cơ hội bán thứ hai
3500 3580 3490 3570 100
3570 3680 3560 3670 110
3670 3790 3660 3780 120
3780 3850 3760 3800 150 | Vai trái
3800 3810 3720 3730 110
3730 3750 3700 3740 90
3740 3880 3735 3870 140
3870 4000 3860 3960 190 | Đầu
3960 3970 3780 3790 140
3790 3800 3700 3720 120
3720 3800 3710 3790 90
3790 3860 3780 3820 110 | Vai phải
3820 3830 3720 3730 110
3730 3740 3650 3660 200 | Phá đường cổ
3660 3705 3640 3695 90
3695 3700 3610 3620 130 | ^Bán lần hai
ngang 3700 Đường cổ
ngang 3400 Mục tiêu tối thiểu
```

## Hai đỉnh, hai đáy

```nen
ten: Hai đỉnh sau một đợt tăng dài (giá vàng giả định): đỉnh 1 khối lượng lớn, giá lùi rồi nằm im; đỉnh 2 gần cùng mức gặp khối lượng bán lớn; giá về đáy giữa hai đỉnh, ngập ngừng, rồi rơi với khối lượng tăng
3400 3460 3390 3450 90
3450 3530 3440 3520 100
3520 3600 3510 3590 110
3590 3680 3580 3670 120
3670 3760 3660 3750 130
3750 3850 3740 3840 150
3840 3900 3830 3880 220 | ^Đỉnh 1
3880 3885 3800 3810 120
3810 3820 3780 3800 70
3800 3830 3785 3820 60
3820 3825 3790 3805 60
3805 3860 3800 3850 90
3850 3895 3845 3870 200 | ^Đỉnh 2
3870 3875 3810 3820 130
3820 3825 3780 3790 110
3790 3800 3775 3785 80
3785 3790 3700 3710 170
3710 3720 3620 3630 200 | _Thủng đáy giữa
ngang 3780 Đáy giữa hai đỉnh
```

## Đỉnh tròn, đáy tròn

```nen
ten: Đáy tròn, bản đối xứng của đỉnh tròn (giá vàng giả định): đà giảm chậm dần, giá đứng yên khi hai bên cân bằng, rồi bên mua lấn dần
3600 3605 3540 3550
3550 3560 3500 3510
3510 3520 3470 3480
3480 3490 3450 3460
3460 3470 3435 3445
3445 3455 3425 3435
3435 3445 3420 3430
3430 3440 3418 3432 | Cân bằng
3432 3445 3422 3440
3440 3455 3432 3450
3450 3470 3445 3465
3465 3490 3460 3485
3485 3520 3480 3515
3515 3560 3510 3555
3555 3610 3550 3605
```

## Tam giác

```nen
ten: Tam giác vuông tăng (giá vàng giả định): cạnh trên nằm ngang ở 3.800, các đáy nâng dần, biên độ và khối lượng thu hẹp; giá phá lên với khối lượng lớn rồi quay về kiểm tra mức phá vỡ
3650 3720 3640 3710 120
3710 3800 3700 3790 130
3790 3795 3660 3670 110
3670 3680 3650 3675 90 | _Đáy 1
3675 3760 3670 3750 90
3750 3798 3740 3790 85
3790 3795 3700 3710 75
3710 3715 3695 3712 65 | _Đáy 2
3712 3790 3710 3785 60
3785 3800 3740 3750 55
3750 3755 3735 3748 45 | _Đáy 3
3748 3800 3745 3795 45
3795 3860 3790 3850 150 | ^Phá lên
3850 3870 3820 3830 90
3830 3835 3798 3825 60 | _Kiểm tra
3825 3900 3820 3890 120
ngang 3800 Cạnh trên nằm ngang
```

## Phá vỡ giả và cách tự vệ

```nen
ten: Cú rũ bỏ (giá vàng giả định): một phiên khối lượng lớn chạy xuống dưới cạnh dưới 3.700 rồi quay ngược ngay trong phiên, đóng cửa gần giá cao nhất; sau đó giá đi theo chiều ngược lại
3760 3800 3750 3790 80
3790 3795 3720 3730 70
3730 3760 3700 3750 60
3750 3798 3745 3785 60
3785 3790 3720 3725 65
3725 3770 3640 3765 240 | Cú rũ bỏ
3765 3810 3760 3805 130
3805 3860 3800 3855 150
3855 3900 3850 3890 140
ngang 3800 Cạnh trên
ngang 3700 Cạnh dưới
```

## Vai đầu vai

```nen
ten: Vai đầu vai đỉnh (giá vàng giả định): ba đỉnh, đỉnh giữa cao nhất; khối lượng cao nhất ở đầu, chỉ tăng nhẹ ở vai phải; mô hình hoàn tất khi giá phá đường cổ với khối lượng tăng
3900 3960 3895 3955 100
3955 4020 3950 4015 110
4015 4080 4010 4075 120
4075 4150 4070 4140 130
4140 4250 4135 4240 160 | ^Vai trái
4240 4245 4200 4210 110
4210 4300 4205 4290 150
4290 4400 4285 4380 190 | ^Đầu
4380 4385 4280 4290 140
4290 4295 4200 4215 120
4215 4270 4205 4260 100
4260 4310 4250 4280 130 | ^Vai phải
4280 4285 4210 4220 110
4220 4225 4140 4150 200 | _Phá đường cổ
ngang 4200 Đường cổ
```

## Cờ và cờ đuôi nheo

```nen
ten: Cờ đuôi nheo (giá vàng giả định): cán cờ gần như thẳng đứng, rồi các thanh hẹp dần như giữa hai đường hội tụ, khối lượng giảm rõ; phá vỡ mạnh với khối lượng tăng, giá chạy tiếp theo xu hướng cũ
3600 3620 3590 3610 80
3610 3690 3605 3685 150
3685 3770 3680 3765 170
3765 3850 3760 3840 190 | ^Cán cờ
3840 3845 3790 3800 100
3800 3835 3795 3830 80
3830 3832 3805 3810 70
3810 3828 3808 3824 60
3824 3826 3812 3816 50
3816 3880 3814 3875 160 | ^Phá vỡ
```

## Hình chữ nhật và các mô hình khác

```nen
ten: Hình chữ nhật (giá vàng giả định): giá đi ngang giữa hai đường nằm ngang 3.650 và 3.700; như tam giác, hướng phá vỡ cho biết hướng đi tiếp
3550 3610 3545 3605
3605 3700 3600 3690
3690 3700 3655 3660
3660 3698 3650 3692
3692 3701 3652 3658
3658 3696 3651 3690
3690 3700 3654 3662
3662 3699 3650 3695
3695 3750 3690 3745 | ^Phá lên
ngang 3700 Cạnh trên
ngang 3650 Cạnh dưới
```

## Ghép với tín hiệu nến

```nen
ten: Ghép mô hình giá với nến (giá vàng giả định): đường cổ 3.700 đã bị phá; giá hồi lên sát đường cổ bằng một nến tăng dài, phiên sau là một nến giảm nhỏ — nhịp hồi hụt hơi. Bán ở đó, dừng lỗ ngay trên đường cổ, mục tiêu là vùng hỗ trợ cũ
3760 3770 3705 3715
3715 3720 3660 3670
3670 3675 3620 3630
3630 3650 3615 3640
3640 3695 3635 3690
3690 3698 3675 3680 | _Bán
ngang 3720 Dừng lỗ
ngang 3700 Đường cổ
ngang 3550 Mục tiêu: hỗ trợ cũ
```
