# Hình minh hoạ cho: price-action

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## K03 · Khung 4 bước đọc biểu đồ: Bối cảnh trước, tín hiệu sau

```nen
ten: Đọc theo thứ tự — bối cảnh (xu hướng tăng) → vùng giá (đỉnh cũ) → tín hiệu (thanh tăng đóng gần đỉnh) → kế hoạch lệnh
100 103 99.5 102.6
102.6 106 102.2 105.6
105.6 109 105.2 108.6
108.6 108.9 106.4 106.8
106.8 107.2 104.8 105.2
105.2 107.6 104.4 107.4 | _Tín hiệu
107.4 109.5 107.2 109.2
vung 104.6 106 Vùng giá
ngang 107.7 Vào lệnh
ngang 104.2 Dừng lỗ
```

## K02 · Năm nguyên lý nền tảng khi đọc biểu đồ giá

```nen
ten: Xu hướng và đi ngang luân phiên nhau (giá vàng giả định). Ở khung nhỏ hơn, mỗi đoạn lại chứa những xu hướng và vùng đi ngang nhỏ hơn
pha 1-6 Xu hướng
pha 7-13 Đi ngang
pha 14-19 Xu hướng
pha 20-26 Đi ngang
3500 3560 3495 3555
3555 3610 3540 3600
3600 3670 3595 3665
3665 3700 3640 3650
3650 3730 3645 3725
3725 3790 3720 3785
3785 3800 3740 3750
3750 3790 3735 3780
3780 3800 3745 3755
3755 3785 3735 3775
3775 3800 3740 3760
3760 3790 3738 3780
3780 3805 3760 3800
3800 3860 3795 3855
3855 3910 3850 3905
3905 3930 3880 3890
3890 3960 3885 3955
3955 4010 3950 4005
4005 4060 4000 4055
4055 4070 4010 4020
4020 4060 4005 4050
4050 4070 4015 4025
4025 4065 4010 4055
4055 4070 4020 4030
4030 4060 4012 4050
4050 4068 4025 4035
```

## K04 · Chọn khung thời gian và kiểu giao dịch quyết định trực tiếp xác suất sống sót

```nen
ten: Hai setup chính (giá vàng giả định): trong xu hướng, mua ở nhịp điều chỉnh; trong vùng đi ngang, mua gần cạnh dưới, bán gần cạnh trên
pha 1-11 Xu hướng: mua ở nhịp điều chỉnh
pha 12-22 Đi ngang: mua dưới, bán trên
3600 3660 3595 3655
3655 3720 3650 3715
3715 3770 3710 3765
3765 3775 3725 3730
3730 3740 3700 3710
3710 3750 3700 3745 | _Mua
3745 3810 3740 3805
3805 3870 3800 3865
3865 3900 3860 3895
3895 3905 3860 3870
3870 3880 3845 3850
3850 3890 3840 3885
3885 3905 3870 3875
3875 3880 3842 3848
3848 3880 3840 3876 | _Mua
3876 3905 3870 3900
3900 3910 3880 3885 | _Bán
3885 3890 3850 3855
3855 3870 3842 3865 | _Mua
3865 3900 3860 3895
3895 3908 3880 3884 | _Bán
3884 3890 3855 3860
ngang 3910 Cạnh trên
ngang 3840 Cạnh dưới
```

## K05 · Price Action thuần có 4 điểm mù cố hữu — cần ghép bổ sung

```nen
ten: Cùng một vùng đi ngang sau đợt tăng (giá vàng giả định) — nếu giá thoát lên, vùng đó hoá ra là tích luỹ

3600 3660 3595 3655
3655 3720 3650 3715
3715 3780 3710 3775
3775 3800 3750 3760
3760 3795 3745 3790
3790 3805 3755 3765
3765 3800 3750 3785
3785 3804 3752 3760
3760 3798 3748 3790
3790 3850 3785 3845 | ^Thoát lên
vung 3745 3805 Đi ngang @4-9
```

```nen
ten: … nếu giá thoát xuống, vùng đó hoá ra là phân phối. Chỉ nhìn giá thì chưa biết trước là bên nào

3600 3660 3595 3655
3655 3720 3650 3715
3715 3780 3710 3775
3775 3800 3750 3760
3760 3795 3745 3790
3790 3805 3755 3765
3765 3800 3750 3785
3785 3804 3752 3760
3760 3798 3748 3790
3790 3795 3730 3735 | _Thoát xuống
vung 3745 3805 Đi ngang @4-9
```
