# Hình minh hoạ cho: ket-hop-price-action-voi-phuong-phap-khac

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Ví dụ: một nhịp cấp 2 của giá vàng

```nen
ten: Xu thế cấp 1 tăng 3.400 → 3.900, nhịp cấp 2 về 3.700, tái tích luỹ 3.700–3.780 (cú rũ 3.690), rồi vượt đỉnh cũ 3.900
3400 3480 3390 3470
3470 3580 3460 3570
3570 3690 3560 3680
3680 3800 3670 3790
3790 3900 3780 3880
3880 3890 3800 3810
3810 3820 3730 3740
3740 3760 3700 3720
3720 3780 3715 3770
3770 3778 3710 3725
3725 3775 3712 3765
3765 3770 3705 3712
3712 3720 3690 3708 | Cú rũ
3708 3800 3705 3795 | Dấu hiệu mạnh
3795 3800 3770 3778
3778 3860 3775 3855
3855 3940 3850 3935 | Cấp 1 chạy tiếp
ngang 3900 Đỉnh cũ
vung 3700 3780 Tái tích luỹ @8-13
```
