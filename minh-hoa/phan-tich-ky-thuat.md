# Hình minh hoạ cho: phan-tich-ky-thuat

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Đọc biểu đồ là đọc tâm lý đám đông

```nen
ten: Ví dụ trong bài (Bitcoin, giả định): kỳ vọng giá còn lên rất xa khiến người ta mua mỗi khi giá giảm — nhịp giảm ngắn dần, đáy sau cao hơn đáy trước; khi số đông bắt đầu nghi ngờ, họ thôi mua và bán ra, giá giảm mạnh dù tài sản chưa có gì thay đổi
pha 1-12 Kỳ vọng cao: mua mỗi nhịp giảm
pha 13-17 Nghi ngờ: thôi mua, bán ra
90000 92000 89500 91500
91500 92500 88000 88500
88500 89000 86000 87000 | _Đáy 1
87000 91000 86800 90500
90500 93500 90000 93000
93000 93500 89500 90000
90000 90500 88500 89500 | _Đáy 2
89500 94000 89200 93500
93500 96000 93000 95500
95500 96000 93000 93500
93500 94000 92000 93000 | _Đáy 3
93000 97000 92800 96500
96500 97000 91000 91500
91500 92000 86000 86500
86500 87500 82000 83000
83000 84000 78000 79000
79000 80500 76000 77000
```

## Ví dụ

```nen
ten: Ví dụ trong bài (giá vàng giả định): đỉnh sau cao hơn đỉnh trước — bên mua còn sẵn sàng trả giá cao hơn; giá lùi về vùng người mua từng ra tay; cây nến gần nhất đóng cửa gần đỉnh — bên mua đang thắng
3780 3840 3775 3835
3835 3900 3830 3895
3895 3910 3860 3870 | ^Đỉnh trước
3870 3880 3830 3840
3840 3845 3820 3838
3838 3900 3835 3895
3895 3960 3890 3955
3955 4040 3950 4030 | ^Đỉnh sau cao hơn
4030 4035 3980 3990
3990 3995 3920 3930
3930 4005 3912 4000 | Nến gần nhất
ngang 3910 Vùng người mua từng ra tay
```

## Câu 3: Tin tốt mà giá giảm

```nen
ten: Giá vàng tăng dần trong lúc số đông chờ một tin tốt; tin ra đúng như kỳ vọng nhưng giá quay đầu giảm (giả định)
3800 3830 3795 3825
3825 3860 3820 3855
3855 3890 3850 3885
3885 3920 3880 3915
3915 3950 3910 3945
3945 3990 3900 3910 | ^Tin ra
3910 3915 3850 3860
3860 3870 3810 3820
```
