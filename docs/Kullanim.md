# Windows’ta kullanım

[İndirme sayfasında](../downloads/Yedi35-Windows.zip) **Download raw file** seçeneğini kullanın. Özel depoya erişim için GitHub hesabınızla oturum açın. Çalıştırılabilir dosya dijital imzasızdır. Windows güvenlik ayarlarını devre dışı bırakmayın. OpenGL destekli bir ekran sürücüsü gerekir.

Windows PowerShell’de indirdiğiniz klasörde aşağıdaki komutu çalıştırıp sonucu [SHA-256 kaydıyla](../downloads/SHA256.txt) karşılaştırabilirsiniz.

```powershell
Get-FileHash .\Yedi35-Windows.zip -Algorithm SHA256
```

Güncellemeden önce eski sürümde yeni alışları durdurun ve borsadaki açık emirleri kontrol edin. V22 ve sonrası yerel kayıt klasörünü paylaşır. Aynı anda iki sürüm çalıştırmayın. Eski bir sürüme dönerken açık pozisyon ve piyasa eşleştirmesi sorunları oluşabilir.

## Plan ve takip

- **Planım** ekranında en fazla altı TRY paritesi seçebilirsiniz. 500 TL ve beş piyasa seçildiğinde piyasa başına 100 TL ayrılır. Bu bir üst sınırdır. Risk limiti, miktar adımı veya derinlik nedeniyle daha azı kullanılabilir.
- **Tüm TRY pariteleri → Bütçeye uygun** tek piyasaya ayrılacak bütçeyi esas alır. Çoklu seçimde her payı ayrıca kontrol edin. Borsa emir sınırları değişebilir.
- **Test geçmişi → Portföy** aynı parayı her strateji için ayrı ayrı sınar. Miktar filtresi başlangıçta açıktır. Kapatırsanız kesirli alım satım varsayılır. Küçük bütçede gerçekleşemeyecek sonuçlar görebilirsiniz.
- **İşlemler → Bütçe testi** hızlı modlarda kapanan işlemlerin fiyat etkisini, komisyonunu ve satılamayan kalıntısını ayırır. Açık pozisyonlar varsa toplam tahmin kapanan işlemlerden farklıdır.
- **Sert düşüş** ve **Ani ivme** yalnızca analiz içindir. Geçmişte bir işlemin kârlı olması canlı işlem yetkisi sağlamaz.

## Hesap ve güvenlik

Analizde API anahtarı gerekmez. Bakiye okumak için Binance TR anahtarını ve gizli anahtarını yalnızca yerel bağlantı ekranına girin. Önce salt okuma izni kullanın. Anahtarlar uygulama kapandığında saklanmaz. Bağlantı kurulmazsa izinleri, IP kısıtlamasını ve sistem saatini kontrol edin. 418 veya 429 yanıtında gösterilen süreyi bekleyin.

Gerçek işlem ayrı onay ister. Uygulama aynı anda en fazla iki pozisyon ve saatte altı alım denemesi için tasarlanmıştır. İki zarardan sonra bir saat bekler. İşlem başına %0,5 ve günlük %2 hedeflenen risk sınırları kesin kayıp tavanı sağlamaz. Alış ve koruyucu satış ayrı isteklerdir. Arada bağlantı kesilirse pozisyon korumasız kalabilir. **Durdur** yeni alışları engeller. Açık emirlerin ve gerçekleşen miktarların durumunu borsada doğrulayın.

[Risk bildirimi](../DISCLAIMER.md) · [Güvenlik](../SECURITY.md)
