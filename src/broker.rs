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
    pub floor: f64,
    pub fee: f64,
    pub protected: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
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
    fn load(path: &PathBuf) -> Res<Self> {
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
            j.positions.len() <= 2 && j.streak < 2 && j.risk_base >= 0. && j.peak >= 0.,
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
                p.k < COINS.len()
                    && !p.id.is_empty()
                    && p.id.bytes().all(|c| c.is_ascii_alphanumeric())
                    && p.entry > p.floor
                    && p.floor > 0.
                    && p.entry < 1e11
                    && units(p.qty) > 0
                    && p.qty < 1e11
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
            risk += (p.entry * (1. + p.fee) - p.floor.min(q.bid) * (1. - p.fee)).max(0.) * p.qty;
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
    pub fn fresh(&self, t: u64) -> bool {
        self.connected && self.last > 0 && self.last <= t && t - self.last <= 45000
    }
    pub fn verified_fee(&self, t: u64) -> Option<f64> {
        (self.fresh(t) && (0.0..=0.003).contains(&self.fee)).then_some(self.fee)
    }
}
pub enum Cmd {
    Note(Event),
    Connect(Secret, Secret),
    Disconnect,
    Start(Plan),
    Stop,
    Refresh,
}
pub struct Control {
    pub state: Arc<Mutex<State>>,
    pub tx: mpsc::Sender<Cmd>,
    pub live: Arc<AtomicBool>,
}
struct Api {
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
        let t = now();
        let server = self.public("common/time")?["timestamp"]
            .as_u64()
            .ok_or("Saat okunamadı")?;
        require(
            now().saturating_sub(t) < 2500 && server.abs_diff((t + now()) / 2) < 1200,
            "Saat sapması veya yüksek gecikme",
        )
    }
    fn req(&self, post: bool, path: &str, params: &str) -> Res<V> {
        let payload = format!(
            "{}{}recvWindow=5000&timestamp={}",
            params,
            if params.is_empty() { "" } else { "&" },
            now()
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
        require(v["code"] == 0 && !v["data"].is_null(), "Emir yanıtı eksik")?;
        Ok(v["data"].clone())
    }
    fn account(&self, s: &mut State) -> Res<V> {
        s.last = 0;
        s.tradable = false;
        let d = self.req(false, "account/spot", "")?;
        s.cash = balance(&d, "TRY")?;
        s.fee = num(&d["fiatMakerCommission"])
            .zip(num(&d["fiatTakerCommission"]))
            .filter(|(m, t)| *m >= 0. && *t >= 0.)
            .map(|(m, t)| m.max(t))
            .unwrap_or(1.);
        s.tradable = (num(&d["canTrade"]) == Some(1.) || d["canTrade"] == true) && s.fee <= 0.003;
        s.connected = true;
        s.last = now();
        Ok(d)
    }
    fn detail(&self, id: &str, k: usize, side: i32) -> Res<V> {
        let v = self.req(false, "orders/detail", &format!("clientId={id}"))?;
        require(
            v["symbol"] == format!("{}_TRY", COINS[k])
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
        let p = if k == 4 {
            ticker("BNB-USDT")? * ticker("USDT-TRY")?
        } else {
            ticker(&format!("{}-TRY", COINS[k]))?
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
    let floor = px * (if mode == SCALP { 9935 } else { 9910 }) / 10000 / tick * tick;
    let loss_per_unit = q.ask * (1. + fee) - real(floor) * (1. - fee);
    require(
        risk.is_finite() && risk > 0. && loss_per_unit > 0.,
        "Risk payı geçersiz",
    )?;
    let risk_qty = units((risk / loss_per_unit).min(part / q.ask)) / step * step;
    let qty = risk_qty.min(units(part) * S / (S + fr) * S / px / step * step);
    let sell = qty * (S - fr) / S / step * step;
    require(
        sell >= lo,
        "Komisyon sonrası satış miktarı borsa alt sınırının altında",
    )?;
    let target = if mode == SCALP {
        scalp_target(q.ask * real(qty), sell, fee, tick)
    } else {
        ((q.ask * (1. + TARGET) / (1. - fee).powi(2) / real(tick)).ceil() as i128) * tick
    };
    let stop = px * (if mode == SCALP { 9965 } else { 9955 }) / 10000 / tick * tick;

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
    if mode == SCALP {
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
                    done_h == 0. && done_l == 0.,
                    "Açık satışta beklenmeyen gerçekleşme",
                )?;
                if !p.protected {
                    if let Some(x) = s.journal.positions.iter_mut().find(|x| x.id == p.id) {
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
            } else if p.mode == Some(SCALP) {
                (closed / M + 1) * M
            } else {
                closed + M
            };
            s.journal.positions.retain(|x| x.id != p.id);
            s.journal.save(path)?;
            s.msg = format!("{} kapandı · yaklaşık {net:+.2} TL", COINS[p.k]);

            Ok(())
        })();
        if let Err(e) = result {
            s.journal = committed;
            failures.push(format!("{} · {e}", COINS[p.k]));
            let mut changed = false;
            for x in &mut s.journal.positions {
                if x.protected
                    && (x.id == p.id
                        || (e.contains("429") && pending[index..].iter().any(|y| y.id == x.id)))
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
            if e.contains("429") {
                break;
            }
        }
    }
    if failures.is_empty() {
        s.exits_checked = now();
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
    if check.as_ref().err().is_some_and(|e| e.contains("429")) {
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
    let coin = COINS[k];
    let symbol = format!("{coin}_TRY");
    let t = now();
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
    let entry_fee = s.fee;
    let loss = real(z.qty) * (cur.ask * (1. + s.fee) - real(z.floor) * (1. - s.fee));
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
        if e.contains("(429)") {
            return Err(format!("Alış doğrulanamadı · {e}"));
        }
    }
    let mut result = None;
    for _ in 0..4 {
        thread::sleep(Duration::from_millis(300));
        let detail = api.detail(&id, k, 0);
        if let Err(e) = &detail {
            if e.contains("(429)") {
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
            "Alım belirsiz · {}",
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
            if e.contains("(429)") {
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
    if plan.mode == SCALP {
        // Do not count unsold dust toward the cash profit objective.
        let paid = int(&b["executedQuoteQty"])
            .map(real)
            .unwrap_or(real(z.price) * real(z.qty));
        let adjusted = scalp_target(paid, sell, entry_fee, z.tick);
        z.target = adjusted.max(z.price + z.tick);
    }
    let oco=api.req(true,"orders/oco",&format!("symbol={symbol}&side=1&quantity={}&price={}&stopPrice={}&stopLimitPrice={}&listClientId={id}g&limitClientId={id}h&stopClientId={id}s",dec(sell),dec(z.target),dec(z.stop),dec(z.floor)));
    if let Err(e) = &oco {
        if e.contains("(429)") {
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
            let result = (|| -> Res<()> {
                if let Some(c) = cmd {
                    state.lock().unwrap().busy = true;
                    if matches!(&c, Cmd::Connect(..) | Cmd::Start(_) | Cmd::Refresh)
                        && now() < retry_at
                    {
                        return Err(format!(
                            "İstek sınırı · {} sn bekleyin",
                            retry_at.saturating_sub(now()).div_ceil(1000)
                        ));
                    }
                    match c {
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
                            s.connected = false;
                            s.tradable = false;
                            api = None;
                            require(
                                key.len() >= 12
                                    && secret.len() >= 12
                                    && key.bytes().all(|x| x.is_ascii_alphanumeric()),
                                "Geçersiz anahtar biçimi",
                            )?;
                            let a = Api {
                                a: agent(),
                                key,
                                secret,
                            };
                            a.clock()?;
                            a.account(&mut s)?;
                            s.journal.owner = owner;
                            api = Some(a);
                            s.msg = if s.tradable {
                                "Hesap bağlandı."
                            } else {
                                "Salt okuma veya komisyon doğrulanamadı."
                            }
                            .into();
                            last_check = 0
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
                        Cmd::Start(p) => {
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
                                        Some(
                                            ((p.entry * (1. + p.fee) - q.bid * (1. - p.fee))
                                                * p.qty)
                                                .max(0.),
                                        )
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
                                s.msg = format!("{} · {e}", COINS[k]);
                                if s.journal.positions.iter().any(|p| !p.protected)
                                    || e.contains("429")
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
                if e.contains("(429)") || e.contains("HTTP 429") {
                    retry_at = now() + 60000;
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
                    format!("Borsadaki emirleri kontrol edin! {e}")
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
        let needed = cost * (1. + fee) * 1.0015;
        assert!(real(sold) * real(z.target) * (1. - fee) >= needed);
        assert!(real(sold) * real(z.target - z.tick) * (1. - fee) < needed);
        assert!(scalp_target(cost, z.qty, fee, z.tick) < z.target);
        assert!(quote_mode(&rules(), q(), 100., fee, 2.5, 11).is_err());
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
        for mode in [3, 4, 5, 6, 7, 8, 9, 10, 11] {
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
