# Yedi 20 • Strateji karşılaştırması

**Karar** — Akış ve Dalga yalnızca araştırma için çalışır. Altı stratejinin de her iki dönemde standart maliyetlerle getirisi negatif. Beş dakikalık verilerle saniyelik scalping performansı ölçülemez.

## Kesintisiz portföy deneyi

Binance herkese açık TRY mumları, UTC. İlk 1.000 mum göstergeler için ayrıldı. ETH, SOL, XRP, BNB ve DOGE için 500 TL ortak bütçe, piyasa başına 100 TL ve aynı anda en fazla iki pozisyon kullanıldı. Her strateji kendi başına çalıştı. Canlı seçicinin 30 günlük onayı ve günlük zarar kilidi bu karşılaştırmaya uygulanmadı. Bu nedenle tabloda botun gerçek hesap getirisi gösterilmiyor.

| Strateji | 1 Ocak – 30 Kasım 2026 | Kapanış | 1 Temmuz – 27 Aralık 2025 | Kapanış |
|---|---:|---:|---:|---:|
| Akış | −%3,84 | 67 | −%2,67 | 44 |
| Dalga | −%23,54 | 322 | −%6,14 | 149 |
| Hacimli kırılım | −%33,96 | 659 | −%14,68 | 229 |
| Trend dönüşü | −%35,32 | 474 | −%17,75 | 252 |
| 4 saatlik kanal | −%36,27 | 708 | −%16,84 | 236 |
| RSI dönüşü | −%36,92 | 616 | −%19,10 | 281 |

Akış saatlik kapanışta 12 ve 72 saatlik ortalamaları, 24 saatlik yükselişi ve son iki saatteki geri çekilmeden toparlanmayı izler. Dalga yüksek hacimli sert düşüşten sonra RSI'ın 33 üzerine çıkmasını ve önceki mumun en yüksek fiyatının aşılmasını bekler. Her iki kural belirlendikten sonra ayrı bir geçmiş dönem olan 2025 üzerinde de çalıştırıldı.

Standart modelde her yönde %0,15 komisyon ve %0,05 kayma varsayımı kullanıldı. Akış 2026 döneminde 18,02 TL komisyonla 480,80 TL'ye indi. En büyük düşüş %7,02 oldu. 2025 döneminde komisyon 12,22 TL, düşüş %5,88 oldu. Daha az işlem maliyeti düşürdü. Piyasada geçirilen sürenin de değişmesi nedeniyle sonuçtan tek başına tahmin başarısı çıkarılamaz.

| Akış senaryosu | 2026 | 2025 |
|---|---:|---:|
| Her yönde %0,30 komisyon ve %0,15 kayma | −%6,60 | −%7,32 |
| Standart maliyetlerle ek 5 dakika gecikme | −%2,21 | −%3,53 |

## Otomatik karar ve doğrulama

2026 verisinde çakışmayan 11 ayrı 30 günlük pencerede ilk 20 gün aday seçimi, son 10 gün doğrulama için ayrıldı. Canlı seçici hiçbir pencerede alıma izin vermedi. Akış'ın son 10 günlük sonucu 2, Dalga'nınki 4 pencerede pozitifti. Akış ilk 20 gün içinde en fazla 8 işlem kapattı. Bu sayı otomatik seçimdeki 20 kapanış alt sınırının altında kalıyor. Araştırma kuralları iyi bir test sonucu alsalar bile ayrıca kod düzeyinde emir seçiminden çıkarıldı.

6.660 sinyal karşılaştırmasında geçmiş pencereyle ve tam seriyle aynı kararlar elde edildi. Bu kontrol tüm olası veri sızıntılarını dışlamaz. Mumlar emir defterini, gerçek FOK dolumunu, mum içi fiyat sırasını ve bağlantı gecikmesini göstermez. Binance TR gerçekleşmeleri ve geçmiş piyasa kuralları farklı olabilir. Kâr garantisi yoktur.

Arşivdeki manifest dosyaları kaynak, zaman aralığı ve dosya özetlerini içerir. Tekrarlama adımları Derleme20.txt içinde. compare20.json kesintisiz deneyi, results20.json dönem bazlı seçimi içerir.
