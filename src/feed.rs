use super::*;
use std::net::{TcpStream, ToSocketAddrs};
use tungstenite::{client_tls_with_config, Connector, Message};
#[derive(Clone, Copy, Default, Debug)]
pub struct Book {
    pub id: u64,
    pub at: u64,
    pub bid: f64,
    pub ask: f64,
    pub bq: f64,
    pub aq: f64,
}
impl Book {
    pub fn check(self, t: u64) -> Res<()> {
        if self.id == 0 || self.at > t || t - self.at > 2500 {
            return Err("Defter güncel değil".into());
        }
        if self.bid <= 0. || self.ask <= self.bid || self.ask / self.bid > 1.001 {
            return Err("Makas %0,10 üzerinde".into());
        }
        Ok(())
    }
}
#[derive(Default, Clone)]
pub struct Row {
    pub bits: Vec<u16>,
    pub bars: Vec<Bar>,
    pub book: Book,
    pub error: String,
    pub history_error: String,
    pub sig: Signal,
    pub stress: [Stats; NAMES.len()],
    pub test: [Stats; NAMES.len()],
    pub reasons: [diagnostic::Counts; NAMES.len()],
    pub outcomes: forward::Matrix,
    pub last_ws: u64,
    pub ws_close: u64,
    pub confirmed_at: u64,
}
impl Row {
    fn refresh(&mut self) {
        let mut masks = Vec::with_capacity(self.bars.len());
        self.reasons = Default::default();
        self.outcomes = Default::default();
        for i in 0..self.bars.len() {
            let sig = signal(&self.bars[..=i]);
            self.sig = sig;
            masks.push(diagnostic::mask(sig));
            forward::accumulate(&mut self.outcomes, &self.bars, i, masks[i]);
            if i >= 119 && i + 1 < self.bars.len() {
                for (m, c) in self.reasons.iter_mut().enumerate() {
                    c.add(sig, m)
                }
            }
        }
        self.stress = std::array::from_fn(|m| {
            if !live_mode(m) && !matches!(m, REBOUND | SURGE) {
                return Stats::default();
            }
            replay_signals(&self.bars, m, 0.003, 0.0015, false, 0, Some(&masks))
        });
        self.test = std::array::from_fn(|m| {
            replay_signals(&self.bars, m, 0.0015, 0.0005, false, 0, Some(&masks))
        });
        self.bits = masks;
    }
    pub fn gate(&self, mode: usize, t: u64) -> Res<Bar> {
        let b = *self.bars.last().ok_or("Mum bekleniyor")?;
        if b.t + M != t / M * M || self.ws_close != b.t || t % M > 20000 {
            return Err("Yeni 1 dk kapanışı bekleniyor".into());
        }
        if !self.sig.allow(mode) {
            return Err(self.sig.label(mode).into());
        }
        self.book.check(t)?;
        if self.book.at < self.confirmed_at.max(b.t + M) {
            return Err("Kapanış sonrası fiyat bekleniyor".into());
        }
        if (self.book.ask / b.c - 1.).abs() > 0.002 {
            return Err("Fiyat kapanıştan uzaklaştı".into());
        }
        Ok(b)
    }
}
#[derive(Default)]
pub struct Feed {
    pub epoch: u64,
    pub rows: [Row; 6],
    pub status: String,
    pub frames: u64,
    pub connected: bool,
}
pub type Shared = Arc<Mutex<Feed>>;
fn history(a: &ureq::Agent, k: usize) -> Res<Vec<Bar>> {
    let end = now() / M * M;
    let v = json(
        a.get(&format!(
            "https://api.binance.me/api/v1/klines?symbol={}TRY&interval=1m&limit=1000&endTime={}",
            coins()[k],
            end - 1
        ))
        .call(),
    )?;
    let b = parse_bars(&v, end)?;
    if b.len() < 120 || b.last().unwrap().t + M != end {
        return Err("Eksik mum veya saat sapması".into());
    }
    Ok(b)
}
pub const KEEP: usize = 4440;
fn extend_history(a: &ureq::Agent, k: usize, mut bars: Vec<Bar>) -> Res<Vec<Bar>> {
    for _ in 0..5 {
        if bars.len() >= KEEP {
            break;
        }
        let end = bars[0].t;
        let v=json(a.get(&format!("https://api.binance.me/api/v1/klines?symbol={}TRY&interval=1m&limit=1000&endTime={}",coins()[k],end-1)).call())?;
        let mut older = parse_bars(&v, end)?;
        require_end(&older, end)?;
        older.append(&mut bars);
        bars = older;
    }
    if bars.len() < KEEP {
        return Err("3 günlük geçmiş eksik".into());
    }
    Ok(bars.split_off(bars.len() - KEEP))
}
fn require_end(b: &[Bar], end: u64) -> Res<()> {
    if !b.last().is_some_and(|r| r.t + M == end) {
        return Err("Geçmiş kesintili".into());
    }
    Ok(())
}
fn consume(d: &mut Feed, v: &V, t: u64) -> bool {
    let Some(name) = v["stream"].as_str() else {
        return false;
    };
    let Some((sym, event)) = name.split_once('@') else {
        return false;
    };
    let Some(k) = coins()
        .iter()
        .position(|c| sym.eq_ignore_ascii_case(&format!("{c}TRY")))
    else {
        return false;
    };
    let x = &v["data"];
    let r = &mut d.rows[k];
    match event {
        "depth5@100ms" => {
            let id = x["lastUpdateId"].as_u64().unwrap_or(0);
            if id <= r.book.id {
                return false;
            }
            let (Some(bid), Some(ask), Some(bq), Some(aq)) = (
                num(&x["bids"][0][0]),
                num(&x["asks"][0][0]),
                num(&x["bids"][0][1]),
                num(&x["asks"][0][1]),
            ) else {
                return false;
            };
            if !(bid > 0. && ask > bid && bq > 0. && aq > 0.) {
                return false;
            }
            r.book = Book {
                id,
                at: t,
                bid,
                ask,
                bq,
                aq,
            };
        }
        "kline_1m" => {
            if x["E"].as_u64().unwrap_or(0).abs_diff(t) > 5000
                || !x["s"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(sym))
            {
                return false;
            }
            r.last_ws = t;
            if let Some(b) = Bar::parse(&x["k"], true) {
                if b.t + M != t / M * M {
                    return false;
                }
                let Some(last) = r.bars.last() else {
                    return false;
                };
                if last.t + M == b.t {
                    r.bars.push(b);
                    if r.bars.len() > KEEP {
                        r.bars.remove(0);
                    }
                    r.refresh()
                } else if last.t != b.t || last.c != b.c {
                    return false;
                }
                if r.ws_close == b.t {
                    return false;
                }
                r.ws_close = b.t;
                r.confirmed_at = t;
                r.error.clear();
            }
        }
        _ => return false,
    }
    d.frames += 1;
    true
}
fn listen(feed: &Shared) -> Res<()> {
    let host = "stream-cloud.binance.tr";
    let epoch = feed.lock().unwrap().epoch;
    let streams = coins()
        .iter()
        .flat_map(|c| ["depth5@100ms", "kline_1m"].map(|s| format!("{}try@{s}", c.to_lowercase())))
        .collect::<Vec<_>>()
        .join("/");
    let url = format!("wss://{host}/stream?streams={streams}");
    let proxy = std::env::var("HTTPS_PROXY")
        .or_else(|_| std::env::var("https_proxy"))
        .ok();
    let proxy = proxy
        .as_deref()
        .and_then(|p| p.strip_prefix("http://"))
        .map(|p| p.trim_end_matches('/'));
    let dest = proxy
        .map(|p| {
            if p.contains(':') {
                p.to_string()
            } else {
                format!("{p}:80")
            }
        })
        .unwrap_or_else(|| format!("{host}:443"));
    let mut sock = dest
        .to_socket_addrs()
        .map_err(|_| "WS · DNS hatası")?
        .take(2)
        .find_map(|addr| TcpStream::connect_timeout(&addr, Duration::from_secs(5)).ok())
        .ok_or("WS · Sunucuya erişilemiyor")?;
    sock.set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|_| "WS · Zaman aşımı")?;
    sock.set_write_timeout(Some(Duration::from_secs(4)))
        .map_err(|_| "WS · Yazma ayarı")?;
    let _ = sock.set_nodelay(true);
    if proxy.is_some() {
        use std::io::{Read, Write};
        write!(
            sock,
            "CONNECT {host}:443 HTTP/1.1\r\nHost: {host}:443\r\n\r\n"
        )
        .map_err(|_| "WS · Proxy bağlantısı başarısız")?;
        let mut reply = Vec::new();
        while !reply.ends_with(b"\r\n\r\n") && reply.len() < 8192 {
            let mut b = [0];
            sock.read_exact(&mut b)
                .map_err(|_| "WS · Proxy yanıtı yok")?;
            reply.push(b[0])
        }
        if !reply.starts_with(b"HTTP/1.1 200 ") && !reply.starts_with(b"HTTP/1.0 200 ") {
            return Err("WS · Proxy bağlantıyı reddetti".into());
        }
    }
    let mut roots = rustls::RootCertStore::empty();
    let certs = rustls_native_certs::load_native_certs()
        .map_err(|_| "WS · Sistem sertifikaları okunamadı")?;
    roots.add_parsable_certificates(certs);
    let tls = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|_| "TLS sürümü seçilemedi")?
    .with_root_certificates(roots)
    .with_no_client_auth();
    let (mut ws, _) = client_tls_with_config(
        url.as_str(),
        sock,
        None,
        Some(Connector::Rustls(Arc::new(tls))),
    )
    .map_err(|_| "WS · TLS veya yükseltme başarısız")?;
    pump(feed, &mut ws, epoch)
}
fn pump<T: std::io::Read + std::io::Write>(
    feed: &Shared,
    ws: &mut tungstenite::WebSocket<T>,
    epoch: u64,
) -> Res<()> {
    let mut last = std::time::Instant::now();
    loop {
        if last.elapsed().as_secs() > 12 {
            return Err("WS · Veri kesildi".into());
        }
        match ws.read().map_err(|_| "WS · Akış kesildi")? {
            Message::Text(text) => {
                if let Ok(v) = serde_json::from_str(&text) {
                    let mut d = feed.lock().unwrap();
                    if d.epoch != epoch {
                        return Err("Piyasalar değişti".into());
                    }
                    if consume(&mut d, &v, now()) {
                        d.connected = true;
                        d.status = "WebSocket açık".into();
                        last = std::time::Instant::now()
                    }
                }
            }
            Message::Ping(_) => ws.flush().map_err(|_| "WS · Pong başarısız")?,
            Message::Close(_) => return Err("WS · Bağlantı kapandı".into()),
            _ => {}
        }
    }
}
pub fn start_feed() -> Shared {
    let feed = Arc::new(Mutex::new(Feed {
        status: "WebSocket bağlanıyor".into(),
        ..Default::default()
    }));
    let f = feed.clone();
    thread::spawn(move || {
        let mut delay = 1;
        loop {
            let start = now();
            let reason = listen(&f).unwrap_err();
            {
                let mut d = f.lock().unwrap();
                d.connected = false;
                d.status = format!("{reason} · {delay} sn sonra yeniden");
                for r in &mut d.rows {
                    r.book = Book::default();
                    r.ws_close = 0;
                    r.last_ws = 0;
                }
            }
            thread::sleep(Duration::from_secs(delay));
            delay = if now().saturating_sub(start) > 60000 {
                1
            } else {
                (delay * 2).min(30)
            };
        }
    });
    let f = feed.clone();
    thread::spawn(move || {
        let a = agent();
        let mut previous = 0;
        let mut tried = [0; 6];
        let mut last_fill = [0; 6];
        loop {
            let epoch = f.lock().unwrap().epoch;
            if previous != epoch {
                tried = [0; 6];
                last_fill = [0; 6];
                previous = epoch;
            }
            for k in 0..6 {
                let t = now();
                let boundary = t / M * M;
                {
                    let d = f.lock().unwrap();
                    if d.epoch != epoch {
                        break;
                    }
                    let r = &d.rows[k];
                    if tried[k] == boundary
                        || r.bars
                            .last()
                            .is_some_and(|b| b.t + M == boundary || t % M < 6000 && d.connected)
                    {
                        continue;
                    }
                }
                tried[k] = boundary;
                match history(&a, k) {
                    Ok(mut b) => {
                        let mut old = f.lock().unwrap().rows[k].bars.clone();
                        if !old.is_empty() && old.last().unwrap().t + M >= b[0].t {
                            old.retain(|x| x.t < b[0].t);
                            old.append(&mut b);
                            b = old.split_off(old.len().saturating_sub(KEEP));
                        }
                        let mut row = Row {
                            bars: b,
                            ..Default::default()
                        };
                        row.refresh();
                        let mut d = f.lock().unwrap();
                        if d.epoch != epoch {
                            break;
                        }
                        let r = &mut d.rows[k];
                        if r.bars
                            .last()
                            .map_or(true, |b| b.t < row.bars.last().unwrap().t)
                        {
                            r.reasons = row.reasons;
                            r.outcomes = row.outcomes;
                            r.sig = row.sig;
                            r.test = row.test;
                            r.bits = row.bits;
                            r.stress = row.stress;
                            r.bars = row.bars;
                            if r.bars.len() >= KEEP {
                                r.history_error.clear()
                            }
                            r.error.clear();
                        }
                    }
                    Err(e) => {
                        let mut d = f.lock().unwrap();
                        if d.epoch == epoch {
                            d.rows[k].error = e;
                        }
                    }
                }
            }
            for k in 0..6 {
                let b = {
                    let d = f.lock().unwrap();
                    if d.epoch != epoch {
                        break;
                    }
                    let r = &d.rows[k];
                    if r.bars.is_empty()
                        || r.bars.len() >= KEEP
                        || now().saturating_sub(last_fill[k]) < 120000
                    {
                        continue;
                    }
                    r.bars.clone()
                };
                last_fill[k] = now();
                let mut bars = match extend_history(&a, k, b) {
                    Ok(bars) => bars,
                    Err(e) => {
                        let mut d = f.lock().unwrap();
                        if d.epoch != epoch {
                            break;
                        }
                        let row = &mut d.rows[k];
                        if row.bars.len() < KEEP {
                            row.history_error =
                                format!("Geçmiş yüklenemedi · {e} · Otomatik tekrar bekleniyor");
                        }
                        continue;
                    }
                };
                {
                    let mut d = f.lock().unwrap();
                    if d.epoch != epoch {
                        break;
                    }
                    let r = &mut d.rows[k];
                    let end = bars.last().unwrap().t;
                    bars.extend(r.bars.iter().filter(|b| b.t > end).copied());
                    if bars.windows(2).all(|x| x[0].t + M == x[1].t) {
                        r.bars = bars.split_off(bars.len() - KEEP);
                        r.history_error.clear();
                        r.refresh();
                    } else {
                        r.history_error = "Dakika boşluğu · Geçmiş yeniden yüklenecek".into();
                    }
                }
            }
            thread::sleep(Duration::from_millis(600))
        }
    });
    feed
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn candle(t: u64, closed: bool) -> V {
        json!({"stream":"ethtry@kline_1m","data":{"E":t,"s":"ETHTRY","k":{"t":t-M,"T":t-1,"i":"1m","x":closed,"o":"10","h":"11","l":"9","c":"10","v":"5"}}})
    }
    fn book(id: u64) -> V {
        json!({"stream":"ethtry@depth5@100ms","data":{"lastUpdateId":id,"bids":[["10","2"]],"asks":[["10.001","1"]]}})
    }
    #[test]
    fn only_closed_in_order_once() {
        let t = 6000000;
        let mut d = Feed::default();
        d.rows[1].bars.push(Bar {
            t: t - 2 * M,
            ..Default::default()
        });
        consume(&mut d, &candle(t, false), t);
        assert_eq!(d.rows[1].bars.len(), 1);
        assert!(!consume(&mut d, &candle(t, true), t + 5200));
        assert!(consume(&mut d, &candle(t, true), t));
        assert!(!consume(&mut d, &candle(t, true), t));
        assert!(!consume(&mut d, &candle(t + 2 * M, true), t + 2 * M));
        assert_eq!(d.rows[1].bars.len(), 2);
    }
    #[test]
    fn stale_or_reversed_book_never_opens() {
        let mut d = Feed::default();
        assert!(consume(&mut d, &book(85), 1000));
        assert!(!consume(&mut d, &book(84), 1200));
        let q = d.rows[1].book;
        assert!(q.check(1500).is_ok());
        assert!(q.check(3501).is_err());
        assert!(q.check(990).is_err());
    }
    #[test]
    fn socket_ping_close_and_replay() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = server.local_addr().unwrap();
        let handle = thread::spawn(move || {
            let (sock, _) = server.accept().unwrap();
            sock.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut s = tungstenite::accept(sock).unwrap();
            s.send(Message::Ping(vec![1, 2].into())).unwrap();
            assert!(matches!(s.read().unwrap(), Message::Pong(_)));
            for id in [20, 21, 21, 19, 24] {
                s.send(Message::Text(book(id).to_string().into())).unwrap();
            }
            s.close(None).unwrap();
        });
        let (mut w, _) = tungstenite::connect(format!("ws://{addr}")).unwrap();
        let feed = Arc::new(Mutex::new(Feed::default()));
        assert!(pump(&feed, &mut w, 0).is_err());
        handle.join().unwrap();
        let d = feed.lock().unwrap();
        assert_eq!(d.frames, 3);
        assert_eq!(d.rows[1].book.id, 24);
    }
    #[test]
    fn missing_socket_close_blocks_even_with_rest() {
        let mut row = Row::default();
        row.bars.push(Bar {
            c: 10.,
            t: 60000,
            ..Default::default()
        });
        row.sig.trend = true;
        row.book = Book {
            at: 120000,
            id: 1,
            bid: 10.,
            ask: 10.001,
            ..Default::default()
        };
        assert!(row.gate(1, 120000).is_err());
        row.ws_close = 60000;
        assert!(row.gate(1, 120000).is_ok());
        assert!(row.gate(2, 120000).is_err());
        assert!(row.gate(1, 141000).is_err());
        row.confirmed_at = 120500;
        assert!(row.gate(1, 120600).unwrap_err().contains("Kapanış sonrası"));
        row.book.at = 120501;
        assert!(row.gate(1, 120600).is_ok());
    }
}

#[cfg(not(windows))]
pub fn check_small() {
    let a = agent();
    let list = match markets::fetch(&a) {
        Ok(list) => list,
        Err(e) => {
            eprintln!("TRY piyasaları alınamadı · {e}");
            return;
        }
    };
    eprintln!("markets {} at {}", list.data.len(), list.at);
    for cash in [10., 15., 20., 25., 50., 100.] {
        let mut v = list
            .data
            .iter()
            .filter_map(|(name, (m, b))| {
                preflight(m, *b, cash, cash, 0.0015)
                    .ok()
                    .map(|_| name.clone())
            })
            .collect::<Vec<_>>();
        v.sort();
        eprintln!("{cash} TL {} {}", v.len(), v.join(" "));
    }
    compare_small(Some((a, list)));
}
#[cfg(not(windows))]
pub fn compare_small(source: Option<(ureq::Agent, markets::Catalog)>) {
    let chosen = ["PEPE", "SHIB", "DOGS", "ENA", "HOT", "XRP"].map(str::to_string);
    markets::apply(chosen);
    println!("symbol,last_open_ms,mode,try,signals,closed,wins,open,net_tl,stress_tl,pass,gross_tl,commission_tl,dust_tl,blocked,stress_blocked");
    for (k, name) in coins().iter().enumerate() {
        let (rule, bars): (V, Vec<Bar>) = if let Some((a, list)) = &source {
            let Some((m, _)) = list.data.get(*name) else {
                eprintln!("{name}/TRY listede yok · Atlandı");
                continue;
            };
            let result = history(&a, k).and_then(|b| extend_history(&a, k, b));
            let bars = match result {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("{name} {e}");
                    continue;
                }
            };
            (m.clone(), bars)
        } else {
            let path = format!("research/snapshot34/{name}.json");
            serde_json::from_slice(&fs::read(path).expect("snapshot34")).unwrap()
        };
        let m = &rule;
        let mut r = Row {
            bars,
            ..Default::default()
        };
        r.refresh();
        for mode in [SCALP, MICRO] {
            for budget in [15., 25., 50., 100.] {
                let p = Plan {
                    budget,
                    mode,
                    on: std::array::from_fn(|i| i == k),
                };
                let normal = sized_test(&r, m, &p, 0.0015, 0.0005, budget * 0.005);
                let stress = sized_test(&r, m, &p, 0.0015, 0.0015, budget * 0.005);
                println!(
                    "{name},{},{mode},{budget},{},{},{},{},{:.6},{:.6},{},{:.8},{:.8},{:.8},{},{}",
                    r.bars.last().unwrap().t,
                    r.reasons[mode].signals,
                    normal.n,
                    normal.wins,
                    normal.open,
                    normal.net * budget,
                    stress.net * budget,
                    normal.acceptable()
                        && stress.acceptable()
                        && r.test[mode].acceptable()
                        && r.stress[mode].acceptable(),
                    normal.gross,
                    normal.commission,
                    normal.dust,
                    normal.blocked,
                    stress.blocked
                );
            }
        }
    }
}
