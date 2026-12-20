# Yedi 15 | Beş piyasada 500 TL nasıl sonuçlandı?

1 Ocak – 30 Kasım 2026 UTC boyunca **iki strateji de para kaybetti**. ETH, SOL, XRP, BNB ve DOGE için 100’er TL ayırdık. Aynı anda en çok beş pozisyon açılabiliyor. BNB için gerçekleşen işlem olmadı. Kullanılmayan nakit portföye dahil.

| Ölçüt | SampleStrategy | SampleStrategy + OCO |
|---|---:|---:|
| Son değer | 354,57 TL | 312,50 TL |
| Net getiri | −%29,09 | −%37,50 |
| Zirveden en büyük düşüş | %35,06 | %37,60 |
| Kapanan / açık | 333 / 1 | 630 / 0 |
| Kârlı kapanışlar | %84,68 | %35,40 |
| Ödenen komisyon | 64,38 TL | 127,88 TL |
| Ocak–Ağustos | −%27,43 | −%33,27 |
| Eylül–Kasım | −%15,65 | −%28,65 |
| Yüksek maliyet | −%33,84 | −%41,25 |
| Sinyal 5 dk gecikirse | −%32,81 | −%39,82 |
| Belirsiz mumda önce hedef | −%29,09 | −%37,23 |
| Yalnız 24–30 Kasım | +%3,46 | −%2,70 |

SampleStrategy’de kazandıran işlemlerin toplamı 180,15 TL, zarar edenlerin kaybı 325,21 TL oldu. Bir açık pozisyonda tahmini 0,37 TL zarar vardı. Ücretler bu değerlere dahil. Eşit ağırlıkla alıp tutmak aynı maliyetlerle %34,17 kaybettirdi. Bu kıyas kesirli miktar kabul eder, emir adımı ve tutar sınırı uygulamaz.

Alt dönemler başlangıç bütçesiyle ayrı başlatıldı. Sonuçları toplanamaz. Son haftadaki kazanç 11 aylık kaybı temsil etmiyor. Dönemler geçmişe bakılarak seçildi. Bağımsız ileriye dönük başarı testi yapılmadı.

## Veri ve işlem varsayımları

- Binance herkese açık TRY mumları api.binance.me/api/v1/klines üzerinden alındı. BTC dahil altı paritede 583.152 adet 5 dakikalık mum var. Her serinin ilk 1.000 mumu göstergeler için ayrıldı. Sonraki 96.192 mum aynı zaman çizelgesinde. Zaman boşlukları, kopyalar ve geçersiz fiyatlar reddedilir. Sıfır hacimli mumlarda emir dolmaz.
- Tek yön komisyon %0,15 ve fiyat kayması %0,05. Stres durumunda %0,30 ve %0,15. Limit satışları limit kurallarına göre modellenir. Komisyon TL kabul edilir. Binance TR güncel filtreleri geçmişe uygulanır. Gerçek komisyon para birimi, bakiye kırıntıları ve geçmiş limitler farklı olabilir.
- Giriş kararı kapanmış mumla alınır, en erken sonraki açılışta uygulanır. Önceki hacmin %1’i, fiyat sapması, miktar adımı, asgari tutar ve kilitler denetlenir. Gerçekleşme kontrolünde o mumun toplam hacmi kullanılır. Ayrılan pay kayıpla küçülür, başlangıç payını aşmaz. Aynı mumda boşalan yer yeniden kullanılmaz.
- SampleStrategy kâr eşikleri %4, %2 ve %1, stop %10. OCO profilinde yaklaşık net hedef %0,12, stop %0,35, satış limiti %0,65 aşağıdadır. Stop tetiklenip limitin altına düşüldüğünde satış açık kalabilir. Mum içi sıra belirsizse önce stop denenir. Açık varlıkların son kapanış değerinden tahmini kayma ve satış ücreti düşülür. Gerçekte o fiyata satılmaları garanti edilemez.
- Giriş ve çıkış zamanları mum başlangıcıdır. Düşüş kapanış değerlerinden hesaplandı. Mum içi kayıp daha büyük olabilir. Gerçek emir sırası, kısmi gerçekleşme, ağ gecikmesi ve ikinci borsa teyidi bu modelin dışında.

## 30 senaryo ve kontroller

CSV dosyalarında sample ve oco stratejiyi, plan beş piyasadaki 500 TL denemesini gösterir. week son haftadır. base altı piyasada 3.000 TL ve en fazla üç pozisyondur. Bu durumda SampleStrategy %38,70, OCO %61,15, al ve tut %31,83 kaybetti. small altı piyasada 500 TL, single 3.000 TL ile tek pozisyon sınırıdır. Early ve late ayrı dönemler, stress maliyet, lag gecikme, path ve bestPath mum içi öncelik denemeleridir. Aynı tarih ve veriyi paylaşan senaryolar bağımsız gözlemler değildir.

JavaScript motorunun kaydettiği işlemleri Python Decimal ile yeniden hesapladık. 30 çalışmada 2.312.640 kapanış değeri ve işlem bakiyeleri eşleşti. Denetleyici 21 kasıtlı bozuk örneği reddetti. Bu kontrol muhasebeyi sınar. Başka bir borsa simülatörüyle tüm emir kararları doğrulanmadı.

Freqtrade 2026.11 ile ayrı referans modunda 21 işlem eşleşti. Bu karşılaştırma yeni portföy modelinin tümü için geçerli değildir. Ayrıntılar oracle15.md ve Test14.md dosyalarında. Arayüzün internetten aldığı son hafta örneğindeki 45 alış ve satış kaydı arşivle eşleşti. Arayüz Linux üzerinde Chromium ile sınandı. Windows WebView2 üzerinde ayrıca çalıştırılmadı.

## Saniyelik işlem

İki kısa kayıttaki 3.286 emir defteri güncellemesi ayrı oynatıldı. Ana varsayımla iki simüle emir denemesi de dolmadı. Hiçbir gecikme senaryosunda kapanış olmadı. Beş dakikalık sonuçlardan saniyelik stratejinin kârlılığı çıkarılamaz. Ayrıntılar scalp15.md dosyasında.

Bu çalışma sırasında gerçek emir gönderilmedi. Bulgular gerçek sermayeyle otomatik işlem başlatmayı desteklemiyor.

Yedi 15, Freqtrade Team’in GPL-3.0-only lisanslı [2026.11 kaynaklarından](https://github.com/freqtrade/freqtrade/tree/5defb92b6064de80c19c197f7d7668015118f4ba) uyarlanan Yedi 14 motoruna portföy, veri kontrolü ve analiz araçları ekler. Değişiklik tarihi 20 Aralık 2026. Kapsam eşlemesi Test14.md, lisans COPYING içindedir.
