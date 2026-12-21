use super::*;
use crate::study31::read;
fn report(name: &str, data: &[Vec<Bar>; 6]) {
    let b = data.each_ref().map(|v| v.as_slice());
    for mode in [REBOUND, SURGE] {
        for (case, fee, slip, delay, lot) in [
            ("normal", 0.0015, 0.0005, 0, false),
            ("stress", 0.003, 0.0015, 0, false),
            ("delay", 0.0015, 0.0005, 1, false),
            ("free", 0., 0., 0, false),
            ("steps", 0.0015, 0.0005, 0, true),
        ] {
            let p = Plan {
                mode,
                on: [true; 6],
                budget: 500.,
            };
            let result = if lot {
                portfolio::with_steps(b, &p, fee, slip)
            } else {
                portfolio::replay(b, &p, fee, slip, delay)
            };
            let r = result.unwrap();
            println!(
                "{name},{mode},{},{case},{},{},{},{:.5},{:.5},{:.5},{}",
                b[0].len(),
                r.closed,
                r.wins,
                r.open,
                r.net,
                r.draw * 100.,
                r.fees,
                r.skipped
            );
        }
    }
}
pub fn run() {
    println!("period,mode,minutes_per_coin,case,closed,wins,open,net_tl,dd_pct,fees_tl,skipped");
    for (name, y, a, z) in [
        ("dev1", 2024, 1, 12),
        ("dev2", 2025, 1, 12),
        ("holdout", 2026, 1, 4),
    ] {
        report(name, &COINS.map(|c| read(c, y, a, z)));
    }
    let end = fs::read_to_string("data/end")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let data = COINS.map(|c| {
        let mut b = vec![];
        for i in (0..315).rev() {
            let v =
                serde_json::from_slice(&fs::read(format!("data/{c}-{i}.json")).unwrap()).unwrap();
            b.extend(parse_bars(&v, end).unwrap());
        }
        b
    });
    report("holdout2", &data);
}
