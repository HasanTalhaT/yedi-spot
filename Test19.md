# Yedi 19 | İşlem maliyeti ve risk araştırması

**Sonuç** — Varsayılan 500 TL planında, 11 ayrı dönemin hiçbirinde otomatik alım koşulları sağlanmadı. Dört adayın da test dönemlerindeki maliyetli ortalama getirisi negatifti. Gerçek para modunu açmayı destekleyen bir sonuç çıkmadı.

## Hangi strateji ne kazandı?

ETH, SOL, XRP, BNB ve DOGE için eşit bütçe kullanıldı. 1 Ocak 2026 UTC’den 26 Kasım sonuna kadar 11 bitişik 30 günlük pencere incelendi. Her pencerede ilk 20 gün aday seçimi, kalan 10 gün bağımsız başlangıç bakiyesiyle değerlendirme için ayrıldı. Tabloda adayların son 10 günlük getirilerinin aritmetik ortalaması var. Satırlar kullanıcı hesabının getirisi veya sürekli bileşik yatırım sonucu değildir.

| Aday | Normal maliyet | Sıfır maliyet | Yüksek maliyet | 5 dk gecikme | Normalde kârlı dönem |
|---|---:|---:|---:|---:|---:|
| RSI dönüşü | −%3,83 | −%0,41 | −%6,83 | −%3,70 | 0/11 |
| Trend dönüşü | −%2,78 | −%0,11 | −%5,79 | −%2,75 | 0/11 |
| Hacimli kırılım | −%2,15 | −%0,03 | −%4,68 | −%2,03 | 0/11 |
| 4 saatlik kanal | −%3,15 | −%0,25 | −%5,99 | −%2,88 | 0/11 |

Hacimli kırılım sıfır maliyetle 5 kez pozitif sonuç verdi. Normal maliyetle hiç pozitif dönem kalmadı. Sıfır maliyetli tekrar, komisyon ve fiyat kaymasını sıfırlar. Bu değişiklik emir büyüklüklerini, hedefleri ve işlem sırasını da etkileyebildiğinden iki senaryonun farkı doğrudan ödenen komisyon değildir.

Normal tek yön komisyon %0,15 ve kayma %0,05. Yüksek maliyet senaryosunda %0,30 ve %0,15. Bir mum gecikme 5 dakikadır. Gerçek emir sırasını, kısmi dolumları ve tarihsel filtre değişimlerini modellemiyoruz. Kullanıcının Binance TR hesabındaki ücretler değişebilir.

## Yeni karar kuralları

- Aday yalnız ilk 20 günden seçilir. Başka bir adaya geçerek son 10 gündeki en iyi sonucu seçmek yasaktır. Son 10 gün, stres ve gecikme denetimlerine ek olarak iki ayrı 5 günlük bölümde de net kazanç, en az üç kapanış ve açık pozisyon kalmaması aranır. Bu iki bölüm yeni bağımsız veri sağlamaz. V17’deki diğer seçim koşulları Test17.md dosyasındadır.
- Araştırma adayı 48 kapalı beş dakikalık mumun zirvesinin aşılmasını, artan hacmi, son 24 saatte pozitif fiyat değişimini ve RSI filtresini kullanır. Bu strateji gerçek emir listesine giremez.
- Alıştan önce miktar adımı, tahmini komisyon sonrası satılabilir miktar ve stop limitinin asgari TL tutarı yeniden denetlenir. Süre ve veri tazeliği kontrolü on saniyeyi aşan giriş denemesini keser. Bunlar satışın gerçekleşeceğini garanti etmez.

## Günlük alım sınırı

Yeni %2 eşiği bir tasarım tercihidir. Hesaplama bu cihazın yerel otomatik kapanışlarından ve güncel satış derinliğiyle değerlenen açık işlemlerden yararlanır. Gerçekleşmiş ve açık net zararların negatif kısımları ayrı alınır. Bir grubun kârı diğer grubun zararını kapatmaz. Yeni alım için kullanılabilir paydan mevcut pozisyonların daha kötü olan güncel veya stop limiti zararı da ayrılır. Satılamayan küsurat nakit kabul edilmez. Gerekli veri eksikse giriş bekler.

TSİ günü esas alınır. Bir önceki günden taşınan açık pozisyonlar giriş maliyetiyle değerlendirilir. Kilit yerel WebView2 profilinde tutulur, aynı profil içinde yeniden başlatma veya bütçe artırma kilidi kaldırmaz. Bu bir borsa hesabı geneli risk limiti değildir. Manuel işlemler, başka cihazlar ve diğer botlar kapsam dışındadır. Birden çok hesap için aynı yerel profil kullanılmamalıdır. Fiyat boşluğu, gecikme, bağlantı sorunu veya dolmayan satış ciddi kayba yol açabilir. Bu ek canlı risk kontrolleri tablodaki aday testlerine dahil değildir.

## Denetimler

Altı TRY paritesinde tam geçmişten alınan 4.440 karar, ilgili anın son 1.000 kapanışıyla yeniden üretildi. Ek olarak her stratejiden 180 pozitif örnek denetlendi. 720 girişte de aynı karar çıktı. Denetim örneklem bazlıdır. Tüm uygulamada geleceğe bakma hatası bulunmadığını kanıtlamaz.

Yerel hesap simülasyonunda 500 TL bütçeye 11 TL kapanış zararı işlendi. Otomatik alım durdu ve sayfa yenilendikten sonra kilit korundu. Gerçek alım veya satım yapılmadı. Halka açık verilerle arayüz Linux üzerinde Chromium’da sınandı. Windows x64 sürümü çapraz derlendi. Windows WebView2 üzerinde ve gerçek kullanıcı hesabında çalışması doğrulanmadı.

## İncelenen kaynaklar

- [Corki, Grok Bot Pre-Flight: 7 Gates](https://x.com/Corki_0x/status/2117908942013481205). X’in herkese açık oEmbed bilgisini ve [makale metninin erişilebilen kopyasını](https://api.fxtwitter.com/Corki_0x/status/2117908942013481205) karşılaştırdım. Satış kontrolü ve verinin tazeliği fikirlerini spot piyasaya uyarladım. Yazıdaki getiri iddialarını bağımsız olarak doğrulamadım.
- [Freqtrade, Lookahead analysis](https://github.com/freqtrade/freqtrade/blob/stable/docs/lookahead-analysis.md). Geçmişi keserek karar karşılaştırma testi.
- [QuantConnect LEAN, MaximumDrawdownPercentPortfolio](https://github.com/QuantConnect/Lean/blob/master/Algorithm.Framework/Risk/MaximumDrawdownPercentPortfolio.cs). Portföy büyüklüğüne göre risk değerlendirmesi. Yedi’de sabit günlük bütçe eşiği uygulanır ve bu eşik açık pozisyonları tasfiye etmez.
- [Hummingbot, Pure Market Making](https://github.com/hummingbot/hummingbot/blob/master/hummingbot/strategy/pure_market_making/pure_market_making.pyx). Makas, fiyat bandı ve envanter kontrolleri. Piyasa yapıcılık modülü taşınmadı.
- [Bailey ve diğerleri, The Probability of Backtest Overfitting](https://www.davidhbailey.com/dhbpapers/backtest-prob.pdf). Çok sayıda denemeden kazanan seçmenin sakıncaları. Bu rapor PBO tahmini üretmiyor.
- [Cont, Kukanov ve Stoikov, The Price Impact of Order Book Events](https://arxiv.org/abs/1011.6402) ve [Gould ve Bonart, Queue Imbalance](https://arxiv.org/abs/1512.03492). Hisse piyasasındaki kısa vadeli derinlik bulguları Binance TR’de kâr kanıtı sayılmadı. Defter kontrolü giriş ve çıkış tutarını değerlendirmek için kullanıldı.

20 Aralık 2026 tarihli Yedi 19 değişiklikleri GPL-3.0-only kapsamındadır. Freqtrade kaynak eşlemesi Test14.md ve lisans COPYING dosyasındadır.
