# Yedi 33 | Küçük TL bütçesi ve bağlantı testi

**Sonuç** — 48 karşılaştırmanın hiçbirinde tüm geçmiş test koşulları sağlanmadı. Yeni sürüm düşük tutarlı emrin teknik olarak verilebilirliğini ölçer. Düzenli kâr kanıtlanmadı.

## Küçük tutarla kullanım

1. Planım ekranına toplam bütçeyi girin. **Tüm TRY pariteleri → Bütçeye uygun** seçeneğini açın. Hesap bağlantısı gerekmez.
2. **Tek seç** bütçeyi bir piyasaya ayırır ve Mikro TL · Tepki modunu seçer. **Değiştir** üstte seçtiğiniz alanı değiştirir. Birden çok coin seçerseniz bütçe aralarında bölünür. Liste tek parite varsayımıyla hesaplanır. Katalogda gösterilen tutar risk ve derinlik nedeniyle bütçeden küçük olabilir.
3. **Başlat** yalnızca analizi başlatır. Hesap bağlı olmasa da geçmiş yüklenir. **İşlemler → Bütçe testi** normal ve yüksek maliyetli sonuçları, **Piyasa kontrolü** anlık sinyal ve standart test durumunu gösterir. Panelde üstteki TL testi miktar adımını hesaba katar. Alttaki ham parite testi kesirli miktar varsayar.
4. **Durdur** yeni alışları kapatır. Önceden borsaya gönderilmiş emirler devam edebilir. Yeni parite seçmek için açık pozisyon ve bekleme süresi bitmelidir. Sadece V33 veya uyumlu daha yeni sürüm kullanın. Eski sürümler yeni piyasa sıralamasını okuyamaz.

## Açık veri taraması

21 Aralık 2026 18.57 UTC anlık örneğinde Binance TR API'sinden 305 aktif TRY piyasası alındı. Liste yaklaşık 45 saniyede bir yenilenir. Makas, miktar adımı, derinlik, %0,15 tek yön ücret, stop limiti, %98 satılabilirlik ve işlem başına %0,5 risk payı sınandı. Miktar kontrolünü geçmek alış sinyali oluşturmaz.

| Toplam bütçe | Ön kontrolden geçen parite |
|---:|---:|
| 10 TL | 0 |
| 15 TL | 0 |
| 20 TL | 7 |
| 25 TL | 9 |
| 50 TL | 11 |
| 100 TL | 17 |

25 TL'de DOGS, DYM, LUNC, ME, ONE, PEPE, SHIB, STRK ve XAI geçti. Fiyatlar, ücretler, emir kuralları ve derinlik değişir. Sayılar sabit asgari bütçe anlamına gelmez. Altı işlem alanının her birinde dakika mumları ve WebSocket akışı kullanılır. İkinci fiyat kontrolü için OKX TR doğrudan TRY ya da USDT çaprazı gerekir. Bu kaynakta karşılığı olmayan varlıkta otomatik emir engellenir.

## Model ve sınama

Mikro TL, beş mumluk stokastik göstergenin 25 veya altından 40 veya üstüne toparlanmasını, önceki dip fiyatın kısa üssel ortalamanın altına inmesini ve hacim teyidini arar. Net hedef %0,15, stop tetikleyicisi %0,20, stop limiti %0,35. Bunlar fiyat adımına yuvarlanır. Hedefin dolması veya stop limitinin gerçekleşmesi garanti edilmez. Zorunlu süre çıkışı yoktur.

PEPE, SHIB, DOGS, ENA, HOT ve XRP üzerinde 15, 25, 50 ve 100 TL için iki model karşılaştırıldı. Her paritede 120 ısınma ve 4.320 test mumu kullanıldı. Her satır ayrı bütçeyle hesaplandı. Parite başına son mum zamanı check33.csv içindedir. 12 numaralı model önceki kırılım stratejisi, 13 numaralı model Mikro TL'dir. 25 TL PEPE örneğinde Mikro TL yedi kapanışta yaklaşık −0,766 TL, yüksek maliyette −1,201 TL verdi. Kapanış olmayan satırlar kâr kanıtı değildir.

Sinyal kapalı mumda hesaplanır. Sonraki mumun açılışına kayma eklenir. Mum hacmi yalnızca kaba dolum üst sınırıdır. Satılamayan kalıntı nakde eklenmez. Alış komisyonu için hem nakitte hem satılabilir miktarda pay bırakıldığından hesap ihtiyatlıdır. Normal test yön başına %0,15 ücret ve %0,05 kayma, stres testi aynı emir kuralıyla %0,30 ücret ve %0,15 kayma içerir. Gerçek defter sırası, eşzamanlı portföy kısıtları ve tüm gecikmeler bu testte modellenmez. Hem standart hem miktarlı testlerde en az üç kapanış, pozitif net sonuç, en çok %2 düşüş ve sıfır açık pozisyon gerekir. Kısa test penceresi bağımsız uzun dönem doğrulaması sağlamaz.

## Binance TR bağlantısı

- Oturum belleğindeki anahtarları yalnız uygulamaya girin. Önceden sohbet yoluyla gönderilmiş anahtarları iptal edin. Önce salt okuma kullanın. Para çekme ve transfer izinlerini kapalı tutun.
- Saat farkı küçükse istemci imza zamanını borsaya göre düzeltir. Bir dakikadan fazla fark veya sürekli yüksek gecikmede Windows saatini eşitleyin. Saat hatasında yalnızca bakiye sorgusu bir kez yenilenir. Alış ve satış istekleri otomatik tekrarlanmaz.
- −2015 için Binance TR anahtarını, izinleri ve IP kısıtlamasını kontrol edin. −1022 için gizli anahtar eşleşmesini kontrol edin. Hata bildiriminde yalnızca mesajı ve kodu paylaşın.
- Özel hesap yanıtları kontrollü verilerle sınandı. Gerçek kullanıcı anahtarı kullanılmadı. 60 Rust testi geçti. Linux'ta arayüz, parite seçimi ve yeniden başlatma kontrol edildi. Windows x64 için çapraz derleme yapıldı. Windows oturumu ve gerçek emirler sınanmadı.
- Araştırma için Linux'ta `cargo run --locked -- --micro33` ve açık API testi için `cargo run --locked -- --connection33` kullanılabilir. Bu işlemler güncel ağ verilerini alır.

## İncelenen kaynaklar

- [Binance TR API](https://www.binance.tr/apidocs/) ve [parite kuralları](https://www.binance.tr/open/v1/common/symbols) imzalı istekler, piyasa adımları ve bağlı satışlar için incelendi.
- [Binance emir filtreleri](https://github.com/binance/binance-spot-api-docs/blob/master/filters.md) miktar, fiyat ve minimum tutar kontrollerinin anlamını açıklar. İşlem kuralları TR listesinden alınır.
- [Freqtrade Scalp](https://github.com/freqtrade/freqtrade-strategies/blob/main/user_data/strategies/berlinguyinca/Scalp.py) kısa EMA ve stokastik dönüş fikrine kaynak oldu. Eşikler ve hacim koşulları bu uygulamaya özgüdür.
- [Freqtrade ileri veri sızıntısı](https://www.freqtrade.io/en/stable/lookahead-analysis/) ve [Hummingbot Position Executor](https://hummingbot.org/strategies/v2-strategies/executors/positionexecutor/) sinyal zamanı ve çıkış yönetimi için incelendi.
