# Hình minh hoạ cho: bieu-do-nen-nhat

Chỉ dùng trên trang web; không thuộc kho tri thức. Mỗi mục "## …" trùng tên một mục trong bài, hình được chèn vào cuối mục đó. Cách viết khối nến: xem `src/nen.rs`.

## Cấu tạo một cây nến

```nen
ten: Nến tăng — đóng cửa cao hơn mở cửa
giai-phau
100 108 97 105
```

```nen
ten: Nến giảm — đóng cửa thấp hơn mở cửa
giai-phau
105 108 97 100
```

## Đọc thân nến: ai thắng, thắng mạnh hay yếu

```nen
ten: Thân tăng dài — bên mua áp đảo
100 112 99 111
```

```nen
ten: Thân giảm dài — bên bán áp đảo
111 112 99 100
```

```nen
ten: Marubozu tăng — không có bóng
100 112 100 112
```

```nen
ten: Thân ngắn — hai bên giằng co
105 109 101 106
```

## Đọc bóng nến: giá đã bị từ chối ở đâu

```nen
ten: Bóng trên dài — bị bán xuống từ đỉnh
100 110 99 102
```

```nen
ten: Bóng dưới dài — được mua lên từ đáy
100 102 90 101
```

```nen
ten: Con quay — thân nhỏ, hai bóng dài
100 106 94 101
```

```nen
ten: Doji — giá mở bằng giá đóng
100 106 94 100
```

```nen
ten: Doji chuồn chuồn — bóng dưới dài
100 100 92 100
```

```nen
ten: Doji bia mộ — bóng trên dài
100 108 100 100
```

## Đọc nến trong bối cảnh

```nen
ten: Bóng dưới dài sau đà giảm, chạm hỗ trợ — có ý nghĩa
120 121 114 115
115 116 110 111
111 112 106 107
107 109 100 108 | Bóng dưới dài
ngang 100 Hỗ trợ
```

```nen
ten: Cùng hình dạng nhưng giữa vùng đi ngang chồng chéo — chỉ là đi ngang
108 111 104 106
106 110 103 109
109 111 104 105
105 110 101 108 | Bóng dưới dài
```

## Câu 1: Đọc một cây nến

```nen
ten: Mở 100, cao 102, thấp 88, đóng 101 (số giả định)
100 102 88 101
```

## Câu 2: Điều cây nến không cho biết

```nen
ten: Phiên A và phiên B: cùng mở 100, cao nhất 108, thấp nhất 97, đóng 105
100 108 97 105 | A
-
100 108 97 105 | B
```

## Câu 3: Doji giữa vùng đi ngang

```nen
ten: Một doji giữa vùng đi ngang (giá vàng giả định)
3930 3955 3905 3945
3945 3958 3910 3915
3915 3950 3902 3940
3940 3957 3912 3920
3920 3950 3905 3935
3935 3958 3910 3918
3925 3948 3905 3925 | ^Doji
3925 3955 3908 3945
ngang 3960 Cạnh trên
ngang 3900 Cạnh dưới
```

## Câu 4: Cùng một cây nến, hai vị trí

```nen
ten: (a) Nến giảm dài ngay sau một đợt tăng dài
3600 3650 3595 3645
3645 3700 3640 3695
3695 3750 3690 3745
3745 3800 3740 3795
3795 3805 3690 3700 | a
```

```nen
ten: (b) Nến giảm dài ngay sau một đợt giảm dài
3800 3810 3750 3760
3760 3770 3710 3720
3720 3730 3670 3680
3680 3690 3630 3640
3640 3645 3530 3540 | b
```

## Giá mở cửa và giá đóng cửa: hai mốc tâm lý của phiên

```nen
ten: Giá đóng cửa là mốc xác nhận (Bitcoin, giả định): nến A vượt 100.000 trong phiên nhưng đóng cửa dưới — chưa xác nhận; nến B đóng cửa trên 100.000 — lần vượt được xác nhận
96000 98500 95800 98200
98200 101200 97800 99400 | ^A
99400 99800 98200 98600
98600 99300 97900 99100
99100 99900 98800 99700
99700 100900 99600 100700 | ^B
ngang 100000 Kháng cự
```

## Câu 5: Vượt trong phiên hay vượt khi đóng cửa?

```nen
ten: Giá vàng (giả định): phiên 1 lên tới 4.030 nhưng đóng cửa 3.990; vài phiên sau, phiên 2 đóng cửa 4.020
3950 3980 3940 3975
3975 4030 3970 3990 | ^1
3990 3995 3955 3960
3960 3985 3950 3980
3980 4025 3975 4020 | ^2
ngang 4000 Kháng cự
```
