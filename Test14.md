# Yedi 14 • JavaScript motoru ve doğrulama

Kaynak [Freqtrade 2026.11](https://github.com/freqtrade/freqtrade/tree/5defb92b6064de80c19c197f7d7668015118f4ba) · Freqtrade Team · GPL-3.0-only. JavaScript uyarlaması ve Yedi bağlantıları 20 Aralık 2026 tarihinde değiştirildi. Freqtrade projesinin resmî dağıtımı değildir.

## Aktarılan bölümler

| Kaynak dosya | Yedi 14 | Kapsam |
|---|---|---|
| freqtrade/templates/sample_strategy.py | engine.js | Spot uzun yönlü giriş ve çıkış, RSI 14, TEMA 9, tipik fiyatın 20 dönemlik orta bandı |
| freqtrade/strategy/interface.py, persistence/trade_model.py | engine.js | Sinyal önceliği, stop, komisyonlu getiri ve süre eşikleri |
| freqtrade/optimize/backtesting.py | backtest.js | Tek spot paritede kapanmış mum sonrası giriş, stop ve getiri eşiği, test sonu kapanışı |
| freqtrade/plugins/protections ve plugins/pairlist/SpreadFilter.py | protect.js | Bekleme, sık stop, düşük parite getirisi, getiri oranları üzerinden gerileme, alış-satış farkı |
| Binance TR entegrasyonu | spot.js, stream.js, scalp.js, main.go | Yerel bütçe, imza, defter, FOK, isteğe bağlı OCO, risk kilitleri ve panel |

JavaScript sürümü seçili strateji ve spot işlevlerini içerir. Python eklentileri, diğer borsalar, kaldıraç, short, FreqAI, Hyperopt, Telegram, web API ve Freqtrade veritabanı taşınmadı. Binance TR, kullanılan CCXT'de ayrı bir borsa sürücüsü olarak bulunmadığı için Yedi'nin bağlantısı korundu. Giriş ve çıkış emirlerinde orijinal GTC ve piyasa emri yerine Yedi'nin FOK limitleri kullanılır. Fiyat teyidi, adım, bakiye, bekleme ve derinlik kuralları nedeniyle gerçek işlemler birebir örtüşmeyebilir.

## Doğrulama

- Orijinal Python SampleStrategy ile aynı 6.000 gerçek ve 1.000 sentetik mumda tüm uzun giriş ve çıkış işaretleri eşleşti. Gerçek seride 39 alış sinyali, sıfır gösterge çıkışı vardı. Çıkış koşulunu da kapsamak için ayrı sentetik seride 17 giriş ve 1 gösterge çıkışı sınandı. Bunlar emir sayısı değildir.
- RSI, TEMA ve orta bant için en büyük mutlak fark 0,000000001’den küçüktü. Kesilmiş serilerde önceki kararlar değişmedi.
- Orijinal IStrategy.should_exit ve Trade hesaplarıyla oluşturulan 1.536 çıkış senaryosunda öncelik ve sonuç eşleşti. 14 koruma ve geçmiş test birim testi geçti. Tüm Freqtrade arka test motoruyla birebir sonuç eşitliği doğrulanmadı.
- Chromium/Linux üzerinde canlı halka açık veri ile panel ve iki geçmiş test çalıştırıldı. İmzalı isteklerde yalnızca taklit borsa yanıtlarıyla yerel kâr çıkışı, OCO, pozisyon sınırı, V13 bütçe dağıtımı ve kayıp emir yanıtı sınandı. Windows x64 ikilisi çapraz derlendi. Gerçek para ve Windows üzerinde uçtan uca test yapılmadı.

## Kaydedilen 5 dakikalık mumlarda karşılaştırma

Her parite için 20 Aralık 2026 04.49 UTC sonunda biten son 1.000 mum kullanıldı. İlk 200 mum gösterge hazırlığı içindir. Tek yön maliyet %0,15 varsayıldı. Her işlemde aynı paritenin önceki işlemden kalan sermayesi kullanılarak kapanan işlemlerin bileşik getirisi hesaplandı.

| Parite | Sample kapanış | Sample getiri | Son durum | OCO kapanış | OCO getiri | Son durum |
|---|---:|---:|---|---:|---:|---|
| BTC/TRY | 4 | 2,238% | Kapalı | 5 | -0,472% | Açık |
| ETH/TRY | 2 | 0,637% | Kapalı | 3 | -1,472% | Açık |
| SOL/TRY | 3 | 1,394% | Kapalı | 7 | -0,999% | Açık |
| XRP/TRY | 3 | 2,100% | Kapalı | 8 | 0,189% | Açık |
| BNB/TRY | 2 | 0,628% | Kapalı | 5 | -0,171% | Kapalı |
| DOGE/TRY | 3 | 2,148% | Kapalı | 6 | -0,051% | Kapalı |

SampleStrategy dönem sonu açık pozisyonu son açılıştan kapatır. OCO açık kalan pozisyonları hesaba katmaz. Bu nedenle getiri sütunları aynı kapanış varsayımına sahip değildir. Kısa dönemin sonuçları canlı kâr tahmini değildir. Kayma, tetiklenme sırası, anlık likidite, uygulama gecikmesi, bütçe, miktar adımları, piyasa teyidi ve koruma kilitleri bu karşılaştırmada yer almaz. Gerçek kayıp testtekinden yüksek olabilir.
