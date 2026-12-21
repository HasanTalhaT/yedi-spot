# Yedi 17 | Otomatik strateji kontrolü

**Sonuç** — 2026 başından itibaren art arda 11 ayrı 30 günlük dönemde hiçbir aday tüm kontrolleri geçmedi. Otomatik karar her defasında beklemek oldu. Sistem bu testte işlem açmadığı için gerçekleştirilmiş bir kazanç yok. Seçim ölçütleri gelecekteki kayıpları engellemez.

## Başlat düğmesinin yaptığı işler

Uygulama açıkken kapanmış son 30 günün 5 dakikalık Binance TRY mumlarını ve piyasa başına 1.000 hazırlık mumunu indirir. Bütçe eşit paylara ayrılır. Her saat yeni bir pencere kullanılır. Veri eksikse yeni giriş kapalı kalır ve indirme beş dakika sonra tekrarlanır. Borsadaki emirler ayrı izlenir.

1. **İlk 20 gün** üç adayın karşılaştırıldığı dönemdir. Net getiri yüzdesinden en büyük düşüş yüzdesi çıkarılır. Koşulları geçenler içinden puanı en yüksek aday seçilir.
2. **Son 10 gün** başlangıç bütçesiyle ayrı sınanır. Bu dönem seçim puanına katılmaz. Seçilen aday başarısız olursa sıradaki aday denenmez.
3. **Maliyet ve gecikme** ayrı ayrı artırılır. Tek yön komisyon normalde analiz için en az %0,15, gerçek modda hesap oranlarının yüksek olanıdır. Normal fiyat kayması %0,05. Stres testinde komisyon en az %0,30 ve normalin en az iki katıdır. Kayma %0,15 olur. Gecikme testinde giriş bir mum ötelenir.
4. Her aşamada net kazanç pozitif, kapanış bazlı en büyük düşüş en fazla %5 ve kârlı kapanışların toplamı zararların 1,2 katından büyük olmalıdır. Dönem sonuna açık pozisyon taşınmamalıdır. İlk aşamada en az 20, ikinci aşamada 10, iki stres testinin her birinde 5 kapanış gerekir. Bunlar ihtiyatlı tasarım seçimleridir. Bilimsel olarak optimum oldukları kanıtlanmadı.
5. Gerçek modda ayrıca hesap, saat, fiyat, bakiye, açık emir, işlem büyüklüğü ve likidite denetlenir. Test sonucu yaklaşık bir saat geçerlidir. Yeni değerlendirme yapılırken alışlar durur.

## Adaylar

- RSI dönüşü, Freqtrade SampleStrategy girişini ve yaklaşık %0,12 net hedefi kullanır. Stop %0,35, satış limiti girişin %0,65 altındadır.
- Trend dönüşü, ortalama fiyat yükselirken son kapanışın 24 mumluk ortalamayı yukarı geçmesini ve hacim teyidini arar.
- Hacimli kırılım, önceki 24 mumun zirvesi üzerinde, ortalamanın 1,6 katını aşan hacimle kapanış arar.
- İki yeni adayda 24 ve 144 mumluk ortalamalar, RSI ve oynaklık filtreleri vardır. Yaklaşık hedef %0,85, stop %0,45, satış limiti %0,85 aşağıdadır. Gerçekleşme fiyatı, komisyonlar ve satılamayan küçük miktarlar net sonucu değiştirebilir.

## Tekrarlanabilirlik ve sınırlar

Araştırma arşivi 500 TL ile ETH, SOL, XRP, BNB ve DOGE paritelerini, aynı anda iki pozisyonu ve yön başına %0,15 komisyonu kullanır. İlk pencere 1 Ocak 2026 UTC'de başlar. Son pencere 26 Kasım sonunda biter. Her pencerede nakit ve kilitler sıfırlanır. Saatlik kayan sonuçların tümünü kapsayan kesintisiz bir yatırım eğrisi değildir. Aday sonuçları results17.json içindedir.

Model güncel Binance TR filtrelerini geçmişe uygular. Beş dakikalık mum içindeki emir sırasını, canlı OKX teyidini, kısmi dolumu, defter sırasını veya gerçek gecikmeyi tamamen modellemez. Hedef ve stop aynı mumda görülürse stop önce değerlendirilir. Açık varlıklar tahmini satış maliyetiyle değerlenir. Canlı sinyal son 1.000 kapanışla hesaplandığı için gösterge başlangıcında küçük farklar olabilir.

Arayüz Linux üzerinde Chromium ile çalıştırıldı. Halka açık internet verisiyle indirme ve iptal kontrol edildi. Testten geçme, emir yetkisi ve satışlar yerel olarak taklit edildi. Gerçek emir gönderilmedi. Windows WebView2 ve kullanıcı hesabı üzerinde doğrulanmadı.

Yedi 17, 20 Aralık 2026 tarihinde değiştirilen bağımsız JavaScript ve Go uygulamasıdır. Freqtrade 2026.11 uyarlamasının kapsamı Test14.md ve GPL-3.0-only lisansı COPYING dosyasındadır. Test14.md ile Test15.md önceki sürümlerin bulgularını içerir.
