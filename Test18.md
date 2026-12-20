# Yedi 18 | Otomatik kontroller ve kayıtlar

Ana sayfa yalnızca plan, hesap durumu ve kontrol düğmesini gösterir. Piyasalar, İşlemler ve Test geçmişi yerel uygulamanın ayrı sayfalarıdır. Sayfa değiştirirken oturum ve devam eden test korunur.

## Otomatik çalışma

Uygulama açılınca gerçek para izni verilmeden, hesap anahtarı kullanılmadan geçmiş veri kontrolü başlar. Son kapanan beş dakikalık mumdan geriye 30 gün ve piyasa başına 1.000 hazırlık mumu alınır. Önbellekteki son mum yeni yanıtla karşılaştırılır. Uyuşursa yeni mumlar eklenir. Uyuşmazsa seri yeniden indirilir. Zaman boşluğu ve bozuk fiyatlar reddedilir.

Süre V17’deki bir saatten 15 dakikaya indirildi. Geçici test hatasında yeni alım izni verilmez. Beş dakika sonra yeniden denenir. Hesap yetkisi, önemli bir uygulama hatası veya gerçek işlem oturumunda ağ bağlantısı kaybolursa otomatik alım durur. Bağlantı sağlandıktan sonra açık emirleri kontrol edip yeniden başlatın. Borsa kaynaklı tüm ağ arızaları işletim sistemi tarafından anında fark edilmeyebilir.

Üç adayın seçimi ve maliyet varsayımları Test17.md içinde açıklanmıştır. Yeni sürümde otomatik testin çalışması alım yapılacağı anlamına gelmez. Eşikler geçilmeden ve kullanıcı gerçek işlem izni vermeden alım başlatılmaz. İşlem sınırı aynı anda iki açık pozisyon ve saatte altı giriş denemesidir. Satış emri gerçekleşmeyebilir.

## Cihazdaki geçmiş

- Otomatik testlerin planı, maliyeti, tarihleri, strateji sonuçları ve bekleme kararı yerel IndexedDB içinde saklanır. Test indirirken alınan hatalar da kaydedilir. Kullanıcının iptal ettiği testler tamamlanmış sonuç sayılmaz.
- Ayrıntılı manuel portföy testlerinin ölçümleri ve simüle emirleri saklanır. Ham fiyat akışı ve kimlik bilgileri rapora yazılmaz. Hesap ile ilgili oturum bilgilerinin nerede tutulduğu Kilavuz.txt içinde açıklanmıştır.
- V15’in 30 senaryosunun özeti ve V17’nin 11 tarihsel penceresi ayrıca paketlenmiştir. Önceki cihazda kaydedilmeyen kişisel testler geri getirilemez. V18 kayıtları açıktaki Windows kullanıcı profilinde tutulur. Kayıtlar şifreli arşiv değildir.
- Zamanlayıcı, hata sonrası yeniden deneme ve duraklatma testlerinde saat ilerletilerek kontrol edildi. Web arayüzü Linux üzerinde Chromium ile denendi. Bağlantı ve gerçek emir senaryolarında hesap ve borsa yanıtları taklit edildi. Windows WebView2 ve gerçek hesapta emir gönderimi sınanmadı.

Yedi 18, 20 Aralık 2026 tarihinde değiştirilen JavaScript ve Go uygulamasıdır. Freqtrade kaynak eşlemesi Test14.md ve GPL-3.0-only lisansı COPYING içindedir.
