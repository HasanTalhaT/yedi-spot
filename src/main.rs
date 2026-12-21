#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
use serde::{Deserialize, Serialize};
use serde_json::Value as V;
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
mod diagnostic;
mod forward;
mod portfolio;
mod strategy;
#[cfg(not(windows))]
mod study31;
use strategy::*;
mod feed;
use feed::*;
mod broker;
mod logbook;
use broker::*;
use logbook::Event;
mod ui;
type Res<T> = Result<T, String>;
const COINS: [&str; 6] = ["BTC", "ETH", "SOL", "XRP", "BNB", "DOGE"];
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn num(v: &V) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|n| n.is_finite())
}
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(7))
        .build()
}
fn json(r: Result<ureq::Response, ureq::Error>) -> Res<V> {
    let resp = match r {
        Ok(r) => r,
        Err(ureq::Error::Status(429, _)) => {
            return Err("İstek sınırı (429). İşlemi durdurun.".into())
        }
        Err(ureq::Error::Status(_, r)) => r,
        Err(_) => return Err("Ağ veya TLS bağlantısı kurulamadı".into()),
    };
    let status = resp.status();
    let v: V = resp
        .into_json()
        .map_err(|_| format!("HTTP {status} · JSON okunamadı"))?;
    if v.get("code").is_some() && num(&v["code"]) != Some(0.) {
        let code = num(&v["code"]).unwrap_or(-1.) as i64;
        let msg = match code {
            -2015 => "IP, anahtar veya yetki",
            -1021 => "Windows saatini eşitleyin",
            -1022 => "İmza doğrulanamadı",
            -2010 => "Bakiye, fiyat veya emir koşulu",
            -1013 => "Emir alt sınırı veya fiyat adımı",
            _ => "Borsa yanıtı reddedildi",
        };
        return Err(format!("{msg} ({code})"));
    }
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }
    Ok(v)
}
#[cfg(windows)]
fn main() {
    ui::run()
}
#[cfg(not(windows))]
fn main() {
    if std::env::args().any(|x| x == "--study31") {
        return study31::run();
    }
    if std::env::args().any(|x| x == "--forward") {
        return forward::study();
    }
    if std::env::args().any(|x| x == "--audit") {
        return diagnostic::study();
    }
    if std::env::args().any(|x| x == "--ui") {
        ui::run();
        return;
    }
    if std::env::args().any(|x| x == "--feed") {
        let f = start_feed();
        for _ in 0..90 {
            thread::sleep(Duration::from_secs(1));
            let d = f.lock().unwrap();
            println!(
                "{} {} {} {} {:?}",
                d.status,
                d.frames,
                d.rows[1].bars.len(),
                d.rows[1].error,
                d.rows
                    .each_ref()
                    .map(|r| (r.ws_close, r.last_ws, r.book.id))
            )
        }
        return;
    }
    if std::env::args().any(|x| x == "--portfolio") {
        return portfolio::study();
    }
    println!("coin,phase,delay,mode,fee,slip,n,wins,net,dd,open");
    let end = fs::read_to_string("data/end")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    for c in COINS {
        let mut b = Vec::new();
        for i in (0..120).rev() {
            let v =
                serde_json::from_slice(&fs::read(format!("data/{c}-{i}.json")).unwrap()).unwrap();
            b.extend(parse_bars(&v, end).unwrap());
        }
        assert_eq!(b.len(), 120000);
        assert_eq!(b.last().unwrap().t + M, end);
        assert!(b.windows(2).all(|p| p[0].t + M == p[1].t));
        for (name, part) in [
            ("development", &b[87000..]),
            ("validation", &b[..87000]),
            ("v1", &b[..29000]),
            ("v2", &b[29000..58000]),
            ("v3", &b[58000..87000]),
        ] {
            for delay in [0, 1] {
                for m in 0..5 {
                    for (f, l) in [(0., 0.), (0.0015, 0.0005), (0.003, 0.0015)] {
                        if delay == 1 && f != 0.0015 {
                            continue;
                        }
                        let s = simulate(part, m, f, l, false, delay);
                        println!(
                            "{c},{name},{delay},{m},{f},{l},{},{},{:.6},{:.6},{}",
                            s.n, s.wins, s.net, s.dd, s.open
                        );
                    }
                }
            }
        }
    }
}
