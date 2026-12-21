use super::*;
pub const M: u64 = 60000;
pub const TARGET: f64 = 0.0026;
pub const STOP: f64 = 0.0045;
pub const FLOOR: f64 = 0.009;
pub const MICRO: usize = 13;
pub const SCALP: usize = 12;
pub fn live_mode(m: usize) -> bool {
    m < 3 || matches!(m, SCALP | MICRO)
}
pub const REBOUND: usize = 14;
pub const SURGE: usize = 15;
pub const NAMES: [&str; 16] = [
    "Birleşik",
    "Mikro trend",
    "Momentum",
    "VWAP dönüşü",
    "VWAP geniş",
    "Trend ivmesi",
    "Panik dönüşü",
    "VWAP teyitli",
    "VWAP iz süren",
    "Çift zaman",
    "Şok dönüşü",
    "Teyitli tepki",
    "Scalping · Kâr al",
    "Mikro TL · Tepki",
    "Sert düşüş · 60 dk",
    "Ani ivme · 15 dk",
];
pub fn bands(mode: usize) -> (f64, f64, f64) {
    match mode {
        REBOUND => (0.05, 0.05, 0.05),
        SURGE => (0.03, 0.02, 0.02),
        MICRO => (0.004, 0.002, 0.0035),
        SCALP => (0.004, 0.0035, 0.0065),
        11 => (0.025, 0.02, 0.02),
        10 => (0.04, 0.04, 0.04),
        9 => (0.018, 0.014, 0.019),
        7 => (0.012, 0.011, 0.016),
        5 | 6 => (0.012, 0.0065, 0.011),
        3 => (0.024, 0.020, 0.025),
        4 | 8 => (0.040, 0.025, 0.030),
        _ => (TARGET, STOP, FLOOR),
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Bar {
    pub t: u64,
    pub o: f64,
    pub h: f64,
    pub l: f64,
    pub c: f64,
    pub v: f64,
}
impl Bar {
    pub fn parse(v: &V, ws: bool) -> Option<Self> {
        let (t, end, o, h, l, c, q) = if ws {
            if v["x"] != true || v["i"] != "1m" {
                return None;
            }
            (
                &v["t"], &v["T"], &v["o"], &v["h"], &v["l"], &v["c"], &v["v"],
            )
        } else {
            (&v[0], &v[6], &v[1], &v[2], &v[3], &v[4], &v[5])
        };
        let b = Self {
            t: t.as_u64()?,
            o: num(o)?,
            h: num(h)?,
            l: num(l)?,
            c: num(c)?,
            v: num(q)?,
        };
        (b.t % M == 0
            && b.t.checked_add(M - 1) == end.as_u64()
            && b.l > 0.
            && b.v >= 0.
            && b.h >= b.o.max(b.c)
            && b.l <= b.o.min(b.c))
        .then_some(b)
    }
}
pub fn parse_bars(v: &V, end: u64) -> Res<Vec<Bar>> {
    let mut out = Vec::new();
    for x in v.as_array().ok_or("Mum yanıtı bozuk")? {
        let b = Bar::parse(x, false).ok_or("Geçersiz mum")?;
        if b.t + M <= end {
            out.push(b)
        }
    }
    if out.is_empty() || out.windows(2).any(|p| p[1].t != p[0].t + M) {
        return Err("Mum serisinde boşluk".into());
    }
    Ok(out)
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Signal {
    pub events: [&'static str; 2],
    pub micro: &'static str,
    pub scalp: &'static str,
    pub bounce: &'static str,
    pub shock: &'static str,
    pub dual: &'static str,
    pub fast: [&'static str; 2],
    pub confirm: &'static str,
    pub recovery: bool,
    pub reason_vwap: &'static str,
    pub trend: bool,
    pub momentum: bool,
    pub why: &'static str,
    pub rsi: f64,
    pub volume: f64,
}
impl Signal {
    pub fn allow(self, m: usize) -> bool {
        match m {
            0 => self.trend || self.momentum,
            1 => self.trend,
            2 => self.momentum,
            3 | 4 | 8 => self.recovery,
            REBOUND | SURGE => self.events[m - REBOUND] == "İlk hareket",
            MICRO => self.micro == "Tepki onaylandı",
            SCALP => self.scalp == "Hacimli kırılım",
            11 => self.bounce == "Tepki teyit edildi",
            10 => self.shock == "Şok eşiği aşıldı",
            9 => self.dual == "Çift teyit",
            7 => self.confirm == "Teyitli dönüş",
            5 | 6 => self.fast[m - 5] == "Onaylandı",
            _ => false,
        }
    }
    pub fn label(self, m: usize) -> &'static str {
        if matches!(m, REBOUND | SURGE) {
            return self.events[m - REBOUND];
        }
        if m == MICRO {
            return self.micro;
        }
        if m == SCALP {
            return self.scalp;
        }
        if m == 11 {
            return self.bounce;
        }
        if m == 10 {
            return self.shock;
        }
        if m == 9 {
            return self.dual;
        }
        if m == 7 {
            return self.confirm;
        }
        if m == 5 || m == 6 {
            return self.fast[m - 5];
        }
        if m >= 3 {
            return self.reason_vwap;
        }
        if self.allow(m) {
            if self.trend && m != 2 {
                "Mikro trend"
            } else {
                "Momentum"
            }
        } else if self.why.is_empty() {
            "Seçilen sinyal yok"
        } else {
            self.why
        }
    }
}
pub fn shock(b: &[Bar]) -> &'static str {
    if b.len() < 120 {
        return "120 kapanış bekleniyor";
    }
    let i = b.len() - 1;
    let crossed = |j: usize| b[j].c <= b[j - 15].c * 0.96 || b[j].c <= b[j - 60].c * 0.94;
    if b[i].v <= 0. {
        "Hacim bekleniyor"
    } else if !crossed(i) {
        "Sert düşüş yok"
    } else if crossed(i - 1) {
        "İlk eşik geçildi"
    } else {
        "Şok eşiği aşıldı"
    }
}
pub fn bounce(b: &[Bar]) -> &'static str {
    if b.len() < 120 {
        return "120 kapanış bekleniyor";
    }
    let i = b.len() - 1;
    let drop = |j: usize| b[j].c <= b[j - 15].c * 0.96 || b[j].c <= b[j - 60].c * 0.94;
    let up = |j: usize| b[j].v > 0. && b[j].c > b[j - 1].h && b[j].c > b[j].o;
    if !drop(i - 1) && !(i - 5..i - 1).any(drop) {
        return "Son 5 dk içinde şok yok";
    }
    if !up(i) {
        return "Önceki tepenin aşılması bekleniyor";
    }
    let Some(j) = (i - 5..i)
        .rev()
        .find(|&j| drop(j) && !drop(j - 1) && b[j].v > 0.)
    else {
        return "İlk düşüşün üzerinden 5 dk geçti";
    };
    if (j + 1..i).any(up) {
        return "İlk tepki geçti";
    }
    "Tepki teyit edildi"
}
// Evaluate on closed candles only. Suppress repeated shocks in a cluster.
pub fn event(b: &[Bar], mode: usize) -> &'static str {
    if b.len() < 120 {
        return "120 kapanış bekleniyor";
    }
    let i = b.len() - 1;
    let qualifies = |j: usize| {
        b[j].v > 0.
            && (if mode == REBOUND {
                b[j].c <= 0.96 * b[j - 5].c
            } else {
                b[j].c >= 1.02 * b[j - 1].c
            })
            && b[j - 20..j].iter().filter(|x| x.v > 0.).count() >= 15
    };
    if !qualifies(i) {
        return if mode == REBOUND {
            "5 dk düşüş veya hacim yetersiz"
        } else {
            "1 dk ivme veya hacim yetersiz"
        };
    }
    if (i - 59..i).any(qualifies) {
        return "Son saatte tekrar";
    }
    "İlk hareket"
}
pub fn signal(b: &[Bar]) -> Signal {
    let mut s = Signal::default();
    s.events = [event(b, REBOUND), event(b, SURGE)];
    s.micro = "120 kapanış bekleniyor";
    s.scalp = "120 kapanış bekleniyor";
    s.shock = shock(b);
    s.bounce = bounce(b);
    if b.len() < 120 {
        s.why = "120 kapanış bekleniyor";
        return s;
    }
    let b = &b[b.len() - 120..];
    let mut f = b[0].c;
    let mut slow = f;
    let mut base = f;
    let mut prior = f;
    let mut prior_slow = f;
    for (j, r) in b.iter().enumerate().skip(1) {
        if j == 119 {
            prior = f
        }
        if j == 115 {
            prior_slow = slow
        }
        f += (r.c - f) * 0.2;
        slow += (r.c - slow) / 11.;
        base += (r.c - base) * 2. / 61.;
    }
    let p = b[118];
    let a = b[119];
    let prior20 = &b[99..119];
    let vol = prior20.iter().map(|v| v.v).sum::<f64>() / 20.;
    let high = prior20.iter().map(|v| v.h).fold(0., f64::max);
    let (mut pos, mut abs) = (0., 0.);
    for w in b[105..].windows(2) {
        let d = w[1].c - w[0].c;
        abs += d.abs();
        pos += d.max(0.);
    }
    s.rsi = if abs > 0. { 100. * pos / abs } else { 50. };
    s.volume = if vol > 0. { a.v / vol } else { 0. };
    let recent = &b[109..119];
    let peak3 = b[116..119].iter().map(|x| x.h).fold(0., f64::max);
    let top = recent.iter().map(|x| x.h).fold(0., f64::max);
    let bottom = recent.iter().map(|x| x.l).fold(f64::INFINITY, f64::min);
    s.scalp = if recent.iter().filter(|x| x.v > 0.).count() < 9 || s.volume < 1.3 {
        "Hacim düşük"
    } else if top / bottom < 1.006 {
        "10 dk aralık %0,60 altında"
    } else if f <= slow || slow <= prior_slow {
        "Kısa trend zayıf"
    } else if a.c <= peak3 || a.c <= a.o {
        "3 mum tepesi bekleniyor"
    } else if a.c > p.c * 1.004 || s.rsi > 78. {
        "Hareket aşırı hızlı"
    } else {
        "Hacimli kırılım"
    };
    // Five-bar stochastic reversal after a dip below the EMA of prior lows.
    let k = |i: usize| {
        let slice = &b[i - 4..=i];
        let hi = slice.iter().map(|x| x.h).fold(0., f64::max);
        let lo = slice.iter().map(|x| x.l).fold(f64::INFINITY, f64::min);
        if hi > lo {
            (b[i].c - lo) / (hi - lo)
        } else {
            0.5
        }
    };
    let ema = b[99..118]
        .iter()
        .fold(b[98].l, |avg, x| avg + (x.l - avg) / 3.);
    s.micro = if recent.iter().filter(|x| x.v > 0.).count() < 9 || s.volume < 1.2 {
        "Hacim düşük"
    } else if top / bottom < 1.007 {
        "10 dk aralık %0,70 altında"
    } else if p.l >= ema || k(118) > 0.25 {
        "Geri çekilme bekleniyor"
    } else if a.c <= a.o || a.c <= p.c || k(119) < 0.40 {
        "Tepki bekleniyor"
    } else if a.c > p.c * 1.004 || slow < base * 0.996 {
        "Hareket çok sert"
    } else {
        "Tepki onaylandı"
    };
    let swing = &b[59..119];
    // Use only the 60 preceding closes. Current candle is a confirmation, not part of the baseline.
    let mass = swing.iter().map(|x| x.v).sum::<f64>();
    s.reason_vwap = if a.v <= 0. || mass <= 0. {
        "Hacim bekleniyor"
    } else {
        let vw = swing.iter().map(|x| x.c * x.v).sum::<f64>() / mass;
        let sd = (swing.iter().map(|x| (x.c - vw).powi(2) * x.v).sum::<f64>() / mass).sqrt();
        if 1. - a.c / vw <= 0.008 {
            "VWAP farkı < %0,8"
        } else if a.c >= vw - 2. * sd {
            "Bant içinde"
        } else if !b[115..].iter().any(|x| x.v > mass / 20.) {
            "Hacim sıçraması yok"
        } else if a.c <= p.h {
            "Tepki bekleniyor"
        } else {
            s.recovery = true;
            "Dönüş sinyali"
        }
    };
    s.confirm = if !s.recovery {
        s.reason_vwap
    } else if prior20.iter().filter(|x| x.v > 0.).count() < 16 {
        "Seyrek işlem"
    } else if a.c <= a.o || a.c < a.l + 0.65 * (a.h - a.l) {
        "Zayıf kapanış"
    } else if a.c / p.c > 1.009 || a.c / b[89].c < 0.96 {
        "Aşırı hareket"
    } else {
        "Teyitli dönüş"
    };
    // Only the first two 1m closes after a completed 5m bar may confirm it.
    let offset = (a.t / M % 5) as usize;
    s.dual = if offset >= 2 {
        "5 dk kapanışı bekleniyor"
    } else {
        let end = 119 - offset;
        let last = &b[end - 5..end];
        let prev = &b[end - 65..end - 5];
        let low = last.iter().map(|x| x.l).fold(f64::INFINITY, f64::min);
        let peak = last.iter().map(|x| x.h).fold(0., f64::max);
        let vol = last.iter().map(|x| x.v).sum::<f64>();
        let avg = prev.iter().map(|x| x.v).sum::<f64>() / 12.;
        if low > last[0].o * 0.988 {
            "5 dk düşüş < %1,2"
        } else if avg <= 0. || vol < 2. * avg {
            "5 dk hacim düşük"
        } else if last[4].c < low + 0.45 * (peak - low) {
            "Fitil teyidi yok"
        } else if a.c <= p.h || a.c <= a.o || a.v <= 0. {
            "1 dk kırılım yok"
        } else if a.c > low * 1.016 {
            "Giriş gecikti"
        } else {
            "Çift teyit"
        }
    };
    let range = swing.iter().map(|x| x.h).fold(0., f64::max)
        / swing.iter().map(|x| x.l).fold(f64::INFINITY, f64::min)
        - 1.;
    s.fast[0] = if range < 0.018 {
        "1 sa aralık < %1,8"
    } else if !(f > slow && slow > base && slow > prior_slow && a.c > b[89].c * 1.004) {
        "30 dk trend zayıf"
    } else if s.volume < 2. {
        "Hacim < 2 kat"
    } else if a.c <= high || a.c <= a.o {
        "Kırılım bekleniyor"
    } else if !(53. ..=77.).contains(&s.rsi) || a.c > p.c * 1.008 {
        "İvme aralık dışında"
    } else {
        "Onaylandı"
    };
    let low = b[110..119]
        .iter()
        .map(|x| x.l)
        .fold(f64::INFINITY, f64::min);
    s.fast[1] = if low > b[99].c * 0.986 {
        "Sert düşüş yok"
    } else if mass <= 0. || !b[110..119].iter().any(|x| x.v > mass / 15.) {
        "Satış hacmi düşük"
    } else if a.c <= p.h || a.c < low * 1.004 || a.c <= a.o || a.v <= 0. {
        "Tepki bekleniyor"
    } else if a.c > low * 1.012 || s.rsi > 55. {
        "Tepki geç kaldı"
    } else {
        "Onaylandı"
    };
    s.why = if range < 0.014 {
        "1 sa aralık < %1,4"
    } else if slow / prior_slow < 1.0007 || slow / base < 1.001 {
        "Trend zayıf"
    } else if a.c <= a.o || a.c <= p.c {
        "Yukarı kapanış yok"
    } else if s.volume < 1.10 {
        "Hacim düşük"
    } else if a.c / p.c > 1.012 || s.rsi > 82. {
        "Aşırı yükseliş"
    } else {
        s.trend = f > slow
            && slow > base
            && slow > prior_slow
            && p.l <= prior
            && a.c > f
            && a.c > p.h
            && s.rsi >= 48.
            && s.rsi <= 72.;
        s.momentum =
            f > slow && a.c > high && s.volume >= 1.8 && a.c / b[116].c >= 1.0015 && s.rsi >= 53.;
        if s.trend || s.momentum {
            ""
        } else if f <= slow {
            "EMA 9 ≤ EMA 21"
        } else {
            "Dönüş veya kırılım yok"
        }
    };
    s
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    // Closed TL replay only. gross - commission - dust = settled cash change.
    pub gross: f64,
    pub commission: f64,
    pub dust: f64,
    pub blocked: bool,
    pub n: u32,
    pub wins: u32,
    pub net: f64,
    pub dd: f64,
    pub open: bool,
}
pub fn backtest(b: &[Bar], mode: usize, fee: f64, slip: f64) -> Stats {
    simulate(b, mode, fee, slip, false, 0)
}
impl Stats {
    pub fn acceptable(self) -> bool {
        !self.blocked && self.n >= 3 && self.net > 0. && self.dd <= 0.02 && !self.open
    }
}
pub fn simulate(b: &[Bar], mode: usize, fee: f64, slip: f64, rolling: bool, delay: usize) -> Stats {
    replay_signals(b, mode, fee, slip, rolling, delay, None)
}
pub fn replay_signals(
    b: &[Bar],
    mode: usize,
    fee: f64,
    slip: f64,
    rolling: bool,
    delay: usize,
    masks: Option<&[u16]>,
) -> Stats {
    let mut r = Stats::default();
    let mut started = 0;
    let mut eq = 1.;
    let mut peak: f64 = 1.;
    let mut entry = 0.;
    let mut trail = Trail::default();
    let mut triggered = false;
    let mut next = 0;
    for i in ((if rolling { KEEP } else { 120 }) + delay)..b.len() {
        let bar = b[i];
        if entry == 0.
            && bar.t >= next
            && masks.map_or_else(
                || signal(&b[..i - delay]).allow(mode),
                |m| m[i - delay - 1] & (1 << mode) != 0,
            )
            && bar.v > 0.
            && (!rolling || backtest(&b[i - delay - KEEP..i - delay], mode, fee, slip).acceptable())
        {
            trail = Trail::default();
            started = bar.t;
            entry = bar.o * (1. + slip);
            triggered = false;
        }
        if entry == 0. {
            continue;
        }
        let exit = trail.step(mode, entry, bar, fee, slip, bar.t - started, &mut triggered);
        let mark =
            eq * (if exit > 0. { exit } else { bar.c * (1. - slip) }) / entry * (1. - fee).powi(2);
        peak = peak.max(mark);
        r.dd = r.dd.max(1. - mark / peak);
        r.net = mark - 1.;
        if exit > 0. {
            r.n += 1;
            if mark > eq {
                r.wins += 1
            }
            eq = mark;
            entry = 0.;
            next = bar.t
                + if triggered {
                    16 * M
                } else if matches!(mode, SCALP | MICRO) {
                    M
                } else {
                    2 * M
                };
        }
    }
    r.open = entry > 0.;
    r
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incomplete() {
        let v = serde_json::json!({"t":0,"T":59999,"i":"1m","x":false,"o":"1","h":"2","l":"1","c":"2","v":"7"});
        assert!(Bar::parse(&v, true).is_none());
        assert!(parse_bars(
            &serde_json::json!([[0, 1, 2, 1, 1, 3, 59999], [120000, 1, 2, 1, 2, 3, 179999]]),
            180000
        )
        .is_err())
    }
    #[test]
    fn flat() {
        let b = vec![
            Bar {
                c: 1.,
                o: 1.,
                l: 1.,
                h: 1.,
                v: 2.,
                t: 0
            };
            180
        ];
        assert!(!signal(&b).allow(0));
        assert_eq!(backtest(&b, 0, 0.0015, 0.0005).n, 0)
    }
}
#[cfg(test)]
mod replay {
    use super::*;
    fn series() -> Vec<Bar> {
        (0..120)
            .map(|i| {
                let c = 100. + (i as f64) * 0.05 + if i % 2 == 0 { 0. } else { 0.12 };
                Bar {
                    o: c - 0.04,
                    h: c + 0.01,
                    l: c - 0.35,
                    c,
                    v: if i == 119 { 4. } else { 1. },
                    t: i * M,
                }
            })
            .collect()
    }
    #[test]
    fn entry_on_next_open_not_signal_bar() {
        let mut b = series();
        assert!(signal(&b).allow(0));
        assert_eq!(backtest(&b, 0, 0.0015, 0.0005).n, 0);
        b.push(Bar {
            t: 120 * M,
            c: 100.,
            o: 100.,
            h: 102.,
            l: 99.,
            v: 1.,
        });
        let s = backtest(&b, 0, 0.0015, 0.0005);
        assert!(s.net < 0. && s.n == 1 && s.wins == 0);
    }
    #[test]
    fn target_after_fees() {
        let mut b = series();
        b.push(Bar {
            t: 120 * M,
            c: 101.,
            o: 100.,
            h: 102.,
            l: 100.,
            v: 1.,
        });
        let s = backtest(&b, 0, 0.0015, 0.0005);
        assert_eq!(s.n, 1);
        assert!((s.net - TARGET).abs() < 1e-10)
    }
    #[test]
    fn gap_through_limit_stays_open() {
        let mut b = series();
        b.push(Bar {
            t: 120 * M,
            c: 100.,
            o: 100.,
            h: 100.,
            l: 100.,
            v: 1.,
        });
        b.push(Bar {
            t: 121 * M,
            c: 95.,
            o: 94.,
            h: 96.,
            l: 93.,
            v: 1.,
        });
        let s = backtest(&b, 0, 0.0015, 0.0005);
        assert!(s.open && s.n == 0 && s.net < -0.05);
    }
}

#[test]
fn volume_recovery_needs_confirmation() {
    let mut b = vec![
        Bar {
            t: 0,
            o: 100.,
            c: 100.,
            l: 99.9,
            h: 100.1,
            v: 1.
        };
        120
    ];
    b[118] = Bar {
        t: 118 * M,
        o: 98.,
        c: 98.,
        l: 97.9,
        h: 98.1,
        v: 4.,
    };
    b[119] = Bar {
        t: 119 * M,
        o: 98.,
        c: 98.4,
        l: 97.9,
        h: 98.6,
        v: 1.,
    };
    for mode in [3, 4] {
        assert!(signal(&b).allow(mode));
        let mut bars = b.clone();
        bars.push(Bar {
            t: 120 * M,
            o: 98.4,
            c: 104.,
            l: 98.,
            h: 105.,
            v: 2.,
        });
        assert_eq!(backtest(&bars, mode, 0.0015, 0.0005).wins, 1);
        assert_eq!(simulate(&bars, mode, 0.0015, 0.0005, false, 1).n, 0);
        bars[120].l = 94.;
        assert_eq!(backtest(&bars, mode, 0.0015, 0.0005).wins, 0);
    }
    b[118].v = 1.;
    assert!(!signal(&b).allow(3));
    b[118].v = 4.;
    b[119].c = 98.;
    assert!(!signal(&b).allow(4));
}

pub fn fill(
    mode: usize,
    entry: f64,
    bar: Bar,
    fee: f64,
    slip: f64,
    age: u64,
    triggered: &mut bool,
) -> f64 {
    let (gain, loss, limit) = bands(mode);
    let stop = entry * (1. - loss);
    let floor = entry * (1. - limit);
    let target = entry * (1. + gain) / (1. - fee).powi(2);
    // Research only. No stop-limit fill assumption in a crash. Model a
    // triggered stop at the next liquid open, with adverse slippage.
    if matches!(mode, 10 | 11 | REBOUND | SURGE) {
        if bar.v <= 0. {
            return 0.;
        }
        if *triggered || age >= timeout(mode) || bar.o <= stop {
            *triggered |= bar.o <= stop;
            return bar.o * (1. - slip);
        }
        if bar.l <= stop {
            *triggered = true;
            return 0.;
        }
        if bar.h > target {
            return target;
        }
        return 0.;
    }
    // If a gap skips the stop limit, wait until a subsequent bar trades above the floor.
    let mut exit = 0.;
    if *triggered {
        if bar.h > floor && bar.v > 0. {
            exit = floor
        }
    } else if age >= timeout(mode) && bar.v > 0. {
        exit = bar.o * (1. - slip)
    } else if bar.l <= stop {
        *triggered = true;
        if bar.o >= floor && bar.v > 0. {
            exit = (bar.o.min(stop) * (1. - slip)).max(floor)
        }
    } else if bar.h > target && bar.v > 0. {
        exit = target
    }
    exit
}

pub fn timeout(mode: usize) -> u64 {
    match mode {
        5 | 6 => 45 * M,
        11 | SURGE => 15 * M,
        10 | REBOUND => 60 * M,
        9 => 180 * M,
        7 => 120 * M,
        _ => u64::MAX,
    }
}
#[test]
fn confirmed_recovery() {
    let mut b = vec![
        Bar {
            t: 0,
            o: 100.,
            c: 100.,
            l: 99.9,
            h: 100.1,
            v: 1.
        };
        120
    ];
    b[118] = Bar {
        t: 118 * M,
        o: 98.,
        c: 98.,
        l: 97.9,
        h: 98.1,
        v: 5.,
    };
    b[119] = Bar {
        t: 119 * M,
        o: 98.,
        c: 98.4,
        l: 97.9,
        h: 98.5,
        v: 2.,
    };
    assert!(signal(&b).allow(7));
    b[119].h = 99.;
    assert!(!signal(&b).allow(7));
    b[119].h = 98.5;
    for x in &mut b[100..106] {
        x.v = 0.
    }
    assert!(!signal(&b).allow(7));
    let bar = Bar {
        t: 0,
        o: 100.,
        c: 100.,
        l: 99.9,
        h: 100.1,
        v: 1.,
    };
    assert_eq!(fill(7, 100., bar, 0., 0., 119 * M, &mut false), 0.);
    assert_eq!(fill(7, 100., bar, 0., 0., 120 * M, &mut false), 100.);
}

#[derive(Default, Clone, Copy)]
pub struct Trail {
    peak: f64,
    pending: bool,
}
impl Trail {
    pub fn step(
        &mut self,
        mode: usize,
        entry: f64,
        bar: Bar,
        fee: f64,
        slip: f64,
        age: u64,
        triggered: &mut bool,
    ) -> f64 {
        if mode == 8 && self.pending && !*triggered && bar.v > 0. {
            return bar.o * (1. - slip);
        }
        let exit = fill(mode, entry, bar, fee, slip, age, triggered);
        if mode == 8 && exit == 0. && !*triggered && bar.v > 0. {
            self.peak = self.peak.max(bar.c);
            if self.peak >= entry * 1.016 && bar.c <= self.peak * 0.9915 {
                self.pending = true;
            }
        }
        exit
    }
}
#[test]
fn trail_waits_for_next_liquid_open() {
    let mut t = Trail::default();
    let mut triggered = false;
    let mut step = |c: f64, v: f64| {
        t.step(
            8,
            100.,
            Bar {
                t: 0,
                o: c,
                c,
                h: c,
                l: c,
                v,
            },
            0.,
            0.,
            0,
            &mut triggered,
        )
    };
    assert_eq!(step(102., 1.), 0.);
    assert_eq!(step(101., 1.), 0.);
    assert_eq!(step(100., 0.), 0.);
    assert_eq!(step(99., 1.), 99.);
}

#[test]
fn shock_only_on_first_crossing() {
    let mut b = vec![
        Bar {
            o: 100.,
            c: 100.,
            l: 100.,
            h: 100.,
            v: 1.,
            t: 0
        };
        121
    ];
    b[119].c = 96.;
    b[120].c = 95.;
    assert!(signal(&b[..120]).allow(10));
    assert!(!signal(&b).allow(10));
    b[119].v = 0.;
    assert!(!signal(&b[..120]).allow(10));
    b[119].v = 1.;
    b[119].c = 94.;
    b[104].c = 95.;
    assert!(signal(&b[..120]).allow(10));
}
#[test]
fn shock_stop_beats_target_and_keeps_gap_loss() {
    let mut hit = false;
    let mut b = Bar {
        o: 100.,
        c: 100.,
        l: 95.,
        h: 110.,
        v: 1.,
        t: 0,
    };
    assert_eq!(fill(10, 100., b, 0., 0., 0, &mut hit), 0.);
    assert!(hit);
    b.o = 88.;
    b.l = 87.;
    b.v = 0.;
    assert_eq!(fill(10, 100., b, 0., 0., M, &mut hit), 0.);
    b.v = 1.;
    assert_eq!(fill(10, 100., b, 0., 0., 2 * M, &mut hit), 88.);
}

#[test]
fn bounce_needs_first_green_break() {
    let mut b = vec![
        Bar {
            o: 100.,
            c: 100.,
            l: 100.,
            h: 100.,
            v: 1.,
            t: 0
        };
        122
    ];
    b[119].l = 95.;
    b[119].c = 95.;
    b[120] = Bar {
        o: 95.,
        l: 94.,
        h: 97.,
        c: 96.,
        v: 1.,
        t: 0,
    };
    b[121] = Bar {
        o: 96.,
        l: 96.,
        h: 99.,
        c: 98.,
        v: 1.,
        t: 0,
    };
    assert!(!signal(&b[..121]).allow(11));
    assert!(signal(&b).allow(11));
    b.push(Bar {
        o: 98.,
        l: 98.,
        h: 100.,
        c: 100.,
        v: 1.,
        t: 0,
    });
    assert!(!signal(&b).allow(11));
}
#[test]
fn scalp_cycles_and_stops_have_priority() {
    let mut b = vec![
        Bar {
            o: 100.,
            h: 100.,
            l: 100.,
            c: 100.,
            v: 1.,
            t: 0
        };
        124
    ];
    for (i, x) in b.iter_mut().enumerate() {
        x.t = i as u64 * M;
    }
    let mut masks = vec![0u16; b.len()];
    masks[119] = 1 << SCALP;
    masks[120] = 1 << SCALP;
    b[120].h = 101.;
    b[121].h = 101.;
    let replay = |b: &[Bar]| replay_signals(b, SCALP, 0.0015, 0., false, 0, Some(&masks));
    let r = replay(&b);
    assert_eq!((r.n, r.wins), (2, 2));
    assert!((r.net - 1.004f64.powi(2) + 1.).abs() < 1e-9);
    b[120].l = 99.5;
    let loss = replay(&b);
    assert_eq!((loss.n, loss.wins), (1, 0));
    assert!(loss.net < 0.);
}

#[test]
fn events_are_confirmed_once_and_never_live() {
    for (mode, close) in [(REBOUND, 95.), (SURGE, 103.)] {
        let mut b: Vec<_> = (0..123)
            .map(|i| Bar {
                t: i * M,
                o: 100.,
                h: 100.,
                l: 100.,
                c: 100.,
                v: 1.,
            })
            .collect();
        b[119].c = close;
        b[120].c = close * 1.03;
        assert!(!signal(&b[..119]).allow(mode));
        assert!(signal(&b[..120]).allow(mode));
        assert!(!signal(&b[..121]).allow(mode));
        assert!(!live_mode(mode));
        b[100..119].iter_mut().for_each(|x| x.v = 0.);
        assert!(!signal(&b[..120]).allow(mode));
    }
}
#[test]
fn event_stop_waits_for_liquidity() {
    let mut hit = false;
    let mut x = Bar {
        o: 100.,
        l: 90.,
        h: 110.,
        c: 99.,
        v: 1.,
        t: 0,
    };
    assert_eq!(fill(REBOUND, 100., x, 0., 0., 0, &mut hit), 0.);
    assert!(hit);
    x.o = 89.;
    x.v = 0.;
    assert_eq!(fill(REBOUND, 100., x, 0., 0., M, &mut hit), 0.);
    x.v = 1.;
    assert_eq!(fill(REBOUND, 100., x, 0., 0., 2 * M, &mut hit), 89.);
    assert_eq!(timeout(SURGE), 15 * M);
    assert_eq!(timeout(REBOUND), 60 * M);
}
