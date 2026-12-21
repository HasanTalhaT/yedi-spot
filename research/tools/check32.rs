use serde_json::Value as V;
type Res<T> = Result<T, String>;
const KEEP: usize = 4440;
fn num(x: &V) -> Option<f64> {
    x.as_f64().or_else(|| x.as_str()?.parse().ok())
}
#[path = "src/strategy.rs"]
mod strategy;
use strategy::*;
fn main() {
    let end = std::fs::read_to_string("data/end")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    println!("coin,case,closed,wins,net_pct,dd_pct,open,median_bars,within5");
    for c in ["BTC", "ETH", "SOL", "XRP", "BNB", "DOGE"] {
        let mut b = vec![];
        for i in (0..49).rev() {
            let v = serde_json::from_slice(&std::fs::read(format!("data/{c}-{i}.json")).unwrap())
                .unwrap();
            b.extend(parse_bars(&v, end).unwrap());
        }
        let all = &b[1360..];
        let b = &all[4320..];
        assert!(b.windows(2).all(|w| w[0].t + M == w[1].t));
        let masks: Vec<u16> = (0..b.len())
            .map(|i| {
                if signal(&b[..=i]).allow(SCALP) {
                    1 << SCALP
                } else {
                    0
                }
            })
            .collect();
        let mut passed = 0;
        for i in 120..b.len() {
            if masks[i - 1] == 0 {
                continue;
            }
            let history = &all[i - 120..4320 + i];
            if backtest(history, SCALP, 0.0015, 0.0005).acceptable()
                && backtest(history, SCALP, 0.003, 0.0015).acceptable()
            {
                passed += 1;
            }
        }
        eprintln!("{c},{}", passed);
        for (case, fee, slip) in [("normal", 0.0015, 0.0005), ("stress", 0.003, 0.0015)] {
            let stats = replay_signals(b, SCALP, fee, slip, false, 0, Some(&masks));
            let mut next = 0;
            let mut entry = 0.;
            let mut hit = false;
            let mut start = 0;
            let mut durations = vec![];
            for i in 120..b.len() {
                let x = b[i];
                if entry == 0. && i >= next && masks[i - 1] != 0 && x.v > 0. {
                    entry = x.o * (1. + slip);
                    start = i;
                    hit = false;
                }
                if entry != 0.
                    && fill(SCALP, entry, x, fee, slip, (i - start) as u64 * M, &mut hit) > 0.
                {
                    durations.push(i - start + 1);
                    entry = 0.;
                    next = i + if hit { 16 } else { 1 };
                }
            }
            assert_eq!(durations.len(), stats.n as usize);
            durations.sort();
            println!(
                "{c},{case},{},{},{:.4},{:.4},{},{},{}",
                stats.n,
                stats.wins,
                stats.net * 100.,
                stats.dd * 100.,
                stats.open,
                durations.get(durations.len() / 2).unwrap_or(&0),
                durations.iter().filter(|&&v| v <= 5).count()
            );
        }
    }
}
