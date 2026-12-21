use super::*;
pub const WINDOWS: [u64; 4] = [1, 5, 15, 60];
pub fn breakeven(stress: bool) -> f64 {
    100. * (1. / (1. + net(1., 1., stress) / 100.) - 1.)
}
pub fn net(entry: f64, exit: f64, stress: bool) -> f64 {
    let (fee, slip): (f64, f64) = if stress {
        (0.003, 0.0015)
    } else {
        (0.0015, 0.0005)
    };
    (exit / entry * (1. - slip) / (1. + slip) * (1. - fee).powi(2) - 1.) * 100.
}
#[derive(Default, Clone, Copy)]
pub struct Summary {
    pub n: usize,
    pub wins: usize,
    pub sum: f64,
    pub gross: f64,
    pub stress: f64,
    pub missed: usize,
}
impl Summary {
    pub fn add(&mut self, a: f64, b: f64) {
        self.gross += (b / a - 1.) * 100.;
        let v = net(a, b, false);
        self.n += 1;
        self.sum += v;
        self.stress += net(a, b, true);
        self.wins += usize::from(v > 0.);
    }
    pub fn combine(&mut self, x: Self) {
        self.n += x.n;
        self.gross += x.gross;
        self.sum += x.sum;
        self.wins += x.wins;
        self.stress += x.stress;
        self.missed += x.missed;
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Point {
    Waiting,
    Missing,
    Seen(u64, f64),
}
impl Sample {
    pub fn symbol(&self) -> &str {
        self.symbol.as_deref().unwrap_or(COINS[self.k])
    }
}
#[derive(Serialize, Deserialize)]
pub struct Sample {
    #[serde(default)]
    pub symbol: Option<String>,
    pub k: usize,
    pub mode: usize,
    pub candle: u64,
    pub ts: u64,
    pub ask: f64,
    pub marks: [Point; 4],
}
#[derive(Default, Serialize, Deserialize)]
pub struct Watch {
    pub entries: Vec<Sample>,
    #[serde(skip)]
    pub error: String,
    #[serde(skip)]
    pub last: u64,
    #[serde(skip)]
    pub dirty: bool,
    #[serde(skip)]
    bad: bool,
}
fn quote(q: Book, t: u64, since: u64) -> bool {
    q.id > 0
        && q.at >= since
        && q.at <= t
        && t - q.at <= 2500
        && q.ask.is_finite()
        && q.bid.is_finite()
        && q.bid > 0.
        && q.ask > q.bid
}
impl Watch {
    pub fn load(dir: &std::path::Path) -> Self {
        let bytes = match fs::read(dir.join("sinyal28.json")) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(_) => vec![],
        };
        if let Ok(s) = serde_json::from_slice::<Self>(&bytes) {
            if s.entries.len() <= 2000
                && s.entries
                    .iter()
                    .all(|x| x.k < 6 && x.mode < NAMES.len() && x.ts < 10000000000000 && x.ask > 0.)
            {
                return s;
            }
        }
        Self {
            bad: true,
            error: "Sinyal arşivi okunamadı. Dosya korunuyor, yeni ölçüm kapalı.".into(),
            ..Default::default()
        }
    }
    fn save(&self, dir: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        let tmp = dir.join("sinyal28.next");
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&serde_json::to_vec(self)?)?;
        f.sync_all()?;
        drop(f);
        fs::rename(tmp, dir.join("sinyal28.json"))
    }
    pub fn update(
        &mut self,
        rows: &[Row; 6],
        plan: Option<&Plan>,
        online: bool,
        dir: &std::path::Path,
    ) {
        let t = now();
        if self.bad || t.saturating_sub(self.last) < 400 {
            return;
        }
        self.last = t;
        self.tick(rows, plan, online, t);
        if self.dirty {
            if self.save(dir).is_ok() {
                self.dirty = false;
                self.error.clear()
            } else {
                self.error = "Sinyal arşivi kaydedilemedi. Disk ve izinleri kontrol edin.".into();
            }
        }
    }
    fn tick(&mut self, rows: &[Row; 6], plan: Option<&Plan>, online: bool, t: u64) {
        for x in &mut self.entries {
            let q = if x.symbol() == coins()[x.k] {
                rows[x.k].book
            } else {
                Book::default()
            };
            for (idx, &m) in WINDOWS.iter().enumerate() {
                if !matches!(x.marks[idx], Point::Waiting) {
                    continue;
                }
                let due = x.ts + m * M;
                if t < due {
                    continue;
                }
                if t > due + 10000 {
                    x.marks[idx] = Point::Missing
                } else if online && quote(q, t, due) {
                    x.marks[idx] = Point::Seen(q.at, q.bid)
                } else {
                    continue;
                }
                self.dirty = true;
            }
        }
        let Some(p) = plan else { return };
        if !online || !p.valid() || t % M > 20000 {
            return;
        }
        for (k, r) in rows.iter().enumerate() {
            let Some(b) = r.bars.last() else { continue };
            if !p.on[k]
                || !r.error.is_empty()
                || r.ws_close != b.t
                || b.t + M != t / M * M
                || !r.sig.allow(p.mode)
                || !quote(r.book, t, (b.t + M).max(r.confirmed_at))
            {
                continue;
            }
            if self.entries.iter().rev().any(|x| {
                x.candle == b.t && x.mode == p.mode && x.k == k && x.symbol() == coins()[k]
            }) {
                continue;
            }
            self.entries.push(Sample {
                symbol: Some(coins()[k].into()),
                k,
                mode: p.mode,
                candle: b.t,
                ts: t,
                ask: r.book.ask,
                marks: [Point::Waiting; 4],
            });
            if self.entries.len() > 2000 {
                self.entries.remove(0);
            }
            self.dirty = true;
        }
    }
    pub fn export(&self, dir: &std::path::Path) -> std::io::Result<PathBuf> {
        use std::io::Write;
        let path = dir.join(format!("Yedi-sinyal-{}.csv", now()));
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let mut csv=String::from("\u{feff}Piyasa;Strateji;Mum UTC ms;Giriş UTC ms;Satış fiyatı;Dakika;Durum;Çıkış UTC ms;Alış fiyatı;Net yüzde;Stres yüzde\r\n");
        let n = |v: f64| format!("{v:.8}").replace('.', ",");
        for x in &self.entries {
            for (i, m) in WINDOWS.iter().enumerate() {
                let data = match x.marks[i] {
                    Point::Waiting => "Bekliyor;;;;".into(),
                    Point::Missing => "Eksik;;;;".into(),
                    Point::Seen(t, b) => format!(
                        "Ölçüldü;{t};{};{};{}",
                        n(b),
                        n(net(x.ask, b, false)),
                        n(net(x.ask, b, true))
                    ),
                };
                csv.push_str(&format!(
                    "{};{};{};{};{};{m};{data}\r\n",
                    x.symbol(),
                    NAMES[x.mode],
                    x.candle,
                    x.ts,
                    n(x.ask)
                ));
            }
        }
        f.write_all(csv.as_bytes())?;
        f.sync_all()?;
        Ok(path)
    }
}
pub type Matrix = [[Summary; 4]; NAMES.len()];
pub fn accumulate(out: &mut Matrix, b: &[Bar], idx: usize, bits: u16) {
    if bits == 0 || idx + 1 >= b.len() {
        return;
    }
    let a = b[idx + 1];
    for m in 0..NAMES.len() {
        if bits & (1 << m) == 0 {
            continue;
        }
        for (i, h) in WINDOWS.iter().enumerate() {
            let Some(z) = b.get(idx + *h as usize) else {
                continue;
            };
            if a.v == 0. || z.v == 0. {
                out[m][i].missed += 1;
                continue;
            }
            out[m][i].add(a.o, z.c)
        }
    }
}
#[cfg(not(windows))]
pub fn study() {
    let end = fs::read_to_string("data/end")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    println!("period,coin,mode,minutes,n,missing,wins,mean_pct,stress_pct,gross_pct");
    for c in COINS {
        let mut all = Vec::new();
        for i in (0..315).rev() {
            let v =
                serde_json::from_slice(&fs::read(format!("data/{c}-{i}.json")).unwrap()).unwrap();
            all.extend(parse_bars(&v, end).unwrap());
        }
        assert_eq!(all.len(), 315000);
        assert!(all.windows(2).all(|w| w[1].t == w[0].t + M));
        for (name, b) in [("early", &all[..60000]), ("late", &all[60000..])] {
            let mut out = Matrix::default();
            for j in 119..b.len() {
                accumulate(&mut out, b, j, diagnostic::mask(signal(&b[..=j])))
            }
            for (m, s) in out.iter().enumerate() {
                for (i, r) in s.iter().enumerate() {
                    let fmt = |v: f64| {
                        if r.n == 0 {
                            String::new()
                        } else {
                            format!("{:.9}", v / r.n as f64)
                        }
                    };
                    println!(
                        "{name},{c},{m},{},{},{},{},{},{},{}",
                        WINDOWS[i],
                        r.n,
                        r.missed,
                        r.wins,
                        fmt(r.sum),
                        fmt(r.stress),
                        fmt(r.gross)
                    )
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> ([Row; 6], Plan, u64) {
        let t = 10 * M + 1500;
        let mut rows: [Row; 6] = Default::default();
        let r = &mut rows[0];
        r.sig.trend = true;
        r.ws_close = 9 * M;
        r.confirmed_at = t - 100;
        r.bars.push(Bar {
            t: 9 * M,
            ..Default::default()
        });
        r.book = Book {
            bid: 99.,
            ask: 100.,
            id: 1,
            at: t,
            ..Default::default()
        };
        (
            rows,
            Plan {
                mode: 1,
                budget: 500.,
                on: [true, false, false, false, false, false],
            },
            t,
        )
    }
    #[test]
    fn no_future_no_duplicate() {
        let (mut rows, p, t) = setup();
        let mut w = Watch::default();
        w.tick(&rows, Some(&p), false, t);
        rows[0].book.at = t - 300;
        w.tick(&rows, Some(&p), true, t);
        assert!(w.entries.is_empty());
        rows[0].book.at = t;
        w.tick(&rows, Some(&p), true, t);
        w.tick(&rows, Some(&p), true, t + 1);
        assert_eq!(w.entries.len(), 1);
        assert_eq!(w.entries[0].ask, 100.);
        rows[0].book = Book {
            bid: 101.,
            ask: 102.,
            at: t + M - 1,
            id: 2,
            ..Default::default()
        };
        w.tick(&rows, None, true, t + M);
        assert!(matches!(w.entries[0].marks[0], Point::Waiting));
        rows[0].book.at = t + M + 1;
        w.tick(&rows, None, true, t + M + 1);
        assert!(matches!(w.entries[0].marks[0], Point::Seen(_, 101.)));
        w.tick(&rows, None, false, t + 5 * M + 10001);
        assert!(matches!(w.entries[0].marks[1], Point::Missing));
    }
    #[test]
    fn restart_export() {
        let (rows, p, t) = setup();
        let mut w = Watch::default();
        w.tick(&rows, Some(&p), true, t);
        let path = std::env::temp_dir().join(format!("watch-{}-{}", now(), std::process::id()));
        fs::create_dir(&path).unwrap();
        w.save(&path).unwrap();
        let mut v = Watch::load(&path);
        v.tick(&rows, None, true, t + 61 * M);
        assert_eq!(v.entries.len(), 1);
        let file = v.export(&path).unwrap();
        let csv = fs::read_to_string(&file).unwrap();
        assert_eq!(csv.matches("Eksik").count(), 4);
        assert_eq!(csv.lines().count(), 5);
        fs::remove_file(file).unwrap();
        fs::remove_file(path.join("sinyal28.json")).unwrap();
        fs::remove_dir(path).unwrap();
    }
    #[test]
    fn round_trip() {
        for stress in [true, false] {
            assert!(net(1., 1., stress) < 0.);
            assert!(net(1., 1. + breakeven(stress) / 100., stress).abs() < 1e-10);
        }
        assert!(breakeven(true) > breakeven(false));
    }
    #[test]
    fn candle_windows() {
        let mut b = vec![
            Bar {
                o: 100.,
                c: 101.,
                v: 1.,
                ..Default::default()
            };
            6
        ];
        b[0].c = 999.;
        b[5].v = 0.;
        let mut m = Matrix::default();
        accumulate(&mut m, &b, 0, 1);
        assert_eq!(m[0][0].n, 1);
        assert!((m[0][0].gross - 1.).abs() < 1e-10);
        assert_eq!(m[0][1].missed, 1);
        assert_eq!(m[0][2].n, 0);
        assert_eq!(m[1][0].n, 0);
    }
}

// Own the timing loop outside the window's repaint cycle. Never hold the
// feed mutex while serializing the local archive.
pub struct Tracker {
    pub view: Arc<Mutex<Watch>>,
    plan: Arc<Mutex<Option<Plan>>>,
    cancel: mpsc::Sender<()>,
    join: Option<thread::JoinHandle<()>>,
}
impl Tracker {
    pub fn start(feed: Shared, dir: PathBuf) -> Self {
        let view = Arc::new(Mutex::new(Watch::load(&dir)));
        let plan = Arc::new(Mutex::new(None::<Plan>));
        let (cancel, rx) = mpsc::channel();
        let state = view.clone();
        let selection = plan.clone();
        let join = thread::spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                rx.recv_timeout(Duration::from_millis(200))
            {
                let (online, rows) = {
                    let f = feed.lock().unwrap();
                    let rows = std::array::from_fn(|k| {
                        let r = &f.rows[k];
                        Row {
                            book: r.book,
                            ws_close: r.ws_close,
                            confirmed_at: r.confirmed_at,
                            error: r.error.clone(),
                            bars: r.bars.last().copied().into_iter().collect(),
                            sig: r.sig,
                            ..Default::default()
                        }
                    });
                    (f.connected, rows)
                };
                let mut watch = state.lock().unwrap();
                let sel = selection.lock().unwrap();
                watch.update(&rows, sel.as_ref(), online, &dir);
            }
        });
        Self {
            view,
            plan,
            cancel,
            join: Some(join),
        }
    }
    pub fn set(&self, plan: Option<&Plan>) {
        *self.plan.lock().unwrap() = plan.cloned()
    }
}
impl Drop for Tracker {
    fn drop(&mut self) {
        let _ = self.cancel.send(());
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}
// Reprice the same observed gross returns. A constant fee and slippage
// multiply all observations by the same factor, so this mean is exact.
pub fn repriced(gross_pct: f64, fee: f64, slip: f64) -> f64 {
    (100. + gross_pct) * (1. - slip) / (1. + slip) * (1. - fee).powi(2) - 100.
}
pub fn threshold(fee: f64, slip: f64) -> f64 {
    100. * ((1. + slip) / (1. - slip) / (1. - fee).powi(2) - 1.)
}

#[cfg(test)]
mod independent {
    use super::*;
    #[test]
    fn price_matches_each_trade() {
        let a = [0.965, 1.0, 1.032];
        for (fee, slip, stress) in [(0.0015, 0.0005, false), (0.003, 0.0015, true)] {
            let direct = a.iter().map(|&r| net(1., r, stress)).sum::<f64>() / 3.;
            let gross = (a.iter().sum::<f64>() / 3. - 1.) * 100.;
            assert!((repriced(gross, fee, slip) - direct).abs() < 1e-10);
            assert!(repriced(threshold(fee, slip), fee, slip).abs() < 1e-10);
        }
    }
    #[test]
    fn worker_finishes_pending_without_window() {
        let dir = std::env::temp_dir().join(format!("yedi29-{}-{}", std::process::id(), now()));
        fs::create_dir(&dir).unwrap();
        let mut w = Watch::default();
        w.entries.push(Sample {
            symbol: None,
            k: 0,
            mode: 0,
            candle: now() - 2 * M,
            ts: now() - M - 500,
            ask: 100.,
            marks: [Point::Waiting; 4],
        });
        w.save(&dir).unwrap();
        let mut feed = Feed::default();
        feed.connected = true;
        feed.rows[0].book = Book {
            bid: 102.,
            ask: 103.,
            id: 1,
            at: now(),
            ..Default::default()
        };
        let engine = Tracker::start(Arc::new(Mutex::new(feed)), dir.clone());
        for _ in 0..30 {
            thread::sleep(Duration::from_millis(50));
            if matches!(
                engine.view.lock().unwrap().entries[0].marks[0],
                Point::Seen(..)
            ) {
                break;
            }
        }
        drop(engine);
        let w = Watch::load(&dir);
        assert!(matches!(w.entries[0].marks[0], Point::Seen(_, 102.)));
        fs::remove_file(dir.join("sinyal28.json")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
