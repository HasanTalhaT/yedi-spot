# Yedi 29 | Maliyet ve izleme kontrolü

**Sonuç** — 10 strateji, 4 ölçüm süresi ve 2 tarih aralığındaki 80 karşılaştırmada, komisyon ile kayma ayrı ayrı yön başına %0,05 olduğunda hiçbir ortalama net sonuç pozitif değildi. Daha düşük komisyon varsayımı tek başına kalıcı kârlılık sağlamadı. Bu sürümde strateji sinyalleri ve geçmiş test eşikleri korunmuştur.

## Maliyet duyarlılığı

Her satırda aynı brüt fiyat değişimleri kullanıldı. Her paritenin ağırlığını ölçüm sayısı belirledi. Maliyet değişince emir dolumları ve yeni pozisyonlar tekrar modellenmedi.

| Yön başına ücret | Yön başına kayma | Pozitif ortalama / 80 | En yüksek ortalama net |
|---|---|---:|---:|
| %0 | %0 | 43 | +%0,183 |
| %0 | %0,05 | 2 | +%0,083 |
| %0,05 | %0,05 | 0 | −%0,017 |
| %0,10 | %0,05 | 0 | −%0,117 |
| %0,15 | %0,05 | 0 | −%0,217 |
| %0,30 | %0,15 | 0 | −%0,716 |

En yüksek ortalama ilk dönemde Çift zaman stratejisinin 15 dakikalık yalnızca 7 ölçümünden geldi. Son dönemde Birleşik stratejinin 1.764 adet 15 dakikalık ölçümünde brüt +%0,024, standart maliyet sonrası −%0,376, %0,05 ücret ve %0,05 kaymayla −%0,176 bulundu.

İlk dönem 16 Mayıs 2026 02.29 – 26 Haziran 2026 18.29, son dönem 26 Haziran 2026 18.29 – 20 Aralık 2026 20.29 UTC. Bitiş anları hariçtir. Altı TRY piyasasında 1.890.000 kapalı dakika mumu kullanıldı. Önceki veri seti üzerinde yapılan geriye dönük karşılaştırmadır. Sinyaller örtüşebilir. Ham sinyallerden sonraki fiyat hareketi ölçülür. Stop, hedef, portföy sınırları ve gerçek emirler bu tabloda yer almaz.

## Doğrulama

- 41 otomatik test geçti. İlk emir sorgusunun ve bakiye sorgusunun birlikte başarısız olduğu bir testte diğer pozisyonun kapanışı kaydedildi. İstek sınırı, eski bakiye ve kapanış teyidinden önceki defter için kontroller çalıştırıldı.
- Arayüz çizilmeden çalışan ölçüm işçisi kontrollü fiyatla bekleyen ölçümü tamamladı ve diske kaydetti. Linux arayüzünde canlı piyasa bağlantısı ve maliyet kaydırıcısı kontrol edildi. Gerçek API hesabına bağlanılmadı ve emir gönderilmedi.
- Linux araştırma çalıştırmasındaki 480 satır Yedi 28 ile birebir eşleşti. Sonraki değişiklikler emir defteri zaman kontrolü ve geçmiş indirme uyarısıyla sınırlıydı. Windows x64 için çapraz derleme yapıldı. Windows'ta çalıştırma denenmedi.
- cost29.csv içinde early ilk, late son dönemdir. bp baz puan olup 5 bp yüzde 0,05 demektir. Strateji numaraları ve veri yöntemi Test28.md içindedir. Kaynak paketinde final29.csv parite ayrıntılarını içerir.

## Tekrarlama

Yedi 27 veri paketindeki data dizinini kaynak kodunun yanına çıkarın. Linux ve Rust 1.90 ile aşağıdaki komutları çalıştırın. Son komut isteğe bağlı rapor üretimidir. Windows uygulaması Python gerektirmez.

```sh
sha256sum -c data.sha256
cargo test --locked
cargo run --release --locked -- --forward > replay.csv
cmp final29.csv replay.csv
python3 cost29.py
```
