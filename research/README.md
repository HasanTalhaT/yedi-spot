# Yedi 35 · Strateji araştırması

**Sonuç** — Sermayeyi nakitte tutma seçeneğine göre güvenilir bir üstünlük bulunamadı. Yeni iki yöntem yalnızca analiz modunda çalışır. Aşağıdaki rakamlar simülasyondur.

## Zarar nereden geliyor?

PEPE, SHIB, DOGS, ENA, HOT ve XRP için 15, 25, 50 ve 100 TL ile iki hızlı stratejiyi aynı üç günlük kesitte sınadık. 48 ayrı denemede toplam 79 kapanışın dokuzu kârlıydı. Denemeler örtüşür. Toplamlar tek bir hesabın kâr veya zararı değildir.

| Kapanan işlemlerde etki | TL |
|---|---:|
| Fiyat hareketi ve modellenen kayma | −5,36 |
| Alış ve satış komisyonlarının toplam etkisi | −8,60 |
| Miktar adımından kalan, nakde çevrilmeyen tutar | −0,77 |
| **Net nakit değişimi** | **−14,73** |

Alış ücreti alınan varlıktan kesildiği varsayımında önceki TL testi aynı maliyeti nakitten de düşüyordu. Yeni test bu tekrarı kaldırıyor. Alış ücretinin TL etkisi çıkış fiyatıyla ölçülüyor. Kalıntı hesapta tutulabilir, gerçekleşmiş nakit kazanç sayılmıyor. Yüksek maliyet testinde satılabilir miktar tekrar hesaplanıyor. Canlı emir öncesindeki muhafazakâr risk rezervi korunuyor. Günlük risk sınırı tek parite testinde de uygulanıyor. Bu yüzden V34 ile farkın tamamı strateji performansı olarak yorumlanamaz.

[48 sonuç ve maliyet kalemleri](results/check35.csv) · [Önceki sürüm](results/check34.csv)

## İki adayın sınanması

[İlk tarama](results/screen35.csv) 2024–2025 dönemlerinde 1, 5 ve 15 dakikalık fiyat hareketlerini, %2–5 eşiklerini, iki yönü ve 5, 15, 60 dakika sonraki fiyatları karşılaştırdı. Bu 72 kombinasyon bağımsız değildir. İlk tarama olay bazlıdır. Portföy, stop ve eşzamanlı işlem kısıtları ikinci aşamada eklendi.

- **Sert düşüş (14)** beş dakikada en az %4 düşüş arar. Hedef %5, stop %5, süre 60 dakika.
- **Ani ivme (15)** bir dakikada en az %2 artış arar. Hedef %3, stop %2, süre 15 dakika.

Son 20 dakikanın en az 15’inde ve sinyal mumunda hacim gerekir. Aynı yöndeki son 59 dakikada koşul zaten sağlandıysa işlem tekrarlanmaz. Bir sonraki mumun açılışı esas alınır. Hacim yoksa giriş atlanır. Stop ve hedef aynı mumdaysa stop önce gelir. Mum içinde tetiklenen stop sonraki likit açılışa kalabilir. Kayıp stop oranını aşabilir.

### 500 TL başlangıç bütçesi · Net değişim (TL)

BTC, ETH, SOL, XRP, BNB, DOGE için her dönem ayrı başlar. Aşağıdaki sonuçlar kesirli miktar varsayar. Her yönde normal ücret %0,15 ve kayma %0,05, stres ücreti %0,30 ve kayma %0,15 alınmıştır.

| Dönem | Sert düşüş | Stres | Ani ivme | Stres |
|---|---:|---:|---:|---:|
| 2024 geliştirme | +3,93 | −8,96 | +23,17 | −15,77 |
| 2025 geliştirme | −1,92 | −4,04 | +3,01 | −10,29 |
| 2026 Ocak–Nisan kontrol | +8,38 | +7,06 | −0,49 | −7,19 |
| 2026 16 Mayıs–20 Aralık kontrol | −11,28 | −12,22 | −7,08 | −12,72 |

**İşlem yapılabilirliği** — Binance TR’deki altı paritenin miktar adımları, 10 TL taban ve uygulamanın en az %98 satılabilirlik şartı birlikte uygulandığında 2026 kontrol dönemlerinde iki aday da işlem açamadı. %98 uygulamaya ait bir korumadır. 2024’te Ani ivme altı işlem kapattı ve 4,87 TL kaybetti. Diğer dönemlerde miktar filtreli sonuçları kâr kabul etmeyin.

İlk kontrolde Sert düşüş sekiz işlemin yedisini kazandı. İkinci kontrolde yedinin üçünü kazandı ve maliyetsiz hesapta bile 9,73 TL kaybetti. Bu dönemler yeni iki adayın seçimi dışında tutuldu, ancak önceki sürümlerde başka araştırmalarda kullanıldı. Tamamen yeni ileri test sayılmaz. Altı piyasa için 9.242.640 kapalı dakika mumu kontrol edildi. Binance TRY verisi Binance TR’de aynı fiyattan işlem yapılabileceğini garanti etmez. Geçmiş emir sırası, gerçek derinlik, kısmi dolum ve değişen ücretler bilinmiyor.

[Normal, stres, gecikme, maliyetsiz ve miktar filtreli deneyler](results/study35.csv) · [Test günlüğü](results/tests35.txt) · [Yeniden üretim](../docs/Gelistirme.md)

## Araştırma kaynakları

- [Caporale ve Plastun, 2020](https://doi.org/10.1007/s11408-020-00357-1) olağan dışı hareket sonrası devam ve dönüş davranışını inceliyor. Saatlik USD piyasaları ve maliyetsiz simülasyon, TRY scalping için doğrudan kanıt sağlamıyor.
- [Fischer, Krauss ve Deinert, 2019, Tablo 3](https://doi.org/10.3390/jrfm12010031) kısa vadeli sonuçların gecikme ve ücretlere duyarlılığını gösteriyor. Çalışma açığa satışı da içeriyor. Burada yalnızca spot alım denendi.
- [Freqtrade, ileriye bakma hatası](https://www.freqtrade.io/en/stable/lookahead-analysis/) ve [Binance piyasa arşivi](https://data.binance.vision/?prefix=data/spot/monthly/klines/) · [Binance TR API](https://www.binance.tr/apidocs/)
