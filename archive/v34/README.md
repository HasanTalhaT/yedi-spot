# Yedi 34 • Bir dakikalık spot işlem araştırması

**Deneysel sürüm. Gerçek parayla kullanımı önerilmez.** Önceki scalping modeli 30 günlük ham testte altı piyasada da zarar etti. Canlı moddaki ek maliyet kontrolü girişleri çok sık engelleyebilir. Geçmiş test onayı gelecek getiriyi garanti etmez.

## V34 • Hesap bağlantısı ve maliyet testi

Yeni sürümde 48 senaryodan 39 tanesinde işlem kapanmadı, kalan 9 senaryo zarar etti. Önce yalnızca analiz kullanın. [Karşılaştırma ve sürüm notları](Test34.md)

## V33 • Mikro TL

**Açık emir varken eski sürüme dönmeyin.** Piyasa alanları değiştiğinde V32 ve önceki sürümler yeni coin sıralamasını okuyamaz.

Planım → Tüm TRY pariteleri → Bütçeye uygun → Tek seç yoluyla küçük bütçeyi tek pariteye ayırabilirsiniz. Altı alanı değiştirebilir, seçili piyasaların geçmişini otomatik test edebilirsiniz. Bütçe testi İşlemler ve Test geçmişi ekranlarındadır. API bağlantısı, 48 karşılaştırmanın sonuçları ve kaynaklar için Test33.md dosyasına bakın.

## Windows x64

1. Eski botunuzun yeni emirlerini durdurun. Borsadaki emirleri ve pozisyonları kontrol edin. V34, V33, V32, V31, V30, V29, V28, V27, V26, V25, V24, V23 ve V22 ile aynı yerel günlüğü kullanır. V21 ve öncesini içe aktarmaz. V34 ile işlem yaptıktan sonra eski sürümlere dönmek yeni risk kayıtlarını silebilir. İki sürümü aynı hesapta eşzamanlı çalıştırmayın.
2. ZIP'in tamamını çıkarın. Windows 10/11 x64 üzerinde Yedi34.exe dosyasını çalıştırın. Dosya dijital imzasızdır. Güvenlik ayarlarını devre dışı bırakmayın. Grafik sürücüsünün OpenGL desteği gerekir. Rust, Go, Python, WebView2 veya yerel sunucu kurulmaz.
3. Hesap bağlamadan **Başlat** düğmesini kullanın. Bütçe, seçili TRY piyasalarına kuruş düzeyinde eşit paylaştırılır. Varsayılan beş piyasa için 500 TL, piyasa başına 100 TL demektir. Aynı anda en çok iki pozisyona izin verilir. Strateji veya bütçe değişince analizi tekrar başlatın.
4. **Test geçmişi → Parite testi** ile son üç günün sonuçlarını görün. 120 ısınma mumu ve 4.320 test mumu tamamlanana kadar bekleyin. Önce fiyatlar, ardından geçmiş yüklenir. Saatler TSİ'dir.
5. **Durdur** yeni otomatik alımları keser. Gönderilmiş emirleri iptal etmez. Hesap bağlı ve uygulama açıkken emir izleme sürer. Borsada oluşmuş satış emirleri uygulama kapansa da kalabilir. Açık emirleri doğrudan borsada doğrulayın.

**Portföy** görünümü seçili piyasaları tek bütçede birleştirir. Her satır aynı bütçeyle ayrı bir strateji denemesidir. Mavi yazı seçili stratejiyi gösterir. Ücret, net sonuca zaten yansımış tahmini komisyondur. Açık test pozisyonları son kapanıştan tahmini maliyetler düşülerek değerlenir. Stres sütunu daha yüksek ücret ve kayma varsayar. Bu görünümde canlı giriş elemesi yoktur. Otomatik strateji değişimi yapılmaz.

### Yeni arayüz

- **Planım** ekranında bütçe, piyasalar ve stratejiyi seçin. Başlat yalnızca analizi etkinleştirir. Gerçek işlem anahtarı ayrı bir onay penceresi açar. Analiz modunda yeni emir gönderilmez. Durdur mevcut emirleri iptal etmez.
- Üst çubuktaki duraklat simgesi yalnızca dekoratif animasyonu durdurur. Analizi veya gerçek işlemleri durdurmak için Durdur düğmesini kullanın.
- **Piyasalar** sayfasında bir parite seçin ve grafiğin üzerinde gezinin. 30 dakika, 1 saat ve 3 saat seçenekleri görünür süreyi değiştirir. Her mum bir dakikalıktır.
- **İşlemler** bölümünde risk payı, izlenen pozisyonlar ve giriş engelleri görünür.
- **Test geçmişi** son üç günlük hareketli pencereyi gösterir. Kalıcı test arşivi değildir. Test27.md yeni stratejilerin karşılaştırmasıdır.
- Inter yazı tipi SIL OFL 1.1 ile dağıtılır. Lisans metni OFL.txt içindedir.

### V32 • Scalping · Kâr al

- Yeni kurulumda Scalping ilk sıradadır. Önceden kaydedilmiş plan değişmez. Planım ekranındaki strateji listesinden seçilebilir. Başlat analiz yapar. Canlı emirler ayrı onay gerektirir. Test32.md içindeki 30 günlük sonuçlar altı piyasada da zararlı olduğu için gerçek para önerilmez.
- Bir dakikalık kapanışta son üç mumun tepesinin hacimle aşılması aranır. EMA 9, EMA 21 üzerinde olmalı ve EMA 21 yükselmelidir. Son 10 dakikanın en az dokuzunda işlem ve en az %0,60 aralık gerekir. Hacim son 20 mum ortalamasının en az 1,3 katı olmalıdır. RSI 78 üzeri veya tek mumda %0,40'tan hızlı yükseliş elenir.
- Onaylı alıştan sonra %0,40 tahmini net hedef ve %0,35 stop, %0,65 stop limitiyle borsaya bağlı satış olarak gönderilir. Süreye bağlı zorunlu satış yoktur. Satış borsada gerçekleşebilir, uygulama açık pozisyonu yaklaşık altı saniyede bir sorgular. Kârla kapanış teyidinden sonraki ilk yeni dakika kapanışında aynı piyasa tekrar değerlendirilebilir. Stop veya zarar sonrası o piyasada 15 dakika beklenir.
- İşlemler sayfasındaki Scalping döngüsü ve Piyasa kontrolü bölümleri tarama, satış takibi ve geçmiş test engellerini gösterir. Risk kuralları, en fazla iki açık pozisyon ve saatte altı deneme sınırı korunur.

### V31 değişiklikleri

- İşlem planına **Şok dönüşü** ve **Teyitli tepki** eklendi. İkisi de yalnızca analiz yapar. Uzun dönem sonuçları Test31.md ve study31.csv içindedir.
- **Test geçmişi → Portföy** ekranında miktar adımı ve %98 satış koşulu seçeneği açılabilir. Kapalıyken kesirli miktarlar kullanılır. Açıkken seçili stratejinin miktar nedeniyle atladığı giriş sayısı görünür. Sıfır kapanış kârlılık kanıtı değildir.
- Mevcut canlı stratejiler, risk sınırları ve API işlem izinleri değiştirilmedi.

### V30 değişiklikleri

- **İşlemler → Piyasa kontrolü** son defter güncellemesinin bilgisayara gelişinden beri geçen süreyi, alış ve satış arasındaki farkı, mum sayısını ve sinyal durumunu gösterir. Fiyat yaşı 2,5 saniyeyi geçince makas gizlenir. Yeni kapanış yalnızca dakikanın ilk 20 saniyesinde değerlendirilir.
- Stop ve hedef emri yeniden doğrulanana kadar açılışta koruma uyarısı görünür. Son başarılı emir kontrolünün üzerinden 30 saniye geçerse arayüz de teyidi geçersiz sayar. Kısmi veya tutarsız gerçekleşmede pozisyon kapanmış sayılmaz. Borsadan miktarı ve iki satış emrini kontrol edin. Uygulama belirsiz emri kendiliğinden tekrar göndermez.
- Borsa istek sınırı verdiğinde hesap ve emir kontrolleri 60 saniye bekler. Yeniden bağlantı alımları otomatik başlatmaz. Beklerken açık pozisyonu borsadan izleyin.
- Plan kaydı geçici dosya üzerinden yapılır. Günlük eksik veya bozuksa ya da sadece yarım kayıt kalmışsa yeni emirler kilitlenir. Uygulamayı kapatın, Yedi22 klasörünün yedeğini alın ve borsayla kayıtları karşılaştırın. Günlüğü silerek kilidi kaldırmayın.
- Alış gerçekleşmesiyle bağlı satışın kabulü arasında korunmasız bir süre vardır. Kesinti bu aralığa denk gelirse borsadan müdahale gerekebilir. Stop limit emri fiyat atlamasında dolmayabilir. Test30.md sınırları açıklar.

### V29 değişiklikleri

- **Test geçmişi → Sinyal sonrası → Maliyet senaryosu** bölümünde ücret ve kayma her işlem yönü için ayrı ayrı yüzde olarak girilir. Bağlı hesapta doğrulanmış TRY komisyonu varsa hesap seçimi iki oran arasından yüksek olanı kullanır. Oran doğrulanamazsa ekranda elle seçilen ücret geçerlidir. Sıfırla düğmesi manuel %0,15 ücret ve %0,05 kaymaya döner. Sadece senaryo satırı güncellenir. Kartlar, standart CSV sonuçları ve canlı emir koşulları sabit kalır.
- Bakiye sorgusu başarısızsa veya 45 saniyeden eskiyse tutar gizlenir. Hesabım kısmından yenileyin. Hesap sorgusu hataya düşse bile bağlı oturumun açık emirlerini sorgulama girişimi sürer. Borsa istek sınırını bildirirse o turdaki ilave sorgular kesilir.
- Bir paritenin emir durumu belirsizse diğer pozisyonların kontrolü sürer. Hata yeni otomatik girişleri durdurur. Borsadaki açık satışları doğrudan doğrulayın. Uygulama kapalıyken veya ağ yokken yerel izleme yapılamaz.
- WebSocket emir defterinin kapanış teyidinden daha eski olduğu durumda alım engellenir. Eksik geçmişin indirilmesi başarısız olursa ilgili piyasa ve hata gösterilir.
- Sinyal ölçümleri pencere çiziminden ayrı bir iş parçacığında yürür. Uygulama açık olmalıdır. Uyku veya ağ kesintisi nedeniyle zamanında alınamayan fiyatlar eksik sayılır. Canlı takipte sayı seçili strateji ve seçili piyasaları kapsar. CSV bütün arşivi içerir.

### Sinyal sonrası

**Planım → Başlat** analizini açın. **Test geçmişi → Sinyal sonrası** altında 1, 5, 15 ve 60 dakika kartlarına tıklayın. Seçili strateji ve piyasalara göre ortalama fiyat değişimi ile iki maliyet senaryosu gösterilir.

- **Son 3 gün** kapanmış dakikalık mumlarla hesaplanır. Veriler hesap bağlamadan yüklenir.
- **Canlı takip** analiz açıkken yeni sinyal kaydeder. Yalnızca WebSocket kapanışı teyit edilen sinyallerde, kapanışı takip eden ilk 20 saniyede geçerli fiyat görülürse kayıt açılır. Veri güncel değilse sinyal ölçüme alınmaz. Sonraki fiyatlar arşivden uydurulmaz. Durdur yeni ölçümleri keser. Başlamış ölçümler uygulama açıkken tamamlanır. Uygulama kapalıyken kaçırılan ölçümler sonraki açılışta eksik sayılır.
- Son 2.000 kayıt tüm stratejiler için ortak olarak `%LOCALAPPDATA%\Yedi22\sinyal28.json` dosyasında tutulur. **Canlı veriyi CSV’ye aktar** tüm kayıtları aynı klasöre yazar. UTC zamanları milisaniyedir. Canlı ölçümler gerçek hesap kârı değildir. CSV ve yerel arşiv finansal veri içerebilir.
- Hipotetik sabit süreli çıkışlar hedef, stop ve portföy kısıtlarından bağımsızdır. Net ve brüt sütunları yüzde cinsindendir. Yöntem ve dönem sonuçları Test28.md dosyasındadır.

### Neden bekliyor?

Test geçmişi → Neden bekliyor? ekranında tüm seçili piyasalar veya tek bir piyasa için son üç günü inceleyin. Her piyasa için 120 ısınma mumu ve takip eden açılışı bilinen 4.320 karar noktası gerekir. Son mum ayrı gösterilir. Bir dakikada birkaç koşul tutmasa bile yalnızca ilk engel sayılır. Sinyaller açık pozisyon veya hesap kısıtları hesaba katılmadan sayılır. Son test durumu geçmişteki her sinyale uygulanmaz.

Analiz sinyallerinde günlük normal ve stres testlerinin o andaki durumunu gösterir. Gerçek modda diğer kontrollerden geçip geçmiş testlerden birine takılan sinyaller ilgili piyasa ve mum için oturumda bir kez Test engeli olarak kaydedilir. Bu kayıtları İşlemler → Uyarılar altında inceleyebilirsiniz. Düşük hacimli her dakikayı günlüğe yazmak yerine eleme tablosunda sayıyoruz.

### İşlem günlüğü

İşlemler → İşlem günlüğü bölümünde son 2.000 olay en yeniden eskiye sıralanır. Emirler, Kapanışlar, Analiz ve Uyarılar filtrelerini kullanabilirsiniz. Emir kimliğiyle arayarak bir alımın ilişkili satışını bulun. Tümünü CSV’ye aktar seçeneği filtrelerden bağımsız olarak mevcut kayıtların tümünü zaman sırasıyla yazar. Klasörü aç düğmesi Windows'ta kayıt dizinini açar.

- Yerel dosya `%LOCALAPPDATA%\Yedi22\islemler.json` içinde risk durumu ve olaylar birlikte saklanır. CSV aynı klasörde benzersiz bir adla oluşturulur. Geçmişi düzenli arşivlemek için CSV alın. Önceki sürümlerle aynı dizini kullanır. Eski sürüm çalışırsa yeni kayıtları silebilir. V26 öncesinde kapanmış işlemlerin ayrıntıları geri getirilemez.
- Zaman TSİ ile uygulamanın kayıt anıdır. Alış planı henüz borsa onayı değildir. Koruma ve iptal satırlarında miktar ve fiyat planlanan alışı gösterir. Onaylı alış ve satışlarda ortalama gerçekleşme fiyatı gösterilir. Net TL, ücret üst sınırı kullanılarak tahmin edilir. Kalan küçük miktarlar ve gerçek kesintiler için borsa dökümüne bakın.
- Analiz modunda başlatma, elle durdurma ve yeni kapanıştaki uygun sinyal kaydedilir. Bunlar emir değildir. Geçmiş test emirleri, uygulama dışı işlemler ve her fiyat değişimi bu kayda girmez.
- Anahtar ve secret CSV'ye yazılmaz. Yerel günlük bu bilgisayarda kullanılan hesapların finansal verilerini ve emir kimliklerini içerebilir. Dosyalar şifreli değildir. Paylaşmayın.

### Stratejiler

**Çift zaman** yalnızca analiz içindir. Tamamlanmış 5 dakikalık bir düşüş ve tepki mumundan sonra ilk iki kapalı 1 dakikalık mumda önceki tepenin aşılması aranır. Net hedef %1,8, stop %1,4 ve stop limiti %1,9. Üç saat dolduğunda ilk hacimli açılışta çıkış denenir. Test27.md karşılaştırmayı içerir. VWAP teyitli deneyinin ayrıntıları Test26.md içindedir.

**VWAP teyitli** ve **VWAP iz süren** yalnızca araştırma içindir. Birincisi hacim sürekliliği ve güçlü kapanış ister. İkincisi geniş VWAP stratejisine kapanış bazlı bir çıkış ekler. Sonuçlar ve varsayımlar Test27.md dosyasındadır.


- **Mikro trend** EMA 9, 21 ve 60 sıralamasını, önceki mumun kısa ortalamaya geri çekilmesini, önceki tepenin aşılmasını ve 48–72 RSI aralığını arar.
- **Momentum** önceki 20 mumun tepesini aşan kapanış, önceki ortalamanın en az 1,8 katı hacim ve üç dakikada en az %0,15 fiyat artışı arar.
- **Birleşik** iki sinyalden biri oluşursa aynı piyasa ve mum için tek aday üretir.

İlk üç modun ortak koşulları arasında önceki saatte en az %1,4 hareket aralığı, yeterli trend eğimi ve hacim vardır. RSI son 14 fiyat farkının basit toplamlarıyla hesaplanır. Mikro trend ile momentum dakikalık kapanışta değerlendirilir. Bir dakika, pozisyonun tutulacağı süreyi veya işlem sıklığını belirlemez.

**VWAP dönüşü ve VWAP geniş** yalnızca araştırma içindir. İki mod da önceki 60 kapanışın hacim ağırlıklı ortalamasından %0,8 ve iki ağırlıklı standart sapmadan fazla aşağıda kalan kapanışı arar. Son beş mumda 60 mumluk ortalamanın üç katını aşan hacim ve önceki mumun en yüksek fiyatı üzerinde kapanış gerekir. Hedef, tetik ve limit uzaklıkları sırasıyla %2,4 / %2 / %2,5 ve %4 / %2,5 / %3. Bu hedefler saatler sürebilir. Üç günlük test olumlu olsa bile bu iki mod gerçek emir gönderemez.

**Trend ivmesi ve Panik dönüşü** yalnızca analizde çalışır. İlki son 20 dakikanın zirvesini aşan yüksek hacimli kapanışı yükselen ortalamalarla doğrular. İkincisi yaklaşık 20 dakikada en az %1,4 düşüşün ardından hacim artışı ve önceki mum tepesinin geri alınmasını arar. İkisinde de net hedef %1,2, stop %0,65 ve stop limiti %1,1. 45 dakika dolduğunda henüz stop tetiklenmediyse ilk hacimli mumun açılışında kaymalı çıkış modellenir.

### Otomatik risk kontrolleri

- Günün ilk onaylanan bütçesi ve etkin bütçenin küçüğü esas alınır. Bütçeyi artırmak o günün başlangıç riskini yükseltmez. Borsanın fiyat ve miktar adımlarına göre işlem küçültülebilir veya atlanabilir.
- 500 TL örneğinde tahmini risk işlem başına en fazla 2,50 TL, günlük 10 TL. Açık işlemler için stop limitine veya daha düşük güncel alış fiyatına kadar olan tahmini kayıp yeni emir öncesinde ayrılır.
- Arka arkaya iki zararlı kapanış tüm piyasalarda 60 dakika yeni alışları durdurur. Gerçek mod hâlâ açıksa süre sonunda koşullar yeniden değerlendirilir.
- Gerçekleşmiş günlük tahmini kâr bütçenin %1’ine ulaşınca zirveden bütçenin %1’i kadar geri çekilme yeni girişleri kilitler. Örneğin 500 TL bütçede +6 TL'den +1 TL'ye düşüş. Günlük zarar ve kâr koruması güncel açık zararları da dikkate alır. Gün değişiminde (TSİ) yeniden onay gerekir.
- Bunlar yalnızca bu yerel günlüğün izlediği işlemler için geçerlidir. Kilit mevcut pozisyonları piyasa emriyle kapatmaz. Bağlantı kesilirse yerel izleme aksar. Koruyucu satışları borsada kontrol edin.

### Bekleme nedenleri

**1 sa aralık < %1,4** son 60 mumun en yüksek ve en düşük fiyatları arasındaki hareketin küçük olduğunu belirtir. **Geçmiş eksik** için interneti, saat ayarını ve veri sağlayıcısının erişimini kontrol edin. **WebSocket bağlanıyor** uzun sürerse güvenlik duvarı, HTTPS vekil sunucusu ve borsa erişimini kontrol edin. İstemci otomatik yeniden bağlanır. HTTP CONNECT ile kimlik bilgisi gerektirmeyen HTTPS_PROXY desteklenir. Güncel WebSocket kapanışı veya taze defter yoksa REST ile mum analizi sürebilir, yeni gerçek giriş yapılmaz.

### Hesap ve gerçek işlemler

API bağlantısı isteğe bağlıdır. Önce salt okuma kullanın. Daha önce paylaşılan anahtarları iptal edin. IP kısıtlaması uygulayın. Para çekme ve transfer yetkisi vermeyin. HMAC anahtarları ayar dosyasına yazılmaz. Plan ve emir günlüğü Windows'ta %LOCALAPPDATA%\Yedi22 altındadır. Günlükte anahtarın özeti, emir referansları ve finansal veriler bulunur. Bu dosyaları paylaşmayın. Uygulama yeniden başlatıldığında gerçek alım kapalıdır. Önceki emirleri izlemek için aynı hesaba aynı anahtarla yeniden bağlanmak gerekir.

Gerçek işlem seçimi ayrı bir onay gerektirir. Canlı mod için WebSocket, yeterli bakiye, işlem yetkisi, doğrulanmış TRY komisyonu, son üç günde en az üç kapanış, pozitif net sonuç, en fazla %2 düşüş ve test sonunda açık pozisyon bulunmaması gerekir. Aynı üç günlük testin yön başına %0,30 ücret ve %0,15 kayma ile de geçilmesi gerekir. Girişte defter yaşı en çok 2,5 saniye, makas en çok %0,10 ve kapanıştan itibaren süre en çok 20 saniyedir. Ayrı fiyat doğrulaması için OKX TR kullanılır. Paritede açık emir, emir adımları, miktar, derinlik, ikinci fiyat ve risk kontrolleri alımı engelleyebilir.

Saatte en çok altı otomatik alım denemesi yapılır. Giriş FOK limit, çıkış iki bağlı satış emridir (OCO). Birleşik, Mikro trend ve Momentum için yaklaşık komisyon sonrası hedef %0,26, stop tetikleyicisi %0,45 ve stop limit fiyatı girişin %0,90 altındadır. Miktar ve fiyat adımları sonucu değiştirir. Pozisyon için sabit süreli çıkış yoktur. Stop-limit fiyatı atlanabilir. Alım gerçekleşip satış koruması reddedilebilir. Belirsiz yanıtta aynı alım yeniden gönderilmez. Borsadan kontrol edin. Günlük tahmini %2 kayıp eşiği yeni girişleri keser, toplam kaybı sınırlama garantisi vermez. Tahmini sonuçlar ücret üst oranına dayanır. Gerçek bakiye ve gerçekleşmeleri borsadan doğrulayın.

### Kapsam ve kaynak

Yedi 34 bağımsız bir Rust uygulamasıdır. V21'in beş dakikalık stratejileri, manuel emir sayfası ve eski test arşivi bu sürümde yoktur. Hummingbot'un veri sağlayıcı, strateji ve emir yöneticisi ayrımından esinlenilmiştir. Hummingbot çalıştırılmaz. Resmî borsa istemcisi değildir.

- [Hummingbot Strategy V2](https://hummingbot.org/strategies/v2-strategies/)
- [Hummingbot Position Executor](https://hummingbot.org/strategies/v2-strategies/executors/positionexecutor/)
- [Binance TR API](https://www.binance.tr/apidocs/) — Kline/Candlestick Streams, Partial Book Depth Streams, New Order, New OCO, Account Information

Rust 1.90 ve Cargo.lock ile Windows'ta `cargo build --release --locked`, test için `cargo test --locked`. Linux'ta yerel arayüz için `cargo run --locked -- --ui`, hesapsız 90 saniyelik akış testi için `cargo run --locked -- --feed`. Araştırma paketini kaynak dizinine açtıktan sonra Linux üzerinde `cargo run --release --locked -- --forward > replay.csv` ile araştırmayı tekrarlayabilirsiniz. Windows paketi x86_64-pc-windows-gnu hedefiyle derlendi.
