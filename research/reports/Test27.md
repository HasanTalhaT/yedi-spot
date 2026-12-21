# Yedi 27 | Sinyaller neden eleniyor?

**500 TL ile yapılan karşılaştırmada dört strateji de ayrı dönemde kaybetti.** Yeni Çift zaman stratejisi daha az işlem açtı. Altı kapanışın tamamı zararlıydı. Strateji yalnızca analizde kullanılabilir. Önceki üç canlı modun risk eşikleri korunmuştur.

## Birleşik stratejinin sinyal sayıları

| Ölçüm | Önceki dönem | Ayrı dönem |
|---|---:|---:|
| İncelenen piyasa ve dakika sayısı | 1.529.280 | 359.280 |
| İlk engel bir saatlik aralığın %1,4 altında kalması | 1.346.828 | 311.727 |
| İlk engel zayıf trend | 141.529 | 36.883 |
| Ham sinyal | 1.830 | 456 |
| Üç günlük normal testi geçen sinyal | 11 | 6 |
| Hem normal hem stres testini geçen sinyal | 0 | 1 |

Ham sinyal için 120, geçmiş test için 4.440 kapanmış mum gerekir. Yeterli geçmişi olmayan sinyaller son iki satıra dahil edilmez. Bu yüzden ham sinyaller ile normal testi geçenler arasındaki fark yalnızca test başarısızlıklarını göstermez. Test anında sadece o zamana kadar kapanmış mumlar kullanılır. Son satır emir sayısı değildir. Hesap, açık pozisyon, güncel emir defteri, ağ ve ikinci fiyat kontrolleri bu sayımın dışındadır.

## Ayrı dönemde portföy performansı

| Strateji | Net TL | Stres TL | Bir dakika gecikme TL | Azami düşüş | Kârlı / kapanan |
|---|---:|---:|---:|---:|---:|
| 3 VWAP dönüşü | −15,59 | −19,31 | −15,38 | %3,12 | 5 / 18 |
| 4 VWAP geniş | −17,17 | −24,69 | −22,15 | %4,20 | 3 / 16 |
| 8 VWAP iz süren | −19,84 | −23,64 | −23,38 | %4,45 | 7 / 19 |
| 9 Çift zaman | −3,73 | −6,06 | −3,54 | %0,79 | 0 / 6 |

Önceki dönemde aynı sırayla −2,80 TL, +1,82 TL, −9,58 TL ve −13,04 TL ölçüldü. VWAP geniş her iki dönemin sonunda bir açık pozisyon taşıdı. Net sonuçlara son kapanıştaki tahmini tasfiye değeri dahildir. Nakit tutmanın nominal sonucu 0 TL kabul edildi.

**Çift zaman** beş dakikalık mumda açılışın en az %1,2 altına düşüş, önceki on iki beş dakikalık mumun ortalamasının en az iki katı hacim ve dipten mum aralığının en az %45'inin geri alınmasını ister. Ardından ilk iki dakika içinde hacimli ve pozitif kapanışın önceki bir dakikalık tepeyi aşması gerekir. Dipten %1,6 üzerinde giriş yapılmaz. Bu ayrı dönemde yedi sinyal üretildi. Pozisyon kurallarından sonra altı işlem kapandı.

## Veri ve yöntem

- Binance TRY piyasaları BTC, ETH, SOL, XRP, BNB ve DOGE. Her biri 315.000 dakika. Toplam 1.890.000 kapalı mum. Mum zamanlarının sürekliliği doğrulandı.
- UTC olarak ayrı dönem 16 Mayıs 2026 02.29 – 26 Haziran 2026 18.29, önceki dönem 26 Haziran 2026 18.29 – 20 Aralık 2026 20.29. Bitişler hariçtir. Ayrı veri daha eskidir ve ileriye dönük canlı performansı göstermez.
- Altı piyasaya eşit bölünen 500 TL, risk bazlı miktar azaltma, en fazla iki eşzamanlı pozisyon, iki zarar sonrası mola ve günlük risk kontrolleri kullanıldı. Normal senaryo yön başına %0,15 komisyon ve %0,05 kayma, stres senaryosu %0,30 ve %0,15 varsayar. Sinyal sonrası takip eden hacimli açılışta giriş modellenir. İlk açılış hacimsizse giriş atlanır. Limit hedefi kendi fiyatından dolar. Aynı dakikada iki eşiğe de ulaşılırsa stop önceliklidir. Stop limiti atlanırsa pozisyon açık kalabilir.
- Analiz stratejilerinin portföy tablosu canlı giriş testlerini içermez. Gerçek emir sırası, miktar adımları, derinlik, olası kısmi gerçekleşmeler ve borsa reddi modellenmedi. Hiçbir gerçek emir gönderilmedi.

## Yeniden üretme

Kaynak ve veri paketlerini aynı dizine açın. Rust 1.90 ile Linux üzerinde çalıştırın.

```sh
sha256sum -c data.sha256
cargo test --locked
cp reasons27.csv original.csv
cargo run --release --locked -- --audit > replay.csv
cmp report27.csv replay.csv
cmp original.csv reasons27.csv
```

report27.csv her portföy senaryosunu içerir. reasons27.csv her piyasa ve mod için ilk engelleri listeler. Dakika, sinyal ve test toplamı her neden satırında tekrarlanır. Yalnızca rejected sütununu nedenlere göre toplayın. normal_ok ve stress_ok yalnızca canlı işlem destekleyen ilk üç modda hesaplanır. fresh ayrı dönemi, old önceki dönemi belirtir.
