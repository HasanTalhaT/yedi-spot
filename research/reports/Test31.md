# Yedi 31 • Sert düşüşten sonra alım testi

**Canlıya geçiş kararı olumsuz.** Şok dönüşü birkaç dönemde pozitif görünse de 500 TL ile miktar kuralları eklendiğinde beş dönemde de işlem açamadı. Teyitli tepki aynı kurallarla yalnızca 2024'te beş işlem kapattı ve 2,33 TL kaybetti. Her iki model de yalnızca analiz içindir.

## Sonuçlar

Her dönem 500 TL ile ayrı başladı. Rakamlar TL cinsinden net portföy değişimidir. İlk dört sonuç sütununda kesirli miktara izin verildi. Son sütun Şok dönüşünün yaklaşık miktar filtresi sonrasındaki kapanış sayısıdır.

| Dönem (UTC) | Şok dönüşü | Yüksek maliyet | 1 dk geç giriş | Teyitli tepki (normal) | Filtreli kapanış |
|---|---:|---:|---:|---:|---:|
| 2024 bağımsız geçmiş kontrolü | +5,17 | −38,70 | −20,62 | −11,66 | 0 |
| 2025 Ocak–Eylül geliştirme | +31,12 | +4,14 | +17,59 | −20,75 | 0 |
| 2025 Ekim–Aralık | −1,42 | −4,05 | −4,01 | −10,05 | 0 |
| 2026 Ocak–Nisan | +3,98 | +0,47 | +5,77 | −1,09 | 0 |
| 16 Mayıs 2026 02.29 – 20 Aralık 2026 20.29 | −14,35 | −13,73 | −2,29 | −0,93 | 0 |

2024 normal Şok dönüşü testinde 132 kapanışın 75'i kârlıydı. En yüksek portföy düşüşü %4,91 oldu. Maliyet artınca aynı ölçü %9,11'e çıktı. 2026 son diliminde 18 kapanışın 8'i kârlıydı. Zaman aralıkları kesintisiz tek bir yatırım dönemi değildir. Bitiş zamanı hariçtir.

## Yöntem

- BTC, ETH, SOL, XRP, BNB ve DOGE için TRY cinsinden 9.242.640 bir dakikalık mum kullanıldı. [Binance açık veri arşivinden](https://data.binance.vision/?prefix=data/spot/monthly/klines/) 168 aylık dosyanın SHA-256 özeti denetlendi. Son dilim V29'un Binance piyasa verilerinden geldi. Bu fiyatlar Binance TR hesabında alınabilecek gerçek fiyatları garanti etmez.
- İlk tarama yalnızca 2025 Ocak–Eylül verisinde 144 koşulu karşılaştırdı. Girişten sonraki basit fiyat değişimi ve yaklaşık %0,4 toplam maliyet kullanıldı. Tarama, uygulanabilir bir portföy sonucu değildir. En iyi tarihsel koşulu seçmek aşırı uyum riski taşır. İkinci model ilk modelin sonuçları görüldükten sonra tasarlandı. 2024 her iki kural belirlendikten sonra ayrı kontrol olarak kullanıldı. Daha eski bir dönem olduğu için ileriye dönük kanıt sağlamaz.
- **Şok dönüşü (10)** hacimli kapanışta 15 dakikada en az %4 veya 60 dakikada en az %6 düşüş eşiğinin ilk geçişini arar. Hedef %4, stop %4, zaman sınırı 60 dakika.
- **Teyitli tepki (11)** aynı eşikten sonraki beş dakika içinde önceki tepenin üstünde kapanan ilk pozitif, hacimli mumu bekler. Hedef %2,5, stop %2, zaman sınırı 15 dakika.
- Sinyal mumundan sonraki açılışta kaymalı giriş modellenir. Giriş mumunda hacim yoksa işlem atlanır. Hedefe komisyon eklenir. Mumda hem stop hem hedef varsa stop önceliklidir. Mum içinde tetiklenen stop sonraki hacimli açılıştan, stop altında açılış o açılıştan kaymayla hesaplanır. Fiyat boşluğu zararı büyütebilir. Borsanın sıra önceliği, kısmi dolum, kesinti ve anlık derinlik modellenmez.
- En fazla iki pozisyon, saatte altı giriş, işlem başına tahmini %0,5 risk, günlük %2 kilit ve art arda iki zararda 60 dakika mola uygulanır. Günlük limit kesin kayıp üst sınırı değildir. Gerçek emirlerin ek sinyal onayları bu araştırmada uygulanmadı.
- Normal testte yön başına komisyon %0,15 ve kayma %0,05. Stres testinde %0,30 ve %0,15. Gecikme testinde normal maliyet ve bir dakika ek gecikme kullanıldı.
- **steps** normal maliyete miktar uygunluğu kontrolü ekler. BTC, ETH, SOL, XRP, BNB ve DOGE adımları sırasıyla 0,00001 / 0,0001 / 0,001 / 0,1 / 0,001 / 1 birimdir. Miktar adımına yuvarlama ve alış komisyonunun coinden kesilmesi varsayımıyla en az %98 satılabilme ve stop seviyesinde en az 10 TL koşulu aranır. Bugünkü adımlar geçmişe de uygulandı. Kalan küçük miktarlar portföy değerine dahildir. Bu yaklaşık test tarihsel emir kurallarını veya gerçek satış gelirini birebir üretmez. Dönem başına engellenen giriş sayısı CSV'de skipped sütunundadır.

## Doğrulama

51 Rust testi geçti. Linux üzerinde altı piyasanın canlı verisiyle portföy ekranı ve miktar seçeneği kontrol edildi. Windows x64 için çapraz derlendi. Windows'ta ve gerçek hesapta denenmedi. Yeni emir gönderilmedi.

Kaynak paketinde bulunan betikler yalnızca araştırmayı yeniden üretmek içindir. Windows uygulaması Python gerektirmez. Linux üzerinde boş bir çalışma dizinine kaynakları çıkarıp Python 3, curl, unzip ve Rust ile aşağıdaki komutları çalıştırın. Ham piyasa verileri pakette yoktur. Kaynak arşivleri sonradan güncellenebilir.

```sh
python3 fetch31.py 2024 2025 2026
python3 legacy31.py
sha256sum -c archive31.sha256
sha256sum -c data.sha256
cargo test --locked
cargo run --locked -- --study31 > tekrar.csv
diff study31.csv tekrar.csv
```
