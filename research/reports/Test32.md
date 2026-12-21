# Yedi 32 | Scalping · Kâr al

**Sonuç** — Çıkış ve yeniden tarama mekanizması çalıştı. Bu parametrelerle geçmiş sonuçlar zarar gösteriyor. Gerçek para kullanımı önerilmez.

### 30 günlük kontrol

20 Kasım 2026 20.29 – 20 Aralık 2026 20.29 UTC aralığında altı TRY piyasasının her birinde 43.200 dakika incelendi. Son an hariçtir. V31 paketinin son veri dilimi kullanıldı. Bu, yeni ve bağımsız ileri test değildir.

| Piyasa | Ham kapanış | Kazanan | İlk 5 mumda kapanan | Bileşik net | İki testi geçen sinyal |
|---|---:|---:|---:|---:|---:|
| BTC | 107 | 33 | 59 | −%37,47 | 0 |
| ETH | 88 | 26 | 51 | −%32,70 | 0 |
| SOL | 107 | 40 | 48 | −%33,72 | 0 |
| XRP | 82 | 33 | 44 | −%25,50 | 0 |
| BNB | 35 | 15 | 15 | −%11,37 | 0 |
| DOGE | 68 | 21 | 38 | −%26,21 | 0 |

İlk beş mumda kapanan 255 örnek hem hedef hem stop çıkışlarını içerir. Ham model 487 kapanıştan 168'inde kazandı. Stop maliyeti hedef kazancını aştığı için bu oran yeterli olmadı. Bir dakikalık mumlardan saniye bazında işlem süresi çıkarılamaz.

- Her piyasa bağımsız test edildi. Ham sütunlarda her girişte model sermayesinin tamamı kullanıldı. Saatlik portföy sınırı, gerçek miktar ve fiyat adımları, derinlik ve ön eleme uygulanmadı. Bu yüzdeler 500 TL hesap getirisi değildir.
- Normal senaryoda yön başına %0,15 komisyon ve %0,05 kayma, yüksek maliyette %0,30 komisyon ve %0,15 kayma kullanıldı. Giriş sonraki hacimli mum açılışında modellenir. Hemen sonraki mum hacimsizse giriş atlanır. Limit hedefinin geçilmesi gerekir. Aynı mumda hem stop hem hedef görülürse stop önceliklidir. Limit satışlarda kuyruk sırası ve kısmi dolum modellenmez.
- Son sütunda her sinyal için yalnızca o an kapanmış 4.440 mum kullanıldı. Her iki senaryoda en az üç kapanış, pozitif getiri, en fazla %2 düşüş ve açık pozisyon olmaması arandı. Bunu sağlayan sinyal çıkmadı. Hesap komisyonu daha yüksekse uygulama normal senaryoyu yeniden hesaplar.
- Gerçek işlem yolunda hedef, satılabilir miktarın tahmini net satış geliri üzerinden hesaplanır. Satılamayan küçük kalıntılar hedef kazançtan sayılmaz. Yön başına %0,15 ücretle %0,15 net hedef için, miktar yuvarlaması yokken bile yaklaşık %0,45 fiyat artışı gerekir. Stop gerçekleşmesi garanti edilmez.
- 55 Rust testi geçti. Kontrollü testler üst üste iki hedef satışını, aynı mumda stop önceliğini, ücret ve yuvarlamayı, satış teyidini ve yeniden giriş kilidini kapsıyor. Linux masaüstünde canlı verilerle arayüz kontrol edildi. Windows x64 dosyası çapraz derlendi. Windows üzerinde veya gerçek parayla denenmedi.

Kaynak arşivinde check32.rs ham testi ve iki ayrı geçmiş kontrolünü çalıştırır. Test31.md içindeki legacy31.py ile alınmış veri ve Cargo bağımlılıkları gerekir. scalp32.csv standart çıktı, gates32.csv hata akışına basılan piyasa başına geçen sinyal sayısıdır.
