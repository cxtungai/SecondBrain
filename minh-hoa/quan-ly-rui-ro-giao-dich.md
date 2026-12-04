# Hình minh hoạ cho: quan-ly-rui-ro-giao-dich

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Ví dụ áp dụng

```nen
ten: Ví dụ trong bài (Bitcoin, giả định): mua 100.000, dừng lỗ 96.000 — rủi ro 4.000 USD mỗi Bitcoin. Tài khoản 50.000 USD, rủi ro tối đa 2% là 1.000 USD, nên mua tối đa 0,25 Bitcoin
97000 99500 96800 99200
99200 101500 99000 101000
101000 101300 98500 98800
98800 99000 96500 97000
97000 99800 96200 99500
99500 101200 99400 101000 | ^Vào lệnh
ngang 100000 Giá mua
ngang 96000 Dừng lỗ
```

## Câu 1: Tính khối lượng lệnh

```nen
ten: Mua vàng ở 4.000, dừng lỗ 3.970 (giả định)
3960 3990 3955 3985
3985 4010 3975 3980
3980 3990 3972 3988
3988 4005 3980 4000
ngang 4000 Giá mua
ngang 3970 Dừng lỗ
```

## Câu 4: Kéo dừng lỗ để mua được nhiều hơn

```nen
ten: Cùng một lệnh mua vàng ở 4.000, hai mức dừng lỗ: 3.970 và 3.990. Xem giá đi sau đó (giả định)
3988 4005 3980 4000
4000 4012 3992 3995
3995 3998 3984 3990
3990 4020 3986 4015
4015 4045 4010 4040
4040 4070 4035 4065
ngang 4000 Giá mua
ngang 3990 Dừng lỗ kéo sát
ngang 3970 Dừng lỗ ban đầu
```
