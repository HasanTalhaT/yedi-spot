# Yedi 34 | Hesap bağlantısı ve scalping

**Bu sürüm araştırma amaçlıdır.** 48 senaryonun 39’unda işlem kapanmadı, dokuzunda zarar oluştu. Hiçbiri tüm testlerden geçmedi. Canlı işlem önerilmez.

## Aynı veride karşılaştırma

PEPE, SHIB, DOGS, ENA, HOT ve XRP için TRY paritelerinde üç gün ve 120 dakikalık ısınma verisi kullanıldı. Her iki sürüm aynı pariteye ait aynı 4.440 kapalı mumu ve aynı piyasa kurallarını kullandı. Paritelerin son dakikası farklı olabilir. Her strateji ve her bütçe ayrı çalıştırıldı. 12 scalping, 13 Mikro TL modudur. Bütçeler 15, 25, 50 ve 100 TL.

| Sürüm | Kapanış | Kârlı kapanış | Kârlı işlem oranı | Normal toplam | Stres toplam |
|---|---:|---:|---:|---:|---:|
| 33 | 130 | 18 | %13,85 | −29,98 TL | −48,71 TL |
| 34 | 87 | 11 | %12,64 | −20,83 TL | −35,84 TL |

Toplamlar örtüşen denemelerin aritmetik toplamıdır. Tek hesap performansı olarak yorumlanamaz. İşlem sayısı ve toplam zarar birlikte azaldı. Kârlı işlem oranı düştü. Kârlılık veya istatistiksel üstünlük gösterilemedi. Örneğin 25 TL PEPE scalping normal senaryosunda sonuç −0,66 TL’den −0,53 TL’ye geldi.

## Neler değişti?

- İki hızlı modda hedeflenen tahmini net marj %0,15’ten %0,40’a çıktı. Normalde yön başına %0,15 ücret ve %0,05 kayma, streste %0,30 ücret ve %0,15 kayma modelleniyor. Önceki hedefi ek ücret tek başına silebiliyordu. Yeni hedef daha uzak olduğundan satış gerçekleşmeyebilir. Stop limiti de dolmayı garanti etmez.
- TL testinde emir boyutu için önceki kapanmış mumun hacmi kullanılıyor. Bu yalnızca bir tahmin. Gerçek emir defteri, sıra ve gecikme yeniden oluşturulamıyor. Her parite bağımsız olarak saatte altı giriş denemesini ve zarar molasını uyguluyor. Piyasa sayısı değiştiğinde bütçe testi yenileniyor.
- Hesap yenileme hataları ve bekleme süresi gösteriliyor. Başarısız yeniden bağlantıda önceki izleme oturumu korunuyor. Hesap iş parçacığı HTTP 418 ve 429 için sunucunun bildirdiği süreyi bekliyor. Bu sırada emir takibi gecikebilir.
- Risk hesabı yalnızca korumaya alınan miktarın satış gelirini sayıyor. Koruma doğrulaması eskirse yeni alış engelleniyor. Alıştan sonra bağlantı kesilirse veya satış belirsizse borsadaki açık emirleri ve bakiyeyi hemen elle kontrol edin. Yazılım belirsiz emirleri otomatik tekrarlamaz.
- Anahtarları yalnızca uygulamaya girin. Paylaşılan anahtarları iptal edin. Para çekme ve transfer yetkisi vermeyin.

## Doğrulama

68 Rust testi geçti. Windows x64 için çapraz derlendi. Ana ekran ve bağlantı penceresi Linux üzerinde kontrol edildi. Windows üzerinde çalışma ve gerçek emir iletimi sınanmadı.

Kaynak paketinde baseline34.csv ve check34.csv karşılaştırma sonuçlarını içerir. Linux altında kaynak dizininde `cargo run --locked -- --replay34` komutu snapshot34 içindeki herkese açık piyasa verisiyle yeni sürümün tablosunu tekrar üretir. Geçmiş fiyatlar Binance TRY mumlarından ve kurallar Binance TR kataloğundan gelir. Yeni bir veri kesiti için `cargo run --locked -- --micro33` kullanılabilir. Bu komutlar hesap anahtarı istemez.
