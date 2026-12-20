# Yedi

Windows için yerel çalışan, Türkçe arayüzlü bir spot piyasa analizi ve otomatik işlem deneyi. JavaScript stratejileri değerlendirir. Go, WebView2 penceresini ve borsa bağlantılarını yönetir.

> [!WARNING]
> **Deneyseldir. Yatırım tavsiyesi içermez.** Test edilen altı stratejinin tamamı her iki tarih aralığında da standart maliyetlerle zarar etti. Gerçek işlem seçeneği borsaya bağlayıcı emirler iletebilir. Kaybınız ayırdığınız tutarın tamamına ulaşabilir. Önce [risk ve sorumluluk metnini](DISCLAIMER.md) okuyun.

![Hesap bağlanmadan açılan Yedi işlem planı](docs/plan.png)

## Hesap bağlamadan deneyin

1. Uygulamayı açın. **Gerçek parayla işlem** seçeneğini kapalı bırakın. Analiz için API anahtarı gerekmez.
2. **Planım** ekranında bütçe ve piyasaları seçin. Örneğin 500 TL ve beş piyasa seçerseniz her birine 100 TL ayrılır. Bu hesaplama para transferi yapmaz.
3. **Başlat** ile analizi çalıştırın. **Neden?** son kararı açıklar. **Test geçmişi** güncel sonuçları ve sabit araştırma örneğini ayrı gösterir.

Uygulama açık ve bilgisayar uyanıkken arka plan testi yaklaşık 15 dakikada bir son 30 günü inceler. Fiyat verileri internetten alınır. Kayıtlar cihazdaki WebView2 profilinde kalır. Uygulama, piyasa verisi için Binance ve OKX TR servislerine, hesap ve emir işlemleri için Binance TR API’sine bağlanır.

## Emirler ve sınırlar

- Gerçek emirler için desteklenen borsa hesabı, spot işlem yetkisi, gerçek işlem seçimi ve oturum onayı gerekir. Araştırma profilleri Akış, Dalga ve 4 saatlik kanal otomatik emir seçiminden hariçtir.
- Otomatik plan en fazla iki eşzamanlı pozisyon izler. Botun hesapladığı günlük zarar bütçenin %2’sine ulaştığında yeni otomatik alımlar kilitlenir. Gerçek kayıp bu eşiği aşabilir.
- **Durdur** yeni otomatik alımları keser. Gönderilmiş emirleri iptal etmez ve pozisyonları kapatmaz. Bağlantı kesilirse emirleri ve koruyucu satışları doğrudan borsadan doğrulayın.

## Geçmiş testler

500 TL ortak bütçe, beş TRY piyasası ve beş dakikalık mumlarla yapılan kesintisiz portföy deneyinde en düşük kayıp Akış profilindeydi.

| Dönem (UTC) | Standart maliyet | Yüksek maliyet |
|---|---:|---:|
| 1 Temmuz – 27 Aralık 2025 | −%2,67 | −%7,32 |
| 1 Ocak – 30 Kasım 2026 | −%3,84 | −%6,60 |

Bu deneyde canlı giriş onayı ve günlük kilit uygulanmadı. Mumlar saniyelik emir gerçekleşmesini göstermez. [Yöntem ve altı stratejinin sonuçları](Test20.md).

## Windows x64 için derleme

Go 1.26.12 ve Microsoft Edge [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) gerekir. Depo kökünde PowerShell açın.

```powershell
cd Yedi20
go test .
go build -buildvcs=false -trimpath -ldflags="-s -w -H windowsgui" -o Yedi20.1.exe .
.\Yedi20.1.exe
```

Çalıştırmak için Python veya Node.js kurulumu gerekmez. Linux derlemesi yalnızca yerel arayüz testleri içindir. Gerçek anahtarlarla kullanmayın.

### Çevrimdışı JavaScript kontrolleri

Depo kökünde Node.js 24 ile çalıştırın.

```sh
node --test bars20.test.cjs Yedi20/*.test.cjs
node parity20.cjs
```

Herkese açık sürümde gösterge karşılaştırması sentetik seriyle yapılır. Çıkış testlerinde 1.536 senaryo bulunur. Ham piyasa arşivleri, kişisel hesap kayıtları ve çalıştırılabilir dosyalar bu depoya dahil edilmez.

## Belgeler ve lisans

[Kullanım kılavuzu](Yedi20/Kilavuz.txt) · [Güvenlik](SECURITY.md) · [Sorumluluk reddi](DISCLAIMER.md) · [Üçüncü taraf bildirimleri](Yedi20/Lisanslar.txt)

[GPL-3.0-only](LICENSE) kapsamında dağıtılır. [Freqtrade](https://github.com/freqtrade/freqtrade) projesinin bazı bileşenleri JavaScript’e uyarlanmıştır. [Kaynak sürüm, değişiklikler ve kapsam](Test14.md). Yedi bağımsız bir projedir. Binance TR, OKX veya Freqtrade ile resmî bir ortaklığı yoktur.
