# Yedi 28 | Sinyal sonrası fiyat hareketi

**Sonuç** — 10 strateji, 4 bekleme süresi ve 2 dönemin oluşturduğu 80 karşılaştırmanın tamamında, altı piyasadan toplanan ölçümlerin ortalama net getirisi ekside kaldı. Bu sürümde gerçek emir kuralları değiştirilmedi.

### Birleşik strateji

Her satır sinyalleri eşit ağırlıklandırır. Sayılar yüzde cinsindendir. Sütunlar farklı ölçüm gruplarına ait olabilir.

| Dönem | Dakika | Pozitif / ölçülen | Ortalama brüt | Ortalama net | Maliyet stresi |
|---|---:|---:|---:|---:|---:|
| İlk | 1 | 10 / 456 | +0,009 | −0,390 | −0,888 |
| İlk | 5 | 41 / 450 | +0,004 | −0,396 | −0,893 |
| İlk | 15 | 87 / 451 | +0,027 | −0,372 | −0,870 |
| İlk | 60 | 98 / 445 | −0,135 | −0,534 | −1,031 |
| Son | 1 | 54 / 1.804 | +0,002 | −0,398 | −0,895 |
| Son | 5 | 240 / 1.775 | +0,006 | −0,394 | −0,891 |
| Son | 15 | 391 / 1.764 | +0,024 | −0,376 | −0,873 |
| Son | 60 | 515 / 1.745 | +0,008 | −0,391 | −0,889 |

### Yöntem

- Binance TRY piyasaları BTC, ETH, SOL, XRP, BNB ve DOGE için 1.890.000 kapalı bir dakikalık mum. UTC olarak ilk dönem 16 Mayıs 2026 02.29 – 26 Haziran 2026 18.29, son dönem 26 Haziran 2026 18.29 – 20 Aralık 2026 20.29. Bitişler hariçtir. Bu veri önceki sürümde kullanılmıştır. İleriye dönük bağımsız doğrulama sayılmaz.
- Geçmişte bir sinyal kapanıştan sonra bir sonraki mumun açılışından girilir. Çıkış için sinyalden sonraki 1., 5., 15. veya 60. mumun kapanışı alınır. Açılış ya da çıkış mumu hacimsizse ölçüm eksiktir. Dönem sonundan taşan süreler hesaba katılmaz. Eski emir defteri ve spread modellenmez.
- Canlı analizde gözlenen satış kotasyonu girişe, sonraki alış kotasyonu çıkışa temel olur. Alış ve satış farkı böylece ölçüme dahildir. İki fiyat da en çok 2,5 saniyelik olmalıdır. Vade geldikten sonra 10 saniye içinde uygun kotasyon görülmezse ölçüm eksik kalır. Emir sırası, miktarı ve derinliği modellenmez.
- Normalde her yön için komisyon %0,15 ve kayma %0,05 kabul edilir. Stres senaryosunda %0,30 ve %0,15 kullanılır. Net çarpan, çıkış / giriş × (1 − kayma) / (1 + kayma) × (1 − komisyon)² şeklindedir. Başabaş için normalde +%0,401 ve streste +%0,905 gerekir. Gerçek hesap tarifesi farklı olabilir.
- Sinyaller çakışabilir. Aynı giriş kuralını kullanan VWAP dönüşü, geniş ve iz süren modlar sabit vadelerde aynı sonucu verir. Pozisyon büyüklüğü, portföy sınırları ve çıkış kuralları devre dışıdır. Bu tablodan hesap getirisi veya gelecekteki kâr çıkarılamaz.

### Yeniden üretim

Yedi 27 veri paketindeki data klasörünü Yedi 28 kaynak dizinine çıkarın. Linux ve Rust 1.90 ile çalıştırın.

```sh
sha256sum -c data.sha256
cargo test --locked
cargo run --release --locked -- --forward > replay.csv
cmp replay.csv final28.csv
```

final28.csv parite bazlı, overview28.csv ölçüm sayısına göre ağırlıklı toplu tablodur. early ilk ve late son dönemdir. Mod sırası 0 Birleşik, 1 Mikro trend, 2 Momentum, 3 VWAP dönüşü, 4 VWAP geniş, 5 Trend ivmesi, 6 Panik dönüşü, 7 VWAP teyitli, 8 VWAP iz süren, 9 Çift zaman.

Windows x64 için çapraz derlendi. Linux’ta canlı WebSocket ve arayüz kontrol edildi. Gözlem sırasında canlı ölçüme uygun yeni sinyal oluşmadı. Zamanlama, eksik veri ve kayıt kurtarma otomatik testlerle kontrol edildi. Windows üzerinde veya gerçek emirle deneme yapılmadı.
