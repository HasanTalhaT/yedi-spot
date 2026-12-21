# Geliştirme ve doğrulama

Uygulama Rust 1.90 ile derlendi. Kaynak dizininde aşağıdaki komutları çalıştırın. Windows x64 için Rust MSVC araçları veya Linux üzerinde MinGW ve ilgili Rust hedefi gerekir.

```sh
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-gnu
```

Windows paketi çapraz derlenmiştir. Arayüz Linux üzerinde sınandı. Windows üzerinde çalıştırılmadı. Gerçek emir gönderilmedi.

## Linux’ta araştırma sonuçlarını tekrarlama

Komutları depo kökünden çalıştırın. İlk test yalnızca paketteki piyasa verisini okur. İkinci bölüm çok sayıda büyük piyasa dosyası indirir. Python 3, curl, unzip ve sha256sum araştırma için kullanılır. Windows uygulaması bunları gerektirmez.

```sh
cargo run --locked -- --replay34 > /tmp/small.csv
diff research/results/check35.csv /tmp/small.csv

python3 research/tools/fetch31.py 2024 2025 2026
python3 research/tools/legacy31.py
sha256sum -c research/results/archive31.sha256
sha256sum -c research/results/data.sha256
python3 research/tools/screen35.py > /tmp/screen.csv
cargo run --locked -- --study35 > /tmp/study.csv
diff research/results/study35.csv /tmp/study.csv
```

Veri özetleri uyuşmuyorsa sonuçların birebir aynı olması beklenmez. Geçmiş sürümlerin araç ve raporları yazıldıkları tarihteki yolları kullanabilir. [V34 kaynakları](https://github.com/HasanTalhaT/yedi-spot/tree/a284e7576091c9b374075acaf59736ea6fc4f49a) eski dizilimle korunmuştur.
