# Yedi 26 | VWAP stratejileri

İki yeni araştırma stratejisi de uzun dönemde kaybetti. İz süren çıkış, geniş VWAP’a kıyasla azami düşüşü %5,02’den %3,87’ye indirdi. Ancak net zarar 1,71 TL’den 9,05 TL’ye çıktı. Yeni modlar canlı emir gönderemez. Önceki üç canlı modun normal ve yüksek maliyet kontrolleri korundu.

## 500 TL ortak bütçenin net değişimi

| Strateji | Uzun dönem | Temmuz–ağustos | Haziran–temmuz |
|---|---:|---:|---:|
| VWAP dönüşü | −3,00 TL | +0,19 TL | İşlem yok |
| VWAP geniş | −1,71 TL | +3,52 TL | İşlem yok |
| VWAP teyitli | −14,24 TL | −1,29 TL | İşlem yok |
| VWAP iz süren | −9,05 TL | −0,54 TL | İşlem yok |

Uzun dönemde teyitli strateji 28, iz süren 43 işlem kapattı. Yüksek maliyet senaryosunda sırasıyla 24,60 ve 22,40 TL kaybettiler. Temmuz–ağustos döneminde yalnızca 6 ve 8 kapanış vardı. Haziran–temmuz aralığında hiçbir strateji giriş üretmediği için bu bölümde performans doğrulanamadı.

## Kurallar

- Teyitli sürüm standart VWAP dönüş koşullarına önceki 20 mumdan en az 16'sında hacim, pozitif mum ve mum aralığının üst %35 bölümünde kapanış şartlarını ekler. Aşırı hareketi eler. Hedef %1,2, stop %1,1 ve stop limiti %1,6. 120 dakika sonunda ilk hacimli açılıştan kaymalı çıkış denenir.
- İz süren sürüm geniş VWAP’ın %4 hedefini, %2,5 stopunu ve %3 stop limitini korur. Girişten itibaren en yüksek kapanış %1,6 yukarıya ulaştıktan sonra bu tepeden %0,85 gerileme görülürse sonraki hacimli mumun açılışında kaymalı çıkış denenir. Bu kural borsaya iletilmiş takip emri değildir.

## Deney

Binance açık TRY verileriyle BTC, ETH, SOL, XRP, BNB ve DOGE için toplam 1.530.000 bir dakikalık mum kullanıldı. UTC zamanları başlangıç dahil, bitiş hariçtir.

- known • 28 Ağustos 2026 06.29 – 20 Aralık 2026 20.29. Önceden incelenmiş veri.
- unseen • 28 Temmuz 2026 00.29 – 28 Ağustos 2026 06.29. Teyitli strateji ilk kez burada sınandı. İz süren kural bu sonuçlar görüldükten sonra eklendi.
- holdout • 26 Haziran 2026 18.29 – 28 Temmuz 2026 00.29. İki yeni kural belirlendikten sonra karşılaştırma için kullanılmış daha eski veri.

Her dönem ayrı başlatıldı. Üç bölüm ileriye dönük test değildir. Yön başına %0,15 komisyon ve %0,05 kayma, stres senaryosunda %0,30 ve %0,15 kullanıldı. Sinyal sonrasında takip eden açılış, stop önceliği, iki eşzamanlı pozisyon, risk bazlı miktar ve günlük koruma modellendi. Açık işlem son kapanışta tahmini maliyetle değerlenir. Emir defteri, kısmi dolum, borsa miktar adımları ve canlı üç günlük ek filtreler bu karşılaştırmada yoktur. Getiri garantisi yoktur.

Kaynak ve veri ZIP dosyalarını aynı dizine çıkarın. Linux'ta Rust 1.90 ile tekrarlama komutları aşağıdadır. CSV mod numaraları tablodaki sırayla 3, 4, 7 ve 8’dir.

```sh
sha256sum -c data.sha256
cargo test --locked
cargo run --release --locked -- --portfolio --v26 > replay.csv
cmp replay.csv final26.csv
```
