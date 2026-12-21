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
mod markets;
use markets::coins;
mod diagnostic;
mod forward;
mod portfolio;
mod strategy;
#[cfg(not(windows))]
mod study31;
#[cfg(not(windows))]
mod study35;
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
// Each blocking HTTP worker tracks its own server-directed cooldown.
thread_local! {
    static HTTP_RETRY_AT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
fn http_retry_at() -> u64 {
    HTTP_RETRY_AT.with(|at| at.get())
}
fn retry_seconds(status: u16, header: Option<&str>) -> u64 {
    header
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(if status == 418 { 120 } else { 60 })
}
#[test]
fn rate_limit_headers() {
    assert_eq!(retry_seconds(418, Some(" 3600 ")), 3600);
    assert_eq!(retry_seconds(429, Some("15")), 15);
    assert_eq!(retry_seconds(429, Some("0")), 60);
    assert_eq!(retry_seconds(418, Some("invalid")), 120);
}
#[test]
fn http_limit_takes_priority_over_non_json_body() {
    let response: ureq::Response = "HTTP/1.1 418 Blocked\r\nRetry-After: 7200\r\n\r\nblocked"
        .parse()
        .unwrap();
    let before = now();
    let error = json(Err(ureq::Error::Status(418, response))).unwrap_err();
    assert!(error.contains("(418)") && error.contains("7200"));
    assert!(http_retry_at() >= before + 7_200_000);
    HTTP_RETRY_AT.with(|at| at.set(0));
}
fn json(r: Result<ureq::Response, ureq::Error>) -> Res<V> {
    let resp = match r {
        Ok(r) => r,
        Err(ureq::Error::Status(status @ (418 | 429), r)) => {
            let wait = retry_seconds(status, r.header("Retry-After"));
            let until = now().saturating_add(wait.saturating_mul(1000));
            HTTP_RETRY_AT.with(|at| at.set(at.get().max(until)));
            return Err(format!("İstek sınırı ({status}) · {wait} sn bekleyin"));
        }
        Err(ureq::Error::Status(_, r)) => r,
        Err(ureq::Error::Transport(e)) => {
            return Err(format!("Ağ/TLS bağlantısı kurulamadı ({:?})", e.kind()))
        }
    };
    let status = resp.status();
    let v: V = resp
        .into_json()
        .map_err(|_| format!("HTTP {status} · JSON okunamadı"))?;
    if v.get("code").is_some() && num(&v["code"]) != Some(0.) {
        let code = num(&v["code"]).unwrap_or(-1.) as i64;
        let msg = match code {
            -2015 => "Binance TR anahtarı, IP listesi ve API okuma iznini kontrol edin",
            -2014 => "API anahtarının biçimi hatalı",
            -1003 => "İstek sınırı (429)",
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
    if std::env::args().any(|x| x == "--connection33") {
        public_diagnostics().unwrap();
        return;
    }
    if std::env::args().any(|x| x == "--replay34") {
        return feed::compare_small(None);
    }
    if std::env::args().any(|x| x == "--micro33") {
        return feed::check_small();
    }
    if std::env::args().any(|x| x == "--study35") {
        return study35::run();
    }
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
