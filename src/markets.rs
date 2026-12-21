use super::*;
use std::collections::BTreeMap;
use std::sync::{LazyLock, RwLock};
static ACTIVE: RwLock<[&'static str; 6]> = RwLock::new(COINS);
static NAMES_POOL: LazyLock<Mutex<BTreeMap<String, &'static str>>> =
    LazyLock::new(Default::default);
pub fn coins() -> [&'static str; 6] {
    *ACTIVE.read().unwrap()
}
fn asset(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 24
        && s.bytes()
            .all(|x| x.is_ascii_uppercase() || x.is_ascii_digit())
}
pub fn valid(m: &[String; 6]) -> bool {
    m.iter()
        .enumerate()
        .all(|(i, x)| asset(x) && !m[..i].contains(x))
}
pub fn apply(m: [String; 6]) {
    assert!(valid(&m));
    let mut pool = NAMES_POOL.lock().unwrap();
    *ACTIVE.write().unwrap() = m.map(|s| {
        *pool
            .entry(s.clone())
            .or_insert_with(|| Box::leak(s.into_boxed_str()))
    });
}
#[derive(Default)]
pub struct Catalog {
    pub data: BTreeMap<String, (V, Book)>,
    pub at: u64,
    pub error: String,
}
pub static LIST: LazyLock<Mutex<Catalog>> = LazyLock::new(Default::default);
pub fn parse(rules: &V, books: &V, t: u64) -> Res<Catalog> {
    let mut out = Catalog::default();
    let mut prices = BTreeMap::new();
    for row in books.as_array().ok_or("Fiyat listesi eksik")? {
        if let Some(sym) = row["symbol"].as_str() {
            prices.insert(
                sym,
                Book {
                    id: 1,
                    at: t,
                    bid: num(&row["bidPrice"]).unwrap_or_default(),
                    ask: num(&row["askPrice"]).unwrap_or_default(),
                    aq: num(&row["askQty"]).unwrap_or_default(),
                    bq: num(&row["bidQty"]).unwrap_or_default(),
                },
            );
        }
    }
    for r in rules["data"]["list"]
        .as_array()
        .ok_or("Parite listesi eksik")?
    {
        let Some(s) = r["baseAsset"].as_str() else {
            continue;
        };
        if !asset(s) || r["symbol"] != format!("{s}_TRY") || r["spotTradingEnable"] != 1 {
            continue;
        }
        let q = prices
            .get(format!("{s}TRY").as_str())
            .copied()
            .unwrap_or_default();
        out.data.insert(s.to_owned(), (r.clone(), q));
    }
    if out.data.is_empty() {
        return Err("TRY pariteleri alınamadı".into());
    }
    out.at = t;
    Ok(out)
}
pub fn fetch(a: &ureq::Agent) -> Res<Catalog> {
    let r = json(
        a.get("https://www.binance.tr/open/v1/common/symbols")
            .call(),
    )?;
    let q = json(
        a.get("https://api.binance.me/api/v3/ticker/bookTicker")
            .call(),
    )?;
    parse(&r, &q, now())
}
pub fn start() {
    thread::spawn(|| {
        let a = agent();
        loop {
            let secs = match fetch(&a) {
                Ok(c) => {
                    *LIST.lock().unwrap() = c;
                    45
                }
                Err(e) => {
                    LIST.lock().unwrap().error = e;
                    90
                }
            };
            thread::sleep(Duration::from_secs(secs));
        }
    });
}
pub fn rule(k: usize) -> Option<V> {
    let list = LIST.lock().unwrap();
    if now().abs_diff(list.at) > 180000 {
        return None;
    }
    list.data.get(coins()[k]).map(|v| v.0.clone())
}
#[test]
fn roster_validation() {
    let mut m = COINS.map(str::to_string);
    assert!(valid(&m));
    m[0] = "SOL".into();
    assert!(!valid(&m));
    m[0] = "X&Y".into();
    assert!(!valid(&m));
}
