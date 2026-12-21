# Yedi 30 | Emir takibi ve arıza testleri

## Ne doğrulandı?

- Rust testlerinde 47 test geçti. Yanıt vermeyen borsa, istek sınırı, tutarsız veya kısmi satış, doğrulanmış alışın daha sonra iptal göründüğü durum, günlük yazma hatası ve yeniden başlatma kontrollü girdilerle sınandı. Tam test listesi kaynak arşivindeki test-run.log dosyasındadır.
- Ön kayıt yazılamadığında yeni pozisyon, deneme sayacı ve mum kaydı belleğe eklenmedi. Kapanış kaydedilemediğinde önceki pozisyon korundu. Sonraki başarılı kontrolde kapanış tek kez işlendi.
- Bozuk günlükle ayrı bir veri klasöründe açılış denendi. Yeni emirler kilitlendi ve bozuk dosyanın içeriği değişmedi. Bu kontrol dosyanın bütün olası bozulmalarını saptamaz. Hem asıl dosya hem de geçici dosya silinirse uygulama ilk açılışla farkı anlayamaz.
- Linux masaüstü sürümünde gerçek WebSocket akışıyla ETH, SOL, XRP, BNB ve DOGE için 4.440'ar bir dakikalık mum görüldü. Bir kontrolde DOGE defterinin son güncellemesi 4,3 saniye önceydi. Makas gizlendi ve güncellik uyarısı gösterildi. Başlat ve Durdur işlemleri analiz modunda günlüğe geçti.
- V29 için kaydedilmiş 1.890.000 mum üzerinde 10 strateji, 6 piyasa, 4 ufuk ve 2 dönemden oluşan 480 satır yeniden hesaplandı. CSV dosyası önceki final29.csv ile bayt düzeyinde aynı çıktı. Bu sonuç strateji hesaplarının değişmediğini gösterir. Yeni veya bağımsız bir kârlılık testi değildir.

## Sınırlar

Windows x64 EXE Linux üzerinde çapraz derlendi. Windows üzerinde çalıştırılmadı. Uygulama dışında imzalı ve yalnızca okuma amaçlı hesap sorgusunun yanıt biçimi kontrol edildi. Windows uygulamasıyla gerçek hesap bağlantısı, alış, bağlı satış ve stop gerçekleşmesi denenmedi. Borsada koruma görülmesi stop limit emrinin dolacağını garanti etmez. Bot, doğrulanmamış bir alış veya satış için kendiliğinden ikinci emir göndermez. Koruma uyarısında borsanın kendi ekranından açık emirleri ve mevcut bakiyeyi hemen kontrol edin.

Önceki 80 toplu karşılaştırmada yön başına %0,05 komisyon ve %0,05 kayma varsayımı altında pozitif ortalama bulunmadı. Bu sürümde güvenlik eşikleri gevşetilmedi. Gerçek para kullanımı önerilmez.
