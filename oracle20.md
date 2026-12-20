# Freqtrade ile işlem karşılaştırması

Yedi20 içindeki `sample` profili ve [Freqtrade 2026.11](https://github.com/freqtrade/freqtrade/tree/2026.11) aynı 21 işlemi üretti. Her işlemin açılış zamanı, kapanış zamanı ve çıkış nedeni iki uygulamada da aynıydı. En büyük mutlak fiyat farkı 4,66 × 10⁻¹⁰, net getiri oranındaki en büyük fark 3,94 × 10⁻⁹ oldu. Her iki fark da 10⁻⁸ test toleransının altında kaldı.

| 5 dakikalık seri | Freqtrade | Yedi20 |
|---|---:|---:|
| BTC/TRY | 4 | 4 |
| ETH/TRY | 2 | 2 |
| SOL/TRY | 3 | 3 |
| XRP/TRY | 3 | 3 |
| BNB/TRY | 2 | 2 |
| DOGE/TRY | 3 | 3 |
| Sentetik | 4 | 4 |

## Yöntem

`parity_bt20.py`, `reference14.json` dosyasındaki yedi seriyi ayrı ayrı okur. Her seride 1.000 mum bulunur. Python tarafı özgün `SampleStrategy` ile göstergeleri ve sinyalleri üretir, ardından Freqtrade’in `Backtesting.backtest` işlevini çalıştırır. JavaScript tarafı aynı ham mumlardan `engine.js` ve `backtest.js` ile bağımsız sonuç üretir. Dosyadaki önceden hesaplanmış sinyaller kullanılmaz.

İlk 200 mum ısınma için ayrıldı. Her iki yönde %0,15 komisyon, aynı anda en fazla bir spot pozisyon ve her seri için ayrı bakiye varsayıldı. Python testinde 100.000 TL sanal bakiye, 1.000 TL emir tutarı, fiyatta 10 ve miktarda 12 ondalık basamak kullanıldı. Piyasa bilgileri yerel olarak taklit edildi. Borsaya bağlanılmadı, emir gönderilmedi.

## Sınırlar

12 işlem getiri eşiğinde, 6 işlem veri sonundaki zorunlu kapanışta, 3 işlem stop ile kapandı. Bu serilerde çıkış sinyaliyle kapanan işlem görülmedi. Karşılaştırma, borsanın fiyat adımlarını, emir defterini, kısmi gerçekleşmeleri veya Yedi’nin özel OCO profilini doğrulamaz. Bu sonuçlar stratejinin kârlılığını ölçmez.

## Tekrar çalıştırma

Node.js ve Freqtrade 2026.11 bağımlılıklarıyla, `work/Yedi` dizininde `../py14/bin/python parity_bt20.py` çalıştırılır. Betik `../freq14` altında 2026.11 kaynak ağacını, yanında `reference14.json` ve `Yedi20` dizinini bekler. İşlem sayısında, zamanlarda, nedenlerde veya tolerans sınırlarında uyuşmazlık halinde hata verir.
