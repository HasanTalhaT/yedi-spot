use super::*;
pub(crate) fn read(c: &str, year: u32, start: u32, end: u32) -> Vec<Bar> {
    let mut bars = Vec::new();
    for month in start..=end {
        let file = format!("archive31/{c}TRY-1m-{year}-{month:02}.zip");
        let out = std::process::Command::new("unzip")
            .args(["-p", &file])
            .output()
            .unwrap();
        assert!(out.status.success());
        for line in std::str::from_utf8(&out.stdout).unwrap().lines() {
            let mut f = line.split(',');
            let raw = f.next().unwrap().parse::<u64>().unwrap();
            let t = if year >= 2025 { raw / 1000 } else { raw };
            let mut n = || f.next().unwrap().parse::<f64>().unwrap();
            let b = Bar {
                t,
                o: n(),
                h: n(),
                l: n(),
                c: n(),
                v: n(),
            };
            assert!(
                b.v >= 0. && b.l > 0. && b.l <= b.c.min(b.o) && b.h >= b.c.max(b.o) && t % M == 0
            );
            bars.push(b);
        }
    }
    assert!(bars.windows(2).all(|w| w[1].t == w[0].t + M));
    bars
}
fn report(name: &str, data: &[Vec<Bar>; 6]) {
    let b = data.each_ref().map(|v| v.as_slice());
    for mode in [10, 11] {
        for (case, fee, slip, delay, lot) in [
            ("normal", 0.0015, 0.0005, 0, false),
            ("stress", 0.003, 0.0015, 0, false),
            ("delay", 0.0015, 0.0005, 1, false),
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
        ("independent", 2024, 1, 12),
        ("train", 2025, 1, 9),
        ("validation", 2025, 10, 12),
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
    report("legacy", &data);
}
