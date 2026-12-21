use super::*;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;
pub type Secret = Zeroizing<String>;
const S: i128 = 100_000_000;
fn units(n: f64) -> i128 {
    (n * S as f64).round() as i128
}
fn real(n: i128) -> f64 {
    n as f64 / S as f64
}
fn dec(n: i128) -> String {
    format!("{}.{:08}", n / S, n % S as i128)
        .trim_end_matches('0')
        .trim_end_matches('.')
        .into()
}
fn require(b: bool, msg: &str) -> Res<()> {
    if b {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn val(x: &V) -> Res<f64> {
    num(x)
        .filter(|n| *n >= 0. && *n < 1e11)
        .ok_or("Borsa alanı eksik".into())
}
fn int(x: &V) -> Res<i128> {
    let n = units(val(x)?);
    require(n > 0, "Sıfır miktar veya fiyat")?;
    Ok(n)
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub budget: f64,
    pub on: [bool; 6],
    pub mode: usize,
}
impl Plan {
    pub fn part(&self) -> f64 {
        (self.budget * 100. / self.on.iter().filter(|x| **x).count().max(1) as f64).floor() / 100.
    }
    pub fn valid(&self) -> bool {
        self.on.contains(&true)
            && self.part() >= 10.
            && self.budget <= 1e7
            && self.mode < NAMES.len()
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Position {
    #[serde(default)]
    pub mode: Option<usize>,
    #[serde(default)]
    pub bought: bool,
    pub k: usize,
    pub id: String,
    pub entry: f64,
    pub qty: f64,
    // Minimum planned coverage until both OCO legs confirm the actual quantity.
    #[serde(default)]
    pub sell_qty: f64,
    pub floor: f64,
    pub fee: f64,
    pub protected: bool,
}
impl Position {
    fn loss_at(&self, price: f64) -> f64 {
        let cost = self.qty * self.entry * (1. + self.fee);
        (cost - self.sell_qty * price * (1. - self.fee)).max(0.)
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pub markets: Option<[String; 6]>,
    pub events: crate::logbook::History,
    pub streak: u8,
    pub pause_until: u64,
    pub peak: f64,
    pub risk_base: f64,
    pub reason: String,
    pub owner: String,
    pub positions: Vec<Position>,
    pub day: u64,
    pub pnl: f64,
    pub lock: bool,
    pub tries: Vec<u64>,
    pub until: [u64; 6],
    pub seen: [u64; 6],
}
fn day() -> u64 {
    (now() + 10800000) / 86400000
}
pub fn atomic_save(path: &PathBuf, item: &impl Serialize) -> Res<()> {
    use std::io::Write;
    let tmp = path.with_extension("next");
    let bytes = serde_json::to_vec(item).map_err(|_| "Kayıt hatası")?;
    let mut f = fs::File::create(&tmp).map_err(|_| "Dosya yazılamıyor")?;
    f.write_all(&bytes)
        .and_then(|_| f.sync_all())
        .map_err(|_| "Dosya kaydedilemedi")?;
    drop(f);
    fs::rename(tmp, path).map_err(|_| "Dosya değiştirilemedi".into())
}
impl Journal {
    fn save(&self, path: &PathBuf) -> Res<()> {
        atomic_save(path, self).map_err(|e| format!("Günlük kaydedilemedi · {e}"))
    }
    pub(crate) fn load(path: &PathBuf) -> Res<Self> {
        let data = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                require(
                    matches!(path.with_extension("next").try_exists(), Ok(false)),
                    "Yarım kalmış günlük var. Borsayı ve yedekleri kontrol edin.",
                )?;
                return Ok(Self::default());
            }
            _ => return Err("Günlük okunamıyor.".into()),
        };
        let err = "İşlem günlüğü bozuk veya eksik.";
        let raw: V = serde_json::from_slice(&data).map_err(|_| err)?;
        require(
            [
                "positions",
                "owner",
                "day",
                "pnl",
                "lock",
                "tries",
                "until",
                "seen",
            ]
            .iter()
            .all(|k| raw.get(*k).is_some()),
            err,
        )?;
        let mut j: Self = serde_json::from_slice(&data).map_err(|_| err)?;
        require(
            j.markets.as_ref().is_none_or(markets::valid)
                && j.positions.len() <= 2
                && j.streak < 2
                && j.risk_base >= 0.
                && j.peak >= 0.,
            err,
        )?;
        if !j.positions.is_empty() {
            require(
                j.owner.len() == 64 && j.owner.bytes().all(|v| v.is_ascii_hexdigit()),
                err,
            )?;
        }
        for (i, p) in j.positions.iter().enumerate() {
            require(
                p.k < coins().len()
                    && !p.id.is_empty()
                    && p.id.bytes().all(|c| c.is_ascii_alphanumeric())
                    && p.entry > p.floor
                    && p.floor > 0.
                    && p.entry < 1e11
                    && units(p.qty) > 0
                    && p.qty < 1e11
                    && (0.0..=p.qty).contains(&p.sell_qty)
                    && (0.0..=0.003).contains(&p.fee)
                    && j.positions[..i].iter().all(|q| p.k != q.k && p.id != q.id),
                err,
            )?;
        }
        for p in &mut j.positions {
            p.bought |= p.protected;
            p.protected = false;
        }
        Ok(j)
    }
    fn stage_buy(&mut self, pos: Position, bar: u64, path: &PathBuf) -> Res<()> {
        let mut next = self.clone();
        next.record(Event::trade("Alış planı", &pos, "Gönderim öncesi limit"));
        next.seen[pos.k] = bar;
        next.positions.push(pos);
        next.tries.push(now());
        next.save(path)?;
        *self = next;
        Ok(())
    }
    fn rotate(&mut self) {
        if self.day != day() {
            self.day = day();
            self.lock = false;
            self.peak = 0.;
            self.risk_base = 0.;
            self.reason.clear();
            self.pnl = 0.
        }
        self.tries.retain(|x| now().saturating_sub(*x) < 3600000)
    }
    pub(crate) fn settle(&mut self, net: f64, at: u64) {
        self.pnl += net;
        self.peak = self.peak.max(self.pnl);
        if net < 0. {
            self.streak += 1
        } else {
            self.streak = 0
        }
        if self.streak >= 2 {
            self.pause_until = at + 60 * M;
            self.streak = 0;
        }
        if self.risk_base > 0. {
            self.check_limit(0., self.risk_base);
        }
    }
    pub fn base(&self, budget: f64) -> f64 {
        if self.risk_base > 0. {
            budget.min(self.risk_base)
        } else {
            budget
        }
    }
    pub fn room(&self, budget: f64) -> f64 {
        if self.lock {
            return 0.;
        }
        let b = self.base(budget);
        let daily = b * 0.02 - (-self.pnl).max(0.);
        if self.peak >= b * 0.01 {
            daily.min(b * 0.01 - (self.peak - self.pnl)).max(0.)
        } else {
            daily.max(0.)
        }
    }
    pub(crate) fn check_limit(&mut self, marked: f64, budget: f64) {
        if self.lock {
            return;
        }
        if self.room(budget) <= marked + 1e-9 {
            self.lock = true;
            self.reason = if (-self.pnl).max(0.) + marked + 1e-9 >= self.base(budget) * 0.02 {
                "Günlük zarar sınırı doldu"
            } else {
                "Kâr koruma sınırı doldu"
            }
            .into();
        }
    }
    fn open_loss(&self, f: &Feed) -> Res<f64> {
        let mut risk = 0.;
        for p in &self.positions {
            require(p.protected, "Emir doğrulanamadı. Borsayı kontrol edin.")?;
            let q = f.rows[p.k].book;
            q.check(now())?;
            risk += p.loss_at(p.floor.min(q.bid));
        }
        Ok(risk)
    }
    fn permit(&self, k: usize, t: u64) -> Res<()> {
        require(!self.lock, "Günlük kayıp kilidi")?;
        require(now() >= self.pause_until, "İki kayıp · 60 dk mola")?;
        require(self.tries.len() < 6, "Saatlik 6 deneme doldu")?;
        require(
            self.positions.iter().all(|p| p.protected),
            "Koruması doğrulanmamış emir var",
        )?;
        require(self.positions.len() < 2, "İki pozisyon açık")?;
        require(!self.positions.iter().any(|p| p.k == k), "Pozisyon açık")?;
        require(now() >= self.until[k], "Soğuma süresi")?;
        require(self.seen[k] != t, "Bu mumda denendi")
    }
}
#[derive(Clone, Default)]
pub struct State {
    pub journal_ready: bool,
    pub connected: bool,
    pub account_error: String,
    pub retry_at: u64,
    pub tradable: bool,
    pub busy: bool,
    pub cash: f64,
    pub fee: f64,
    pub msg: String,
    pub journal: Journal,
    pub block: [String; 6],
    pub last: u64,
    pub exits_checked: u64,
}
impl State {
    fn exits_fresh(&self, t: u64, staged: Option<&str>) -> bool {
        self.journal.positions.iter().all(|p| {
            staged == Some(p.id.as_str())
                || (p.protected
                    && p.sell_qty > 0.
                    && self.exits_checked > 0
                    && self.exits_checked <= t
                    && t - self.exits_checked <= 30_000)
        })
    }
    pub fn fresh(&self, t: u64) -> bool {
        self.connected && self.last > 0 && self.last <= t && t - self.last <= 45000
    }
    pub fn verified_fee(&self, t: u64) -> Option<f64> {
        (self.fresh(t) && (0.0..=0.003).contains(&self.fee)).then_some(self.fee)
    }
}
pub enum Cmd {
    Markets([String; 6]),
    Note(Event),
    Connect(Secret, Secret),
    Disconnect,
    Start(Plan, [String; 6]),
    Stop,
    Refresh,
}
pub struct Control {
    pub state: Arc<Mutex<State>>,
    pub tx: mpsc::Sender<Cmd>,
    pub live: Arc<AtomicBool>,
}
fn rate_limited(error: &str) -> bool {
    error.contains("(429)") || error.contains("HTTP 429") || error.contains("(418)")
}
fn clock_delta(start: u64, end: u64, server: u64) -> Res<i64> {
    require(
        end >= start && end - start < 1800,
        "Sunucu gecikmesi yüksek. Ağı kontrol edin",
    )?;
    let mid = start + (end - start) / 2;
    require(
        server.abs_diff(mid) <= 60000,
        "Windows tarih ve saatini eşitleyin",
    )?;
    Ok(server as i64 - mid as i64)
}
struct Api {
    offset: std::cell::Cell<i64>,
    a: ureq::Agent,
    key: Secret,
    secret: Secret,
}
impl Api {
    fn public(&self, route: &str) -> Res<V> {
        json(
            self.a
                .get(&format!("https://www.binance.tr/open/v1/{route}"))
                .call(),
        )
    }
    fn clock(&self) -> Res<()> {
        let mut last = String::new();
        for _ in 0..3 {
            let start = now();
            match self.public("common/time").and_then(|v| {
                let ts = num(&v["timestamp"])
                    .or_else(|| num(&v["data"]["serverTime"]))
                    .ok_or("Saat alanı eksik")?;
                clock_delta(start, now(), ts as u64)
            }) {
                Ok(delta) => {
                    self.offset.set(delta);
                    return Ok(());
                }
                Err(e) if rate_limited(&e) => return Err(e),
                Err(e) => last = e,
            }
        }
        Err(format!("Binance TR saat kontrolü · {last}"))
    }
    fn req(&self, post: bool, path: &str, params: &str) -> Res<V> {
        let payload = format!(
            "{}{}recvWindow=5000&timestamp={}",
            params,
            if params.is_empty() { "" } else { "&" },
            now().saturating_add_signed(self.offset.get())
        );
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_bytes())
            .map_err(|_| "İmza oluşturulamadı")?;
        mac.update(payload.as_bytes());
        let body = format!("{payload}&signature={:x}", mac.finalize().into_bytes());
        let url = format!("https://www.binance.tr/open/v1/{path}");
        let response = if post {
            self.a
                .post(&url)
                .set("X-MBX-APIKEY", &self.key)
                .set("Content-Type", "application/x-www-form-urlencoded")
                .send_string(&body)
        } else {
            self.a
                .get(&format!("{url}?{body}"))
                .set("X-MBX-APIKEY", &self.key)
                .call()
        };
        let v = json(response)?;
        require(
            num(&v["code"]) == Some(0.) && !v["data"].is_null(),
            "İmzalı yanıt eksik",
        )?;
        Ok(v["data"].clone())
    }
    fn account(&self, s: &mut State) -> Res<V> {
        s.last = 0;
        s.tradable = false;
        let result = self.read_account(s);
        if let Err(e) = &result {
            s.account_error = e.clone();
        }
        result
    }
    fn read_account(&self, s: &mut State) -> Res<V> {
        let read = || self.req(false, "account/spot", "");
        let d = match read() {
            Err(e) if e.contains("(-1021)") => {
                self.clock()?;
                read()
            }
            r => r,
        }
        .map_err(|e| format!("Binance TR hesap okuma · {e}"))?;
        parse_account(&d, s)?;
        Ok(d)
    }
}
fn parse_account(d: &V, s: &mut State) -> Res<()> {
    s.tradable = false;
    s.last = 0;
    s.cash = balance(&d, "TRY")?;
    s.fee = num(&d["fiatMakerCommission"])
        .zip(num(&d["fiatTakerCommission"]))
        .filter(|(m, t)| *m >= 0. && *t >= 0.)
        .map(|(m, t)| m.max(t))
        .unwrap_or(1.);
    s.tradable = (num(&d["canTrade"]) == Some(1.) || d["canTrade"] == true) && s.fee <= 0.003;
    if !s.account_error.is_empty()
        && (s.msg == s.account_error || s.msg == format!("Hesap · {}", s.account_error))
    {
        s.msg = "Hesap bağlantısı yenilendi.".into();
    }
    s.account_error.clear();
    s.connected = true;
    s.last = now();
    Ok(())
}
impl Api {
    fn detail(&self, id: &str, k: usize, side: i32) -> Res<V> {
        let v = self.req(false, "orders/detail", &format!("clientId={id}"))?;
        require(
            v["symbol"] == format!("{}_TRY", coins()[k])
                && v["clientId"] == id
                && num(&v["side"]) == Some(side as f64),
            "Emir kimliği doğrulanamadı",
        )?;
        Ok(v)
    }
    fn peer(&self, k: usize, ask: f64) -> Res<()> {
        let ticker = |id: &str| -> Res<f64> {
            let v = json(
                self.a
                    .get(&format!(
                        "https://tr.okx.com/api/v5/market/ticker?instId={id}"
                    ))
                    .call(),
            )?;
            let q = &v["data"][0];
            require(
                q["instId"] == id && (num(&q["ts"]).unwrap_or(0.) - now() as f64).abs() < 10000.,
                "İkinci fiyat eski",
            )?;
            val(&q["askPx"])
        };
        let coin = coins()[k];
        let p = match ticker(&format!("{coin}-TRY")) {
            Ok(p) => p,
            Err(e) if rate_limited(&e) || coin == "USDT" => return Err(e),
            Err(_) => ticker(&format!("{coin}-USDT"))? * ticker("USDT-TRY")?,
        };
        require(
            (p / ask - 1.).abs() <= 0.003,
            "İkinci fiyat farkı %0,30 üzerinde",
        )
    }
}
fn balance(d: &V, c: &str) -> Res<f64> {
    let rows = d["accountAssets"].as_array().ok_or("Bakiye yok")?;
    match rows.iter().find(|r| r["asset"] == c) {
        Some(v) => val(&v["free"]),
        None => Ok(0.),
    }
}
#[derive(Debug)]
struct Quote {
    qty: i128,
    price: i128,
    step: i128,
    min: i128,
    lo: i128,
    tick: i128,
    target: i128,
    stop: i128,
    floor: i128,
}
#[cfg(test)]
fn quote(m: &V, q: Book, part: f64, fee: f64, risk: f64) -> Res<Quote> {
    quote_mode(m, q, part, fee, risk, 0)
}
fn scalp_target(cost: f64, sell: i128, fee: f64, tick: i128) -> i128 {
    let px = cost * (1. + fee) * (1. + bands(SCALP).0) / (real(sell) * (1. - fee));
    (px / real(tick)).ceil() as i128 * tick
}
fn quote_mode(m: &V, q: Book, part: f64, fee: f64, risk: f64, mode: usize) -> Res<Quote> {
    require(live_mode(mode), "Analize özel strateji")?;
    require(
        m["type"] == 1
            && m["ocoEnable"] == 1
            && m["spotTradingEnable"] == 1
            && m["orderTypes"].as_array().is_some_and(|v| {
                ["LIMIT", "STOP_LOSS_LIMIT"]
                    .iter()
                    .all(|s| v.iter().any(|x| x == s))
            }),
        "Bağlı satış desteklenmiyor",
    )?;
    require(
        part >= 10. && part <= 1e7 && (0.0..=0.003).contains(&fee),
        "Pay veya ücret uygun değil",
    )?;
    let filters = m["filters"].as_array().ok_or("Kurallar yok")?;
    let f = |name: &str| {
        filters
            .iter()
            .find(|x| x["filterType"] == name)
            .ok_or("Filtre eksik")
    };
    let lot = f("LOT_SIZE")?;
    let price = f("PRICE_FILTER")?;
    let step = int(&lot["stepSize"])?;
    let tick = int(&price["tickSize"])?;
    let min = int(&f("NOTIONAL").or_else(|_| f("MIN_NOTIONAL"))?["minNotional"])?;
    let lo = int(&lot["minQty"])?;
    let px = units(q.ask);
    require(
        px > 0 && px <= units(1e9) && px % tick == 0,
        "Fiyat adımı uygun değil",
    )?;
    let fr = (fee * S as f64).ceil() as i128;
    let floor =
        px * (if mode == MICRO {
            9965
        } else if mode == SCALP {
            9935
        } else {
            9910
        }) / 10000
            / tick
            * tick;
    let loss_per_unit = q.ask * (1. + fee) - real(floor) * (1. - fee);
    require(
        risk.is_finite() && risk > 0. && loss_per_unit > 0.,
        "Risk payı geçersiz",
    )?;
    let risk_qty = units((risk / loss_per_unit).min(part / q.ask)) / step * step;
    let qty = risk_qty.min(units(part) * S / (S + fr) * S / px / step * step);
    // Reserve the unsold fraction as well as both commissions. Dropping
    // the quantity one step at a time can be very expensive for small tokens.
    let mut qty = if mode == MICRO {
        qty.min(units(q.aq.min(q.bq)) / step * step)
            .min(int(&lot["maxQty"])? / step * step)
    } else {
        qty
    };
    if matches!(mode, SCALP | MICRO) {
        for _ in 0..20 {
            let sell = qty * (S - fr) / S / step * step;
            let excess =
                real(qty) * q.ask * (1. + fee) - real(sell) * real(floor) * (1. - fee) - risk;
            if excess <= 1e-8 {
                break;
            }
            let slope = loss_per_unit + real(floor) * fee * (1. - fee);
            let cut = (excess / slope / real(step)).ceil().max(1.) as i128;
            qty = (qty - cut * step).max(0);
        }
    }
    let sell = qty * (S - fr) / S / step * step;
    require(
        real(qty) * q.ask * (1. + fee) - real(sell) * real(floor) * (1. - fee) <= risk + 1e-8
            || !matches!(mode, SCALP | MICRO),
        "Miktar adımı risk payını aşıyor",
    )?;
    require(
        sell >= lo,
        "Komisyon sonrası satış miktarı borsa alt sınırının altında",
    )?;
    let target = if matches!(mode, SCALP | MICRO) {
        scalp_target(q.ask * real(qty), sell, fee, tick)
    } else {
        ((q.ask * (1. + TARGET) / (1. - fee).powi(2) / real(tick)).ceil() as i128) * tick
    };
    let stop =
        px * (if mode == MICRO {
            9980
        } else if mode == SCALP {
            9965
        } else {
            9955
        }) / 10000
            / tick
            * tick;

    require(
        qty >= lo && qty <= int(&lot["maxQty"])? && sell >= lo && real(qty) <= q.aq.min(q.bq),
        "Miktar veya derinlik yetersiz",
    )?;
    require(
        floor >= int(&price["minPrice"])?
            && floor < stop
            && stop < px
            && target > px
            && target <= int(&price["maxPrice"])?,
        "Hedef veya stop adımı geçersiz",
    )?;
    require(
        sell * floor >= min * S && sell * 100 >= qty * 98,
        "Satış payı düşük veya yuvarlama > %2",
    )?;
    if matches!(mode, SCALP | MICRO) {
        require(
            target * 100 <= px * 101,
            "Komisyon ve miktar adımı hedefi %1 üzerine taşıyor",
        )?;
    }
    Ok(Quote {
        tick,
        qty,
        price: px,
        step,
        min,
        lo,
        target,
        stop,
        floor,
    })
}
fn status(v: &V) -> Res<i32> {
    let n = num(&v["status"]).ok_or("Emir durumu yok")?;
    require(n.fract() == 0., "Geçersiz durum")?;
    Ok(n as i32)
}
fn monitor(api: &Api, s: &mut State, path: &PathBuf) -> Res<()> {
    reconcile(|id, k, side| api.detail(id, k, side), s, path)
}
fn reconcile(
    detail: impl Fn(&str, usize, i32) -> Res<V>,
    s: &mut State,
    path: &PathBuf,
) -> Res<()> {
    let mut failures = Vec::new();
    let checked_from = now();
    let pending = s.journal.positions.clone();
    for (index, p) in pending.iter().cloned().enumerate() {
        let mut committed = s.journal.clone();
        let result = (|| -> Res<()> {
            let b = detail(&p.id, p.k, 0)?;
            let st = status(&b)?;
            if matches!(st, 3 | 5 | 6) && val(&b["executedQty"])? == 0. {
                require(
                    !p.bought && !p.protected,
                    "Önceki alış onayıyla çelişen yanıt",
                )?;
                s.journal
                    .record(Event::trade("Dolmadı", &p, "Borsada gerçekleşmeyen alış"));
                s.journal.positions.retain(|x| x.id != p.id);
                s.journal.save(path)?;
                return Ok(());
            }
            require(
                st == 2 && int(&b["executedQty"])? == units(p.qty),
                "Alım sonucu belirsiz, borsayı kontrol edin",
            )?;
            int(&b["executedQuoteQty"])?;
            if !p.bought {
                let mut ev = Event::trade("Alış", &p, "Borsa doğruladı");
                ev.price = Some(real(int(&b["executedQuoteQty"])?) / p.qty);
                s.journal.record(ev);
                if let Some(x) = s.journal.positions.iter_mut().find(|x| x.id == p.id) {
                    x.bought = true;
                }
                s.journal.save(path)?;
                committed = s.journal.clone();
            }
            let high = detail(&(p.id.clone() + "h"), p.k, 1)?;
            let low = detail(&(p.id.clone() + "s"), p.k, 1)?;
            let h = status(&high)?;
            let l = status(&low)?;
            let qty = val(&high["origQty"])?;
            require(
                qty > 0.
                    && qty <= p.qty
                    && qty >= p.qty * 0.98
                    && qty == val(&low["origQty"])?
                    && high["orderListId"] == low["orderListId"]
                    && num(&low["orderListId"]).is_some_and(|id| id > 0.)
                    && num(&low["type"]) == Some(4.)
                    && num(&high["type"]) == Some(1.)
                    && val(&high["price"])? > p.entry
                    && val(&low["stopPrice"])? < p.entry
                    && val(&low["stopPrice"])? > p.floor
                    && units(val(&low["price"])?) == units(p.floor),
                "OCO fiyatı veya miktarı doğrulanamadı",
            )?;
            let done_h = val(&high["executedQty"])?;
            let done_l = val(&low["executedQty"])?;
            if h == 0 && l == 0 {
                require(
                    qty >= p.sell_qty,
                    "OCO miktarı risk hesabının altında. Borsayı elle kontrol edin.",
                )?;
                require(
                    done_h == 0. && done_l == 0.,
                    "Açık satışta beklenmeyen gerçekleşme",
                )?;
                if !p.protected || p.sell_qty != qty {
                    if let Some(x) = s.journal.positions.iter_mut().find(|x| x.id == p.id) {
                        x.sell_qty = qty;
                        x.protected = true;
                    }
                    s.journal.record(Event::trade(
                        "Koruma",
                        &p,
                        &format!(
                            "Hedef {} · Stop {} · Limit {}",
                            val(&high["price"])?,
                            val(&low["stopPrice"])?,
                            p.floor
                        ),
                    ));
                    s.journal.save(path)?
                }
                return Ok(());
            }
            let sold = match (h, l) {
                (2, 3 | 6) if done_l==0. => high,
                (3 | 6, 2) if done_h==0. => low,
                _ => return Err(format!("Satış belirsiz. Hedefte {done_h}, stopta {done_l} gerçekleşti. Borsayı kontrol edin.")),
            };
            require(
                units(val(&sold["executedQty"])?) == units(qty),
                "Eksik satış",
            )?;
            let proceeds = real(int(&sold["executedQuoteQty"])?);
            let cost = real(int(&b["executedQuoteQty"])?);
            let net = proceeds * (1. - p.fee) - cost * (1. + p.fee);
            let mut e = Event::trade(
                if l == 2 {
                    "Stop satışı"
                } else {
                    "Hedef satışı"
                },
                &p,
                &format!(
                    "Alış {:.8} TL · Satış {:.8} TL · Ücret üst sınırı %{:.3}",
                    cost,
                    proceeds,
                    p.fee * 100.
                ),
            );
            e.qty = Some(qty);
            e.price = Some(proceeds / qty);
            e.net = Some(net);
            s.journal.record(e);
            let pause = s.journal.pause_until;
            s.journal.settle(net, now());
            if s.journal.pause_until > pause {
                s.journal.record(Event::new(
                    "Risk molası",
                    p.mode,
                    None,
                    "İki zarar · 60 dakika",
                ));
            }

            let closed = now();
            s.journal.until[p.k] = if l == 2 || net <= 0. {
                closed + 15 * M
            } else if matches!(p.mode, Some(SCALP | MICRO)) {
                (closed / M + 1) * M
            } else {
                closed + M
            };
            s.journal.positions.retain(|x| x.id != p.id);
            s.journal.save(path)?;
            s.msg = format!("{} kapandı · yaklaşık {net:+.2} TL", coins()[p.k]);

            Ok(())
        })();
        if let Err(e) = result {
            s.journal = committed;
            failures.push(format!(
                "{} · {e} · Alış ve bağlı satışı borsada elle kontrol edin.",
                coins()[p.k]
            ));
            let mut changed = false;
            for x in &mut s.journal.positions {
                if x.protected
                    && (x.id == p.id
                        || (rate_limited(&e) && pending[index..].iter().any(|y| y.id == x.id)))
                {
                    x.protected = false;
                    changed = true;
                }
            }
            if changed {
                if let Err(err) = s.journal.save(path) {
                    failures.push(err);
                }
            }
            if rate_limited(&e) {
                break;
            }
        }
    }
    if failures.is_empty() {
        s.exits_checked = checked_from;
        Ok(())
    } else {
        Err(failures.join(" / "))
    }
}
fn poll_state(
    s: &mut State,
    account: impl FnOnce(&mut State) -> Res<()>,
    orders: impl FnOnce(&mut State) -> Res<()>,
) -> Res<()> {
    let check = account(s);
    if check.as_ref().err().is_some_and(|e| rate_limited(&e)) {
        for x in &mut s.journal.positions {
            x.protected = false;
        }
        return check;
    }
    let exits = orders(s);
    match (check, exits) {
        (Err(a), Err(b)) => Err(format!("Hesap · {a} / Emir · {b}")),
        (Err(a), _) => Err(format!("Hesap · {a}")),
        (_, r) => r,
    }
}
fn gate(r: &Row, mode: usize, fee: f64) -> Res<Bar> {
    require(live_mode(mode), "Analize özel strateji")?;
    require(r.bars.len() >= KEEP, "3 günlük mum geçmişi bekleniyor")?;
    let b = r.gate(mode, now())?;
    let stats = if fee <= 0.0015 {
        r.test[mode]
    } else {
        backtest(&r.bars, mode, fee, 0.0005)
    };
    require(stats.acceptable(), "Geçmiş test yetersiz veya zararlı")?;
    require(
        r.stress[mode].acceptable(),
        "Yüksek maliyet testi geçilmedi",
    )?;
    Ok(b)
}
fn attempt(
    api: &Api,
    s: &mut State,
    k: usize,
    plan: &Plan,
    feed: &Shared,
    path: &PathBuf,
    live: &AtomicBool,
) -> Res<()> {
    let coin = coins()[k];
    let symbol = format!("{coin}_TRY");
    let t = now();
    require(s.exits_fresh(t, None), "Satış kontrolü güncel değil")?;
    let (bar, q) = {
        let f = feed.lock().unwrap();
        let r = &f.rows[k];
        (gate(r, plan.mode, s.fee)?, r.book)
    };
    s.journal.permit(k, bar.t)?;
    let open = api.req(false, "orders", &format!("symbol={symbol}&type=1"))?;
    require(
        open["list"].as_array().is_some_and(|v| v.is_empty()),
        "Paritede açık emir var",
    )?;
    let list = api.public("common/symbols")?;
    let rule = list["data"]["list"]
        .as_array()
        .and_then(|v| v.iter().find(|x| x["symbol"] == symbol))
        .ok_or("Parite kuralları yok")?;
    let a = api.account(s)?;
    let before = balance(&a, coin)?;
    require(
        s.tradable && s.cash >= plan.part(),
        "Bakiye, hesap veya komisyon uygun değil",
    )?;
    api.peer(k, q.ask)?;
    let f = feed.lock().unwrap();
    let r = &f.rows[k];
    let cur = r.book;
    require(
        f.connected
            && gate(r, plan.mode, s.fee)?.t == bar.t
            && cur.id >= q.id
            && (cur.ask / q.ask - 1.).abs() <= 0.0006
            && now().saturating_sub(t) <= 8000,
        "Defter değişti veya zaman aşımı",
    )?;
    let per_order = s.journal.base(plan.budget) * 0.005;
    let mut z = quote_mode(rule, cur, plan.part(), s.fee, per_order, plan.mode)?;
    if matches!(plan.mode, SCALP | MICRO) {
        for (fee, slip) in [(s.fee.max(0.0015), 0.0005), (s.fee.max(0.0015), 0.0015)] {
            require(
                sized_test(r, rule, plan, fee, slip, per_order).acceptable(),
                "TL tutarı ve satış adımı testi geçilmedi",
            )?;
        }
    }
    let entry_fee = s.fee;
    let sell_bound = z.qty * (S - (s.fee * S as f64).ceil() as i128) / S / z.step * z.step;
    let loss =
        real(z.qty) * cur.ask * (1. + s.fee) - real(sell_bound) * real(z.floor) * (1. - s.fee);
    require(
        loss <= per_order + 1e-8 && loss + s.journal.open_loss(&f)? <= s.journal.room(plan.budget),
        "Günlük risk payı yetersiz",
    )?;
    drop(f);
    let id = format!("y24{}{}", now(), k);
    let pos = Position {
        mode: Some(plan.mode),
        bought: false,
        k,
        id: id.clone(),
        entry: cur.ask,
        qty: real(z.qty),
        sell_qty: real(sell_bound),
        floor: real(z.floor),
        fee: s.fee,
        protected: false,
    };
    s.journal.stage_buy(pos, bar.t, path)?;
    let fresh = {
        let d = feed.lock().unwrap();
        let r = &d.rows[k];
        d.connected
            && r.book.check(now()).is_ok()
            && r.book.id >= cur.id
            && r.book.ask <= cur.ask
            && r.book.ask >= cur.ask * 0.9994
            && r.book.aq >= real(z.qty)
            && r.gate(plan.mode, now()).is_ok()
    };
    if !live.load(Ordering::SeqCst)
        || !s.exits_fresh(now(), Some(&id))
        || !fresh
        || cur.check(now()).is_err()
        || bar.t + M != now() / M * M
        || s.journal.day != day()
    {
        if let Some(x) = s.journal.positions.iter().find(|x| x.id == id) {
            s.journal
                .record(Event::trade("İptal", x, "Son kontrol geçilmedi"));
        }
        s.journal.positions.retain(|x| x.id != id);
        s.journal.save(path)?;
        return Err("Giriş iptal edildi".into());
    }
    // A failed POST can still be filled. Always query the unique client ID; never retry a mutation.
    let post = api.req(
        true,
        "orders",
        &format!(
            "symbol={symbol}&side=0&type=1&timeInForce=3&quantity={}&price={}&clientId={id}",
            dec(z.qty),
            dec(z.price)
        ),
    );
    if let Err(e) = &post {
        if rate_limited(&e) {
            return Err(format!("Alış doğrulanamadı · {e}"));
        }
    }
    let mut result = None;
    for _ in 0..4 {
        thread::sleep(Duration::from_millis(300));
        let detail = api.detail(&id, k, 0);
        if let Err(e) = &detail {
            if rate_limited(&e) {
                return Err(format!("Alışı kontrol edin · {e}"));
            }
        }
        if let Ok(b) = detail {
            if matches!(status(&b)?, 2 | 3 | 5 | 6) {
                result = Some(b);
                break;
            }
        }
    }
    let b = result.ok_or_else(|| {
        format!(
            "Alım belirsiz. Alışı ve bağlı satışı borsada elle kontrol edin · {}",
            post.err().unwrap_or_else(|| "Borsayı kontrol edin".into())
        )
    })?;
    if status(&b)? != 2 && val(&b["executedQty"])? == 0. {
        if let Some(x) = s.journal.positions.iter().find(|x| x.id == id) {
            s.journal.record(Event::trade("Dolmadı", x, "FOK dolmadı"));
        }
        s.journal.positions.retain(|x| x.id != id);
        s.journal.save(path)?;
        s.msg = format!("{coin} · FOK dolmadı");
        return Ok(());
    }
    require(
        status(&b)? == 2 && int(&b["executedQty"])? == z.qty,
        "Alım kısmi, borsayı kontrol edin",
    )?;
    if let Some(x) = s.journal.positions.iter_mut().find(|x| x.id == id) {
        x.bought = true;
    }
    let mut ev = Event::trade(
        "Alış",
        s.journal
            .positions
            .iter()
            .find(|x| x.id == id)
            .ok_or("Günlük kaydı yok")?,
        "Borsa doğruladı",
    );
    ev.price = int(&b["executedQuoteQty"])
        .ok()
        .map(|v| real(v) / real(z.qty));
    s.journal.record(ev);
    // Continue the protective submission even if the local fill receipt cannot be saved.
    let receipt = s.journal.save(path);
    // Stop only blocks new buys. Finish exchange-side protection for a filled buy.
    let mut sell = 0;
    for _ in 0..4 {
        let acct = api.account(s);
        if let Err(e) = &acct {
            if rate_limited(&e) {
                return Err(format!("Alış gerçekleşti. Stop gönderilemedi · {e}"));
            }
        }
        if let Ok(d) = acct {
            sell = units(balance(&d, coin)? - before).min(z.qty) / z.step * z.step;
            if sell >= z.lo && sell * z.floor >= z.min * S && sell * 100 >= z.qty * 98 {
                break;
            }
        }
        thread::sleep(Duration::from_millis(350));
        sell = 0;
    }
    require(
        sell > 0,
        "Alım sonrası bakiye doğrulanamadı. Satışı kontrol edin!",
    )?;
    if matches!(plan.mode, SCALP | MICRO) {
        // Do not count unsold dust toward the cash profit objective.
        let paid = int(&b["executedQuoteQty"])
            .map(real)
            .unwrap_or(real(z.price) * real(z.qty));
        let adjusted = scalp_target(paid, sell, entry_fee, z.tick);
        z.target = adjusted.max(z.price + z.tick);
    }
    let oco=api.req(true,"orders/oco",&format!("symbol={symbol}&side=1&quantity={}&price={}&stopPrice={}&stopLimitPrice={}&listClientId={id}g&limitClientId={id}h&stopClientId={id}s",dec(sell),dec(z.target),dec(z.stop),dec(z.floor)));
    if let Err(e) = &oco {
        if rate_limited(&e) {
            return Err(format!("Bağlı satış doğrulanamadı · {e}"));
        }
    }
    thread::sleep(Duration::from_millis(400));
    monitor(api, s, path).map_err(|e| {
        format!(
            "Bağlı satışı kontrol edin! {e} {}",
            oco.err().unwrap_or_default()
        )
    })?;
    receipt?;
    s.msg = format!("{coin} · Emir durumu doğrulandı");
    Ok(())
}
pub fn worker(feed: Shared, dir: PathBuf) -> Control {
    let (tx, rx) = mpsc::channel();
    let live = Arc::new(AtomicBool::new(false));
    let state = Arc::new(Mutex::new(State::default()));
    let ctl = Control {
        state: state.clone(),
        tx,
        live: live.clone(),
    };
    thread::spawn(move || {
        let path = dir.join("islemler.json");
        let mut s = State::default();
        let mut active = false;
        let mut plan = Plan::default();
        let mut api: Option<Api> = None;
        match Journal::load(&path) {
            Ok(j) => {
                s.journal_ready = true;
                s.journal = j;
                if !s.journal.positions.is_empty() {
                    s.msg =
                        "Önceki emirler var. Aynı anahtarla bağlanıp borsayı kontrol edin.".into();
                }
            }
            Err(e) => {
                state.lock().unwrap().msg = format!("{e} Yeni emirler kilitli.");
                return;
            }
        }
        let mut last_check = 0;
        let mut retry_at = 0;
        let mut tried = [0u64; 6];
        let mut denied = [0u64; 6];
        let mut last_day = day();
        loop {
            let cmd = match rx.recv_timeout(Duration::from_millis(200)) {
                Ok(c) => Some(c),
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
                Err(_) => None,
            };
            if last_day != day() {
                active = false;
                live.store(false, Ordering::SeqCst);
                last_day = day();
                s.msg = "Yeni gün. Yeniden başlatın.".into()
            }
            s.journal.rotate();
            if cmd.is_none() && !live.load(Ordering::SeqCst) {
                active = false
            }
            let connecting = matches!(&cmd, Some(Cmd::Connect(..)));
            let result = (|| -> Res<()> {
                if let Some(c) = cmd {
                    state.lock().unwrap().busy = true;
                    if matches!(&c, Cmd::Connect(..) | Cmd::Start(..) | Cmd::Refresh)
                        && now() < retry_at
                    {
                        return Err(format!(
                            "İstek sınırı · {} sn bekleyin",
                            retry_at.saturating_sub(now()).div_ceil(1000)
                        ));
                    }
                    match c {
                        Cmd::Markets(list) => {
                            require(
                                !active
                                    && !live.load(Ordering::SeqCst)
                                    && s.journal.positions.is_empty(),
                                "Önce durdurun ve açık emirleri kontrol edin",
                            )?;
                            require(markets::valid(&list), "Geçersiz veya tekrarlanan piyasa")?;
                            require(
                                s.journal.until.iter().all(|&t| t <= now())
                                    && s.journal
                                        .seen
                                        .iter()
                                        .all(|&t| t == 0 || t.saturating_add(2 * M) <= now()),
                                "Soğuma süresi dolunca piyasa değiştirilebilir",
                            )?;
                            let mut next = s.journal.clone();
                            next.markets = Some(list.clone());
                            next.save(&path)?;
                            s.journal = next;
                            let mut d = feed.lock().unwrap();
                            markets::apply(list);
                            *d = Feed {
                                epoch: d.epoch + 1,
                                status: "Yeni piyasalar yükleniyor".into(),
                                ..Default::default()
                            };
                            s.block = Default::default();
                            s.msg = "Piyasalar değişti.".into();
                        }
                        Cmd::Note(e) => {
                            s.journal.record(e);
                            s.journal.save(&path)?;
                        }

                        Cmd::Connect(key, secret) => {
                            require(!live.load(Ordering::SeqCst), "Önce durdurun")?;
                            let owner = format!("{:x}", Sha256::digest(key.as_bytes()));
                            require(
                                s.journal.positions.is_empty() || s.journal.owner == owner,
                                "Önceki pozisyonu açan anahtarla bağlanın",
                            )?;
                            require(
                                key.len() >= 12
                                    && secret.len() >= 12
                                    && key.bytes().all(|x| x.is_ascii_alphanumeric()),
                                "Geçersiz anahtar biçimi",
                            )?;
                            let a = Api {
                                offset: Default::default(),
                                a: agent(),
                                key,
                                secret,
                            };
                            a.clock()?;
                            // Preserve the monitoring session until the candidate has authenticated.
                            let mut candidate = s.clone();
                            a.account(&mut candidate)?;
                            s = candidate;
                            s.journal.owner = owner;
                            api = Some(a);
                            s.msg = if s.tradable {
                                "Binance TR bağlandı."
                            } else {
                                "Bakiye okundu. İşlem yetkisi veya komisyon uygun değil."
                            }
                            .into();
                            last_check = if s.journal.positions.is_empty() {
                                now()
                            } else {
                                0
                            }
                        }
                        Cmd::Disconnect => {
                            require(
                                s.journal.positions.is_empty(),
                                "İzlenen pozisyon varken bağlantı kesilemez",
                            )?;
                            active = false;
                            live.store(false, Ordering::SeqCst);
                            api = None;
                            s.connected = false;
                            s.tradable = false;
                            s.cash = 0.;
                            s.last = 0;
                            s.fee = 0.;
                            s.account_error.clear();
                            s.msg = "Bağlantı kesildi".into()
                        }
                        Cmd::Stop => {
                            active = false;
                            live.store(false, Ordering::SeqCst);
                            s.journal.record(Event::new(
                                "Durduruldu",
                                Some(plan.mode),
                                None,
                                "Yeni alımlar kapalı",
                            ));
                            s.journal.save(&path)?;
                            s.msg = "Yeni alımlar kapalı. Borsadaki emirler devam eder.".into()
                        }
                        Cmd::Refresh => {
                            last_check = 0;
                            s.msg = "Hesap kontrolü".into()
                        }
                        Cmd::Start(p, approved) => {
                            require(
                                approved == coins().map(str::to_string),
                                "Piyasa değişti. Planı yeniden onaylayın.",
                            )?;
                            require(
                                p.valid() && live_mode(p.mode) && live.load(Ordering::SeqCst),
                                "Plan geçersiz veya durduruldu",
                            )?;
                            let a = api.as_ref().ok_or("Önce bağlanın")?;
                            a.clock()?;
                            a.account(&mut s)?;
                            require(
                                s.tradable
                                    && s.cash >= p.budget
                                    && !s.journal.lock
                                    && now() >= s.journal.pause_until
                                    && s.journal.positions.is_empty(),
                                "Bakiye, yetki, günlük kilit veya açık emir var",
                            )?;
                            if s.journal.risk_base == 0. {
                                s.journal.risk_base = p.budget;
                            }
                            s.journal.check_limit(0., p.budget);
                            s.journal.save(&path)?;
                            require(!s.journal.lock, "Günlük risk kilidi")?;
                            s.journal.record(Event::new(
                                "Canlı başlat",
                                Some(p.mode),
                                None,
                                &format!("{:.2} TL", p.budget),
                            ));
                            s.journal.save(&path)?;
                            plan = p;
                            active = true;
                            tried = [0; 6];
                            s.block = Default::default();
                            s.msg = "Gerçek mod · Kapanış ve test kontrolü".into();
                        }
                    }
                }
                if let Some(a) = api.as_ref() {
                    if now() >= retry_at
                        && now().saturating_sub(last_check)
                            >= if s.journal.positions.is_empty() {
                                30000
                            } else {
                                6000
                            }
                    {
                        state.lock().unwrap().busy = true;
                        poll_state(
                            &mut s,
                            |s| a.account(s).map(|_| ()),
                            |s| monitor(a, s, &path),
                        )?;
                        last_check = now();
                        if s.msg.starts_with("Borsadaki emirleri kontrol edin!")
                            || s.msg == "Hesap kontrolü"
                        {
                            s.msg = if active {
                                "Hesap ve emirler güncellendi.".into()
                            } else {
                                "Hesap ve emirler güncellendi. Yeni alımlar kapalı.".into()
                            };
                        }
                    }
                    if active && live.load(Ordering::SeqCst) && plan.valid() {
                        require(s.tradable, "İşlem yetkisi değişti")?;
                        let marked_loss = {
                            let f = feed.lock().unwrap();
                            s.journal
                                .positions
                                .iter()
                                .filter_map(|p| {
                                    let q = f.rows[p.k].book;
                                    if q.bid > 0. && q.at.abs_diff(now()) <= 2500 {
                                        Some(p.loss_at(q.bid))
                                    } else {
                                        None
                                    }
                                })
                                .sum::<f64>()
                        };
                        s.journal.check_limit(marked_loss, plan.budget);
                        if s.journal.lock {
                            s.journal.save(&path)?;
                            return Err(s.journal.reason.clone());
                        }
                        for k in 0..6 {
                            if !s.exits_fresh(now(), None) {
                                last_check = 0;
                                break;
                            }
                            if !live.load(Ordering::SeqCst) {
                                break;
                            }
                            if !plan.on[k] {
                                continue;
                            }
                            let mut ref_bar = None;
                            let check = {
                                let f = feed.lock().unwrap();
                                if !f.connected {
                                    Err("WebSocket bekleniyor".into())
                                } else if let Err(e) = s
                                    .journal
                                    .permit(k, f.rows[k].bars.last().map_or(1, |b| b.t))
                                {
                                    Err(e)
                                } else {
                                    ref_bar = f.rows[k].bars.last().copied();
                                    gate(&f.rows[k], plan.mode, s.fee)
                                }
                            };
                            let b = match check {
                                Ok(b) => b,
                                Err(e) => {
                                    if matches!(
                                        e.as_str(),
                                        "Geçmiş test yetersiz veya zararlı"
                                            | "Yüksek maliyet testi geçilmedi"
                                    ) {
                                        if let Some(bar) = ref_bar.filter(|b| b.t > denied[k]) {
                                            let mut ev = Event::new(
                                                "Test engeli",
                                                Some(plan.mode),
                                                Some(k),
                                                &e,
                                            );
                                            ev.price = Some(bar.c);
                                            s.journal.record(ev);
                                            s.journal.save(&path)?;
                                            denied[k] = bar.t;
                                        }
                                    }
                                    s.block[k] = e;
                                    continue;
                                }
                            };
                            if let Err(e) = s.journal.permit(k, b.t) {
                                s.block[k] = e;
                                continue;
                            }
                            if tried[k] == b.t {
                                continue;
                            }
                            tried[k] = b.t;
                            s.block[k] = "Emir denetimi".into();
                            state.lock().unwrap().busy = true;
                            if let Err(e) = attempt(a, &mut s, k, &plan, &feed, &path, &live) {
                                let mut event =
                                    Event::new("Emir uyarısı", Some(plan.mode), Some(k), &e);
                                if let Some(pos) = s.journal.positions.iter().find(|x| x.k == k) {
                                    event.order = pos.id.clone();
                                }
                                s.journal.record(event);
                                s.journal.save(&path)?;
                                s.block[k] = e.clone();
                                s.msg = format!("{} · {e}", coins()[k]);
                                if s.journal.positions.iter().any(|p| !p.protected)
                                    || rate_limited(&e)
                                    || e.contains("Günlük")
                                    || e.contains("kaydedilemedi")
                                    || e.contains("günlüğü")
                                    || e.contains("İmza")
                                    || e.contains("yetki")
                                {
                                    return Err(e);
                                }
                            }
                        }
                    }
                }
                Ok(())
            })();
            if let Err(e) = result {
                if connecting {
                    s.account_error = e.clone();
                }
                if rate_limited(&e) {
                    let directed = http_retry_at();
                    retry_at = if directed > now() {
                        directed
                    } else {
                        now() + 60000
                    };
                    s.retry_at = retry_at;
                    for p in &mut s.journal.positions {
                        p.protected = false;
                    }
                }
                s.tradable = false;
                active = false;
                live.store(false, Ordering::SeqCst);
                s.msg = if s.journal.positions.is_empty() {
                    e
                } else {
                    format!("Borsadaki emirleri kontrol edin! Alış ve bağlı satışı elle doğrulayın. {e}")
                };
                if s.journal
                    .events
                    .front()
                    .is_none_or(|ev| ev.detail != s.msg || ev.kind != "Uyarı")
                {
                    s.journal.record(Event::new("Uyarı", None, None, &s.msg));
                    if let Err(err) = s.journal.save(&path) {
                        s.msg.push_str(&format!(" · {err}"));
                    }
                }
                last_check = now()
            }
            *state.lock().unwrap() = s.clone();
        }
    });
    ctl
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalp_profit_uses_cash_after_rounding() {
        let fee = 0.0015;
        let z = quote_mode(&rules(), q(), 100., fee, 2.5, SCALP).unwrap();
        assert_eq!(dec(z.stop), "99.65");
        assert_eq!(dec(z.floor), "99.35");
        let sold = units(0.996);
        let cost = real(z.qty) * 100.;
        let needed = cost * (1. + fee) * 1.004;
        assert!(real(sold) * real(z.target) * (1. - fee) >= needed);
        assert!(real(sold) * real(z.target - z.tick) * (1. - fee) < needed);
        assert!(scalp_target(cost, z.qty, fee, z.tick) < z.target);
        assert!(quote_mode(&rules(), q(), 100., fee, 2.5, 11).is_err());
    }
    #[test]
    fn micro_respects_depth_and_cash_risk() {
        let mut m = rules();
        m["filters"][1]["stepSize"] = V::from("0.00001");
        let b = Book {
            aq: 0.12,
            bq: 0.14,
            ..q()
        };
        let z = quote_mode(&m, b, 25., 0.0015, 0.125, MICRO).unwrap();
        assert_eq!(z.qty, units(0.12));
        let sold = real(z.qty * 9985 / 10000 / z.step * z.step);
        assert!(real(z.qty) * b.ask * 1.0015 - sold * real(z.floor) * 0.9985 <= 0.125);
        assert_eq!(dec(z.stop), "99.8");
        assert_eq!(dec(z.floor), "99.65");
        assert!(quote_mode(&m, b, 10., 0.0015, 0.05, MICRO).is_err());
        assert!(quote_mode(&m, Book { aq: 0.05, ..b }, 25., 0.0015, 0.125, MICRO).is_err());
    }
    #[test]
    fn small_replay_rejects_unsellable_lots() {
        let mut m = rules();
        m["filters"][1]["stepSize"] = V::from("0.00001");
        let mut r = Row::default();
        for i in 0..125 {
            r.bars.push(Bar {
                t: i * M,
                o: 100.,
                c: 100.,
                l: 100.,
                h: 100.,
                v: 2.,
            });
            r.bits.push(0);
        }
        r.bits[119] = 1 << MICRO;
        r.bars[120].h = 102.;
        let mut p = Plan {
            mode: MICRO,
            budget: 25.,
            on: [true, false, false, false, false, false],
        };
        let a = sized_test(&r, &m, &p, 0.0015, 0.0005, 0.125);
        assert!(a.n == 1 && a.net > 0.);
        assert!((a.net * p.part() - (a.gross - a.commission - a.dust)).abs() < 1e-9);
        let stress = sized_test(&r, &m, &p, 0.0015, 0.0015, 0.125);
        assert!(stress.n == 1 && stress.net > 0. && stress.net < a.net);
        p.budget = 10.;
        assert_eq!(sized_test(&r, &m, &p, 0.0015, 0.0005, 0.05).n, 0);
    }
    #[test]
    fn sized_replay_uses_closed_volume_and_observes_attempt_and_loss_limits() {
        let mut m = rules();
        m["filters"][1]["stepSize"] = V::from("0.00001");
        let p = Plan {
            mode: MICRO,
            budget: 25.,
            on: [true, false, false, false, false, false],
        };
        let mut r = Row::default();
        let closed = |row: &Row| sized_test(row, &m, &p, 0.0015, 0.0005, 0.125).n;
        for i in 0..181 {
            r.bars.push(Bar {
                t: i * M,
                o: 100.,
                c: 100.,
                l: 100.,
                h: 102.,
                v: 2.,
            });
            r.bits.push(1 << MICRO);
            if i == 120 {
                r.bars[119].v = 0.05;
                assert_eq!(closed(&r), 0);
                r.bars[119].v = 2.;
                assert_eq!(closed(&r), 1);
            }
            if i == 179 {
                assert_eq!(closed(&r), 6);
            }
        }
        assert_eq!(closed(&r), 7);
        // Stops on minutes 120 and 136 pause entries until minute 197.
        for bar in &mut r.bars {
            bar.l = 99.;
        }
        assert_eq!(closed(&r), 2);
    }
    fn rules() -> V {
        serde_json::json!({"type":1,"ocoEnable":1,"spotTradingEnable":1,"orderTypes":["LIMIT","STOP_LOSS_LIMIT"],"filters":[{"filterType":"PRICE_FILTER","minPrice":"0.01","maxPrice":"1000000","tickSize":"0.01"},{"filterType":"LOT_SIZE","stepSize":"0.001","minQty":"0.001","maxQty":"9999"},{"filterType":"NOTIONAL","minNotional":"10"}]})
    }
    fn q() -> Book {
        Book {
            id: 1,
            at: now(),
            bid: 99.99,
            ask: 100.,
            bq: 2.,
            aq: 3.,
        }
    }
    #[test]
    fn allocation() {
        let p = Plan {
            budget: 500.,
            on: [false, true, true, true, true, true],
            mode: 1,
        };
        assert!(p.valid());
        assert_eq!(p.part(), 100.)
    }
    #[test]
    fn tick_fee_stop() {
        let x = quote(&rules(), q(), 100., 0.0015, 2.5).unwrap();
        assert_eq!(dec(x.qty), "0.998");
        assert_eq!(dec(x.stop), "99.55");
        assert_eq!(dec(x.floor), "99.1");
        assert!(real(x.target) * (1.0f64 - 0.0015).powi(2) >= 100. * (1. + TARGET));
        assert!(real(x.qty) * 100. * 1.0015 <= 100.);
    }
    #[test]
    fn risk_sizes_after_tick_rounding() {
        let book = Book { ask: 99.99, ..q() };
        let x = quote(&rules(), book, 180., 0.0015, 1.).unwrap();
        let loss = book.ask * 1.0015 - real(x.floor) * 0.9985;
        assert!(real(x.qty) * loss <= 1.);
        assert!(real(x.qty + x.step) * loss > 1.);
        assert!(quote(&rules(), book, 180., 0.0015, 0.01).is_err());
    }
    #[test]
    fn cannot_buy_if_exit_unsafe() {
        let mut m = rules();
        assert!(quote(&m, q(), 10., 0.0015, 2.5).is_err());
        assert!(quote(&m, q(), 100., 0.005, 2.5).is_err());
        m["ocoEnable"] = V::from(0);
        assert!(quote(&m, q(), 100., 0.0015, 2.5).is_err());
    }
    #[test]
    fn journal_safety() {
        let mut j = Journal::default();
        j.seen[0] = 1;
        assert!(j.permit(0, 1).is_err());
        j.tries = vec![now(); 6];
        assert!(j.permit(0, 2).is_err());
        j.tries.clear();
        j.lock = true;
        assert!(j.permit(0, 2).is_err());
        j.lock = false;
        j.positions.push(Position::default());
        assert!(j.open_loss(&Feed::default()).is_err());
        assert!(j.permit(0, 2).is_err());
    }
    #[test]
    fn numeric_fields() {
        assert!(val(&V::from("NaN")).is_err());
        assert_eq!(val(&V::from("25.2")).unwrap(), 25.2);
        assert!(int(&V::Null).is_err());
        assert_eq!(dec(1), "0.00000001");
    }
}
#[cfg(test)]
mod monitoring {
    use super::*;
    use serde_json::json;
    fn fixture() -> State {
        let mut s = State::default();
        s.journal.positions.push(Position {
            mode: Some(0),
            bought: false,
            k: 1,
            id: "example".into(),
            entry: 100.,
            qty: 1.,
            sell_qty: 0.,
            floor: 99.1,
            fee: 0.0015,
            protected: false,
        });
        s
    }
    fn pair(id: &str, h: i32, l: i32) -> Res<V> {
        if id == "example" {
            return Ok(json!({"status":2,"executedQty":"1","executedQuoteQty":"100"}));
        }
        let high = id.ends_with('h');
        let status = if high { h } else { l };
        Ok(
            json!({"status":status,"origQty":1,"type":if high{1}else{4},"orderListId":"45","price":if high{101.0}else{99.1},"stopPrice":"99.55","executedQty":if status==2{1}else{0},"executedQuoteQty":if high{101.}else{99.1}}),
        )
    }
    #[test]
    fn exit_freshness_exempts_only_the_staged_buy() {
        let mut s = fixture();
        assert!(!s.exits_fresh(100, None));
        assert!(s.exits_fresh(100, Some("example")));
        s.journal.positions[0].protected = true;
        s.journal.positions[0].sell_qty = 1.;
        assert!(!s.exits_fresh(100, None));
        s.exits_checked = 100;
        assert!(!s.exits_fresh(99, None));
        assert!(s.exits_fresh(30_100, None));
        assert!(!s.exits_fresh(30_101, None));
        let mut staged = s.journal.positions[0].clone();
        staged.id = "staged".into();
        staged.k = 2;
        staged.protected = false;
        s.journal.positions.push(staged);
        assert!(!s.exits_fresh(100, None));
        assert!(s.exits_fresh(100, Some("staged")));
        assert!(!s.exits_fresh(30_101, Some("staged")));
    }
    #[test]
    fn open_risk_counts_only_verified_sell_proceeds() {
        let path = test_file("coverage");
        let mut s = fixture();
        s.journal.positions[0].sell_qty = 0.985;
        let open = |id: &str, qty: f64| -> Res<V> {
            let mut v = pair(id, 0, 0)?;
            if id != "example" {
                v["origQty"] = json!(qty);
            }
            Ok(v)
        };
        reconcile(|id, _, _| open(id, 0.99), &mut s, &path).unwrap();
        assert_eq!(s.journal.positions[0].sell_qty, 0.99);
        let mut f = Feed::default();
        f.rows[1].book = Book {
            id: 1,
            at: now(),
            bid: 100.,
            ask: 100.01,
            ..Book::default()
        };
        let expected = 100. * 1.0015 - 0.99 * 99.1 * 0.9985;
        assert!((s.journal.open_loss(&f).unwrap() - expected).abs() < 1e-8);
        assert!(reconcile(|id, _, _| open(id, 0.98), &mut s, &path).is_err());
        assert!(s.journal.open_loss(&f).is_err());
        assert!(!s.exits_fresh(now(), None));
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn confirmed_fill_without_oco_needs_manual_review() {
        let path = test_file("missing-oco");
        let mut s = fixture();
        let error = reconcile(
            |id, _, _| {
                if id == "example" {
                    pair(id, 0, 0)
                } else {
                    Err("OCO bulunamadı".into())
                }
            },
            &mut s,
            &path,
        )
        .unwrap_err();
        assert!(error.contains("elle kontrol"));
        assert!(s.journal.positions[0].bought && !s.journal.positions[0].protected);
        assert!(s.journal.permit(2, 123).is_err());
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn scalp_rearms_only_after_confirmed_sale() {
        let mut s = fixture();
        let path = test_file("scalp");
        s.journal.positions[0].mode = Some(SCALP);
        reconcile(|id, _, _| pair(id, 0, 0), &mut s, &path).unwrap();
        assert!(s.journal.permit(1, 123).is_err());
        let before = now();
        reconcile(|id, _, _| pair(id, 2, 3), &mut s, &path).unwrap();
        assert!(s.journal.positions.is_empty() && s.journal.pnl > 0.);
        let until = s.journal.until[1];
        assert!(until > before && until <= now() + M && until % M == 0);
        s.journal.until[1] = 0;
        s.journal.seen[1] = 123;
        assert!(s.journal.permit(1, 123).is_err());
        assert!(s.journal.permit(1, 124).is_ok());
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn damaged_journal_disables_worker() {
        let dir = test_file("worker");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("islemler.json");
        fs::write(&path, "{}").unwrap();
        let ctrl = worker(Shared::default(), dir.clone());
        for _ in 0..200 {
            if !ctrl.state.lock().unwrap().msg.is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let s = ctrl.state.lock().unwrap();
        assert!(
            !s.journal_ready
                && s.msg.contains("kilitli")
                && !s.tradable
                && !ctrl.live.load(Ordering::SeqCst)
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "{}");
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    fn test_file(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "yedi30-{}-{}-{tag}.json",
            std::process::id(),
            now()
        ))
    }
    #[test]
    fn restart_requires_new_oco_confirmation() {
        let path = test_file("restart");
        let mut s = fixture();
        s.journal.owner = "a".repeat(64);
        reconcile(|id, _, _| pair(id, 0, 0), &mut s, &path).unwrap();
        s.journal = Journal::load(&path).unwrap();
        assert!(s.journal.positions[0].bought && !s.journal.positions[0].protected);
        assert!(reconcile(
            |_, _, _| Ok(json!({"status":3,"executedQty":0})),
            &mut s,
            &path
        )
        .is_err());
        assert_eq!(s.journal.positions.len(), 1);
        reconcile(|id, _, _| pair(id, 0, 0), &mut s, &path).unwrap();
        assert!(s.journal.positions[0].protected);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn invalid_or_incomplete_journal_is_preserved() {
        let path = test_file("broken");
        assert!(Journal::load(&path).is_ok());
        let tmp = path.with_extension("next");
        fs::write(&tmp, b"partial").unwrap();
        assert!(Journal::load(&path).is_err());
        assert_eq!(fs::read(&tmp).unwrap(), b"partial");
        fs::remove_file(tmp).unwrap();
        for bad in ["{}", "{", "null"] {
            fs::write(&path, bad).unwrap();
            assert!(Journal::load(&path).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), bad);
        }
        Journal::default().save(&path).unwrap();
        assert!(Journal::load(&path).is_ok());
        let mut j = fixture().journal;
        j.owner = "b".repeat(64);
        j.positions.push(j.positions[0].clone());
        j.save(&path).unwrap();
        assert!(Journal::load(&path).is_err());
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn failed_writes_keep_last_committed_state() {
        let bad = test_file("missing").join("journal.json");
        let mut j = Journal::default();
        let mut s = fixture();
        assert!(j
            .stage_buy(s.journal.positions[0].clone(), 10, &bad)
            .is_err());
        assert!(
            j.positions.is_empty() && j.events.is_empty() && j.tries.is_empty() && j.seen[1] == 0
        );
        s.journal.positions[0].bought = true;
        assert!(reconcile(|id, _, _| pair(id, 2, 3), &mut s, &bad).is_err());
        assert_eq!(s.journal.positions.len(), 1);
        assert!(s.journal.events.is_empty() && s.journal.pnl == 0.);
        let path = test_file("retry");
        reconcile(|id, _, _| pair(id, 2, 3), &mut s, &path).unwrap();
        assert_eq!(s.journal.events.len(), 1);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn inconsistent_exit_never_books_profit() {
        let path = test_file("partial");
        let mut s = fixture();
        for (h, l) in [(0, 0), (2, 3), (3, 2), (1, 3)] {
            reconcile(|id, _, _| pair(id, 0, 0), &mut s, &path).unwrap();
            assert!(reconcile(
                |id, _, _| {
                    let mut v = pair(id, h, l)?;
                    if id.ends_with(if l == 2 { 'h' } else { 's' }) {
                        v["executedQty"] = json!(0.1);
                    }
                    Ok(v)
                },
                &mut s,
                &path
            )
            .is_err());
            assert!(!s.journal.positions[0].protected);
            assert_eq!(s.journal.pnl, 0.);
        }
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn rate_limit_invalidates_unchecked_protection() {
        let path = test_file("rate");
        let mut s = fixture();
        s.journal.positions[0].protected = true;
        let mut p = s.journal.positions[0].clone();
        p.k = 0;
        p.id = "second".into();
        s.journal.positions.push(p);
        assert!(reconcile(
            |id, _, _| {
                assert_eq!(id, "example");
                Err("HTTP 429".into())
            },
            &mut s,
            &path
        )
        .is_err());
        assert!(s.journal.positions.iter().all(|p| !p.protected));
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn one_failure_does_not_hide_other_exit() {
        let mut s = fixture();
        let mut bad = s.journal.positions[0].clone();
        bad.id = "bad".into();
        bad.k = 0;
        s.journal.positions.insert(0, bad);
        let path = std::env::temp_dir().join(format!(
            "yedi-independent-{}-{}.json",
            std::process::id(),
            now()
        ));
        let err = poll_state(
            &mut s,
            |_| Err("çevrimdışı".into()),
            |s| {
                reconcile(
                    |id, _, _| {
                        if id == "bad" {
                            Err("yanıt yok".into())
                        } else {
                            pair(id, 2, 3)
                        }
                    },
                    s,
                    &path,
                )
            },
        )
        .unwrap_err();
        assert!(err.contains("çevrimdışı") && err.contains("BTC") && err.contains("yanıt yok"));
        assert_eq!(s.journal.positions.len(), 1);
        assert_eq!(s.journal.positions[0].id, "bad");
        assert!(s.journal.pnl > 0.);
        let pnl = s.journal.pnl;
        let mut restored: State = Default::default();
        restored.journal = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(restored.journal.pnl, pnl);
        assert_eq!(restored.journal.positions.len(), 1);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn stale_balance_is_never_fresh() {
        let mut s = fixture();
        s.connected = true;
        s.last = 1000;
        s.fee = 0.001;
        assert_eq!(s.verified_fee(1001), Some(0.001));
        assert!(!s.fresh(999));
        assert!(s.verified_fee(46001).is_none());
        s.last = 0;
        assert!(!s.fresh(3));
    }
    #[test]
    fn respect_rate_limit() {
        assert!(poll_state(
            &mut fixture(),
            |_| Err("HTTP 429".into()),
            |_| panic!("unexpected polling")
        )
        .is_err());
    }
    #[test]
    fn track_then_close_once() {
        let path = std::env::temp_dir().join(format!(
            "yedi-monitor-{}-{}.json",
            std::process::id(),
            now()
        ));
        let mut s = fixture();
        reconcile(|id, _, _| pair(id, 0, 0), &mut s, &path).unwrap();
        assert!(s.journal.positions[0].protected);
        s.journal = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        reconcile(|id, _, _| pair(id, 2, 3), &mut s, &path).unwrap();
        let net = s.journal.pnl;
        assert!(net > 0. && s.journal.positions.is_empty());
        reconcile(|_, _, _| panic!("duplicate settlement"), &mut s, &path).unwrap();
        assert_eq!(net, s.journal.pnl);
        let j: Journal = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            j.events.iter().map(|x| x.kind.as_str()).collect::<Vec<_>>(),
            vec!["Hedef satışı", "Koruma", "Alış"]
        );
        assert_eq!(j.events[0].net, Some(net));
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn missing_or_partial_exit_remains_blocked() {
        let mut s = fixture();
        let path = PathBuf::new();
        assert!(reconcile(|id, _, _| pair(id, 1, 3), &mut s, &path).is_err());
        assert!(reconcile(|_, _, _| Err("no response".into()), &mut s, &path).is_err());
        assert!(!s.journal.positions[0].protected);
        assert!(s.journal.permit(1, 1).is_err());
    }
    #[test]
    fn loss_uses_long_cooldown() {
        let mut s = fixture();
        let path =
            std::env::temp_dir().join(format!("yedi-loss-{}-{}.json", std::process::id(), now()));
        reconcile(|id, _, _| pair(id, 3, 2), &mut s, &path).unwrap();
        assert!(s.journal.pnl < 0. && s.journal.until[1] > now() + 14 * M);
        assert_eq!(s.journal.events[0].kind, "Stop satışı");
        assert_eq!(s.journal.events[0].net, Some(s.journal.pnl));
        assert!(s.journal.permit(1, 5).is_err());
        fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod risk23_tests {
    use super::*;
    #[test]
    fn consecutive_losses_survive_restart() {
        let mut j: Journal = serde_json::from_str("{}").unwrap();
        let t = now();
        j.settle(-1., t);
        j.settle(0.3, t);
        j.settle(-1., t);
        assert!(j.permit(0, 1).is_ok());
        j.settle(-1., t);
        let mut restored: Journal =
            serde_json::from_slice(&serde_json::to_vec(&j).unwrap()).unwrap();
        assert_eq!(restored.pause_until, t + 60 * M);
        assert!(restored.permit(2, 1).is_err());
        restored.pause_until = t - 1;
        assert!(restored.permit(2, 1).is_ok());
    }
    #[test]
    fn trailing_and_daily_limits() {
        let mut j = Journal {
            risk_base: 500.,
            ..Default::default()
        };
        j.settle(6., now());
        j.check_limit(4., 5000.);
        assert!(!j.lock);
        j.check_limit(5., 5000.);
        assert!(j.lock);
        assert!(j.reason.contains("Kâr"));
        j.day = day() - 1;
        j.rotate();
        assert!(!j.lock);
        assert_eq!(j.peak, 0.);
        j.risk_base = 500.;
        j.settle(-10., now());
        assert!(j.lock);
        assert!(j.reason.contains("Günlük"));
    }
    #[test]
    fn research_never_trades() {
        for mode in [3, 4, 5, 6, 7, 8, 9, 10, 11, REBOUND, SURGE] {
            assert_eq!(
                gate(&Row::default(), mode, 0.0015).unwrap_err(),
                "Analize özel strateji"
            );
        }
    }
}

#[test]
fn old_positions_migrate_without_made_up_fills() {
    let old = r#"{"positions":[{"k":0,"id":"old1","entry":1.0,"qty":100.0,"floor":0.99,"fee":0.0015,"protected":true}]}"#;
    let j: Journal = serde_json::from_str(old).unwrap();
    assert!(j.events.is_empty() && j.positions[0].mode.is_none() && !j.positions[0].bought);
}

pub fn preflight(m: &V, q: Book, budget: f64, part: f64, fee: f64) -> Res<f64> {
    preflight_mode(m, q, budget, part, fee, MICRO)
}
pub fn preflight_mode(m: &V, q: Book, budget: f64, part: f64, fee: f64, mode: usize) -> Res<f64> {
    q.check(q.at)?;
    let z = quote_mode(m, q, part, fee, budget * 0.005, mode)?;
    Ok(real(z.qty) * real(z.price) * (1. + fee))
}
// Buy fee is paid once in base, sale fee in quote. Live sizing still reserves
// the more conservative bound because fee currency is unknown before the fill.
fn sale_units(z: &Quote, charge: f64) -> i128 {
    z.qty * (S - (charge * S as f64).ceil() as i128) / S / z.step * z.step
}
pub fn sized_test(r: &Row, m: &V, p: &Plan, fee: f64, slip: f64, risk: f64) -> Stats {
    let mut stats = Stats::default();
    let Some(tick) = m["filters"]
        .as_array()
        .and_then(|x| x.iter().find(|x| x["filterType"] == "PRICE_FILTER"))
        .and_then(|x| num(&x["tickSize"]))
        .filter(|v| *v > 0.)
    else {
        return stats;
    };
    // Keep the same order policy under stress, but debit the higher execution fees.
    let charge = if slip >= 0.0015 { fee.max(0.003) } else { fee };
    let mut pos: Option<(Quote, f64, f64, bool)> = None;
    // Each row is an independent replay. Share the live loss-streak policy.
    let mut journal = Journal::default();
    let mut next = 0u64;
    let mut cash = p.part();
    let mut peak = cash;
    if cash < 10. || !matches!(p.mode, SCALP | MICRO) {
        return stats;
    }
    let mut day_id = u64::MAX;
    for (i, b) in r.bars.iter().enumerate().skip(120) {
        let d = (b.t + 10_800_000) / 86_400_000;
        if d != day_id {
            day_id = d;
            journal.pnl = 0.;
            journal.peak = 0.;
            journal.lock = false;
            journal.risk_base = p.budget;
        }
        journal.tries.retain(|&t| b.t.saturating_sub(t) < 60 * M);
        // Prior closed volume is a liquidity proxy, not historical book depth.
        let depth = r.bars[i - 1].v;
        if pos.is_none()
            && !journal.lock
            && b.t >= next.max(journal.pause_until)
            && journal.tries.len() < 6
            && depth > 0.
            && r.bits.get(i - 1).is_some_and(|x| x & (1 << p.mode) != 0)
        {
            let ask = (b.o * (1. + slip) / tick).ceil() * tick;
            let book = Book {
                ask,
                aq: depth,
                bq: depth,
                ..Default::default()
            };
            if let Ok(z) = quote_mode(m, book, cash.min(p.part()), fee, risk, p.mode) {
                let cost = real(z.price) * real(z.qty);
                let bound = cost * (1. + fee);
                if bound <= cash
                    && bound - real(z.floor) * real(sale_units(&z, fee)) * (1. - fee)
                        <= risk.min(journal.room(p.budget)) + 1e-8
                {
                    journal.tries.push(b.t);
                    if b.v <= 0. {
                        // A submitted but unfilled order still consumes an attempt.
                        continue;
                    }
                    let sold = sale_units(&z, charge);
                    if sold < z.lo || sold * z.floor < z.min * S || sold * 100 < 98 * z.qty {
                        stats.blocked = true;
                        stats.open = true;
                        return stats;
                    }
                    pos = Some((z, cost, real(sold), false));
                }
            }
        }
        if let Some((z, cost, sell, hit)) = &mut pos {
            let floor = real(z.floor);
            let stop = real(z.stop);
            let exit = if b.v <= 0. {
                None
            } else if *hit {
                (b.h > floor).then_some(floor)
            } else if b.l <= stop {
                *hit = true;
                (b.o >= floor).then_some((b.o.min(stop) * (1. - slip)).max(floor))
            } else {
                (b.h > real(z.target)).then_some(real(z.target))
            };
            let value = cash - *cost + *sell * exit.unwrap_or(b.c * (1. - slip)) * (1. - charge);
            peak = peak.max(value);
            stats.dd = stats.dd.max(1. - value / peak);
            stats.net = value / p.part() - 1.;
            if let Some(price) = exit {
                let qty = real(z.qty);
                stats.gross += qty * price - *cost;
                stats.commission += (qty + *sell) * price * charge;
                stats.dust += (qty * (1. - charge) - *sell).max(0.) * price;
                stats.n += 1;
                stats.wins += u32::from(value > cash);
                journal.settle(value - cash, b.t + M);
                next = b.t + if *hit || value <= cash { 16 * M } else { M };
                cash = value;
                pos = None;
            }
        }
    }
    stats.open = pos.is_some();
    stats
}
#[test]
fn account_recovery_preserves_unrelated_warnings() {
    let mut s = State {
        account_error: "ağ".into(),
        msg: "Hesap · ağ".into(),
        ..Default::default()
    };
    let data = serde_json::json!({"accountAssets":[]});
    parse_account(&data, &mut s).unwrap();
    assert!(s.account_error.is_empty() && s.fresh(now()));
    assert_ne!(s.msg, "Hesap · ağ");
    s.account_error = "ağ".into();
    s.msg = "Emri kontrol edin".into();
    parse_account(&data, &mut s).unwrap();
    assert_eq!(s.msg, "Emri kontrol edin");
}
#[test]
fn account_limit_stops_order_poll() {
    let mut s = State::default();
    assert!(poll_state(&mut s, |_| Err("İstek sınırı (418)".into()), |_| panic!()).is_err());
}
#[test]
fn time_skew_and_account_variants() {
    assert_eq!(clock_delta(100000, 100200, 96100), Ok(-4000));
    assert!(clock_delta(100000, 102100, 101000).is_err());
    assert!(clock_delta(100000, 100020, 1).is_err());
    let mut s = State::default();
    parse_account(&serde_json::json!({"accountAssets":[{"asset":"TRY","free":"24.30"}],"canTrade":true,"fiatMakerCommission":"0.001","fiatTakerCommission":0.0015}),&mut s).unwrap();
    assert!(s.connected && s.tradable && s.cash == 24.30);
    parse_account(
        &serde_json::json!({"accountAssets":[],"canTrade":false}),
        &mut s,
    )
    .unwrap();
    assert!(s.connected && !s.tradable && s.cash == 0.);
}

#[cfg(not(windows))]
pub fn public_diagnostics() -> Res<()> {
    let a = Api {
        a: agent(),
        offset: Default::default(),
        key: Secret::new(String::new()),
        secret: Secret::new(String::new()),
    };
    a.clock()?;
    println!("Binance TR saat farkı {} ms", a.offset.get());
    let list = markets::fetch(&a.a)?;
    println!("{} piyasa", list.data.len());
    Ok(())
}
#[test]
fn malformed_private_response_does_not_enable_orders() {
    let mut s = State {
        connected: true,
        tradable: true,
        last: now(),
        ..Default::default()
    };
    assert!(parse_account(&serde_json::json!({"canTrade":true}), &mut s).is_err());
    assert!(!s.tradable && !s.fresh(now()));
}
#[test]
fn commission_and_step_applied_once() {
    let z = Quote {
        qty: units(0.998),
        step: units(0.001),
        tick: units(0.01),
        lo: 1,
        min: 1,
        price: units(100.),
        target: 0,
        stop: 0,
        floor: 0,
    };
    assert_eq!(sale_units(&z, 0.0015), units(0.996));
    assert_eq!(sale_units(&z, 0.003), units(0.995));
    let net = real(sale_units(&z, 0.0015)) * 100. * 0.9985 - real(z.qty) * 100.;
    assert!((net + 0.3494).abs() < 1e-10);
}
