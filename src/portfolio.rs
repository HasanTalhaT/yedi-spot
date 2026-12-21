use super::*;
#[derive(Default, Clone, Copy, Debug)]
pub struct Result24 {
    pub net: f64,
    pub draw: f64,
    pub fees: f64,
    pub wins: usize,
    pub closed: usize,
    pub open: usize,
    pub pauses: usize,
    pub locks: usize,
    pub timed: usize,
    pub skipped: usize,
    pub high: usize,
}
#[derive(Clone, Copy)]
struct Lot {
    entry: f64,
    spent: f64,
    units_net: f64,
    at: u64,
    hit: bool,
    trail: Trail,
}
pub fn replay(b: [&[Bar]; 6], p: &Plan, fee: f64, slip: f64, delay: usize) -> Option<Result24> {
    run(b, p, fee, slip, delay, 0)
}
pub fn with_steps(b: [&[Bar]; 6], p: &Plan, fee: f64, slip: f64) -> Option<Result24> {
    run(b, p, fee, slip, 0, 3)
}
fn run(
    b: [&[Bar]; 6],
    p: &Plan,
    fee: f64,
    slip: f64,
    delay: usize,
    filter: usize,
) -> Option<Result24> {
    if !p.valid() {
        return None;
    }
    let first = p.on.iter().position(|x| *x)?;
    let axis = b[first];
    if axis.len() <= 120 + delay || !axis.windows(2).all(|w| w[1].t == w[0].t + M) {
        return None;
    }
    for k in 0..6 {
        if p.on[k] && (b[k].len() != axis.len() || b[k].iter().zip(axis).any(|(x, y)| x.t != y.t)) {
            return None;
        }
    }
    let mut r = Result24::default();
    let mut lots: [Option<Lot>; 6] = [None; 6];
    let mut next = [0; 6];
    let mut cash = p.budget;
    let mut peak = cash;
    let mut j = Journal::default();
    let mut day = u64::MAX;
    let risk = 1. - (1. - bands(p.mode).2) * (1. - fee).powi(2);
    let size = p.part().min(p.budget * 0.005 / risk);
    for i in 120 + delay..axis.len() {
        let t = axis[i].t;
        let d = (t + 10800000) / 86400000;
        if d != day {
            day = d;
            j.pnl = 0.;
            j.lock = false;
            j.risk_base = p.budget;
            j.peak = 0.;
        }
        j.tries.retain(|&x| t - x < 60 * M);
        let locked = j.lock;
        let mut reserve = 0.;
        let mut marked = 0.;
        for (k, l) in lots.iter().enumerate() {
            if let Some(x) = l {
                let mtm = (x.spent - b[k][i - 1].c * x.units_net * (1. - fee)).max(0.);
                marked += mtm;
                reserve += mtm.max(x.spent * risk);
            }
        }
        j.check_limit(marked, p.budget);
        for k in 0..6 {
            if j.lock
                || t < j.pause_until
                || j.tries.len() >= 6
                || cash < size
                || size < 10.
                || reserve + size * risk > j.room(p.budget) + 1e-9
                || r.open >= 2
            {
                break;
            }
            if !p.on[k]
                || lots[k].is_some()
                || t < next[k]
                || !(if matches!(p.mode, REBOUND | SURGE) {
                    event(&b[k][..i - delay], p.mode) == "İlk hareket"
                } else if p.mode == 11 {
                    bounce(&b[k][..i - delay]) == "Tepki teyit edildi"
                } else if p.mode == 10 {
                    shock(&b[k][..i - delay]) == "Şok eşiği aşıldı"
                } else {
                    signal(&b[k][..i - delay]).allow(p.mode)
                })
                || b[k][i].v <= 0.
            {
                continue;
            }
            if matches!(filter, 1 | 2) {
                let end = i - delay;
                if end < KEEP {
                    continue;
                }
                let past = &b[k][end - KEEP..end];
                if !backtest(past, p.mode, 0.0015, 0.0005).acceptable()
                    || (filter == 2 && !backtest(past, p.mode, 0.003, 0.0015).acceptable())
                {
                    continue;
                }
            }
            let entry = b[k][i].o * (1. + slip);
            let (size, units_net) = if filter == 3 {
                // Eligibility sensitivity using a fixed exchange step snapshot.
                let step = if coins()[k] == COINS[k] {
                    [0.00001, 0.0001, 0.001, 0.1, 0.001, 1.][k]
                } else if let Some(step) = markets::rule(k)
                    .and_then(|v| {
                        v["filters"]
                            .as_array()?
                            .iter()
                            .find(|x| x["filterType"] == "LOT_SIZE")
                            .and_then(|x| num(&x["stepSize"]))
                    })
                    .filter(|n| *n > 0.)
                {
                    step
                } else {
                    r.skipped += 1;
                    continue;
                };
                let lots = (size / entry / step).floor();
                let sell = (lots * (1. - fee)).floor();
                if sell < lots * 0.98 || sell * step * entry * (1. - bands(p.mode).2) < 10. {
                    r.skipped += 1;
                    continue;
                }
                (lots * step * entry, sell * step)
            } else {
                (size, size / entry * (1. - fee))
            };
            lots[k] = Some(Lot {
                entry,
                spent: size,
                units_net,
                at: t,
                hit: false,
                trail: Trail::default(),
            });
            cash -= size;
            r.open += 1;
            r.high = r.high.max(r.open);
            reserve += size * risk;
            j.tries.push(t);
            r.fees += size * fee;
        }
        let mut value = 0.;
        for k in 0..6 {
            if let Some(x) = &mut lots[k] {
                let bar = b[k][i];
                let timed = !x.hit && t - x.at >= timeout(p.mode);
                let price = x
                    .trail
                    .step(p.mode, x.entry, bar, fee, slip, t - x.at, &mut x.hit);
                if price > 0. {
                    let gross = x.units_net * price;
                    let received = gross * (1. - fee);
                    let net = received - x.spent;
                    r.fees += gross * fee;
                    cash += received;
                    r.open -= 1;
                    r.closed += 1;
                    r.wins += usize::from(net > 0.);
                    r.timed += usize::from(timed);
                    let before = j.pause_until;
                    j.settle(net, t + M);
                    r.pauses += usize::from(j.pause_until > before);
                    next[k] = t + if x.hit {
                        16 * M
                    } else if matches!(p.mode, SCALP | MICRO) {
                        M
                    } else {
                        2 * M
                    };
                    lots[k] = None;
                } else {
                    value += x.units_net * bar.c * (1. - slip) * (1. - fee);
                }
            }
        }
        r.locks += usize::from(!locked && j.lock);
        let current = cash + value;
        peak = peak.max(current);
        r.draw = r.draw.max(1. - current / peak);
        r.net = current - p.budget;
    }
    Some(r)
}
#[cfg(not(windows))]
pub fn study() {
    let end: u64 = fs::read_to_string("data/end")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let verify = std::env::args().any(|x| x == "--v26");
    let data = COINS.map(|c| {
        let mut all = Vec::new();
        for i in (0..if verify { 255 } else { 165 }).rev() {
            let v =
                serde_json::from_slice(&fs::read(format!("data/{c}-{i}.json")).unwrap()).unwrap();
            all.extend(parse_bars(&v, end).unwrap());
        }
        assert_eq!(all.len(), if verify { 255000 } else { 165000 });
        assert_eq!(all.last().unwrap().t + M, end);
        all
    });
    if verify {
        println!("set,mode,fee,slip,delay,net_tl,draw_pct,fees_tl,closed,wins,open,pauses,locks,timed,max_positions");
        for (name, a, z) in [
            ("holdout", 0, 45000),
            ("unseen", 45000, 90000),
            ("known", 90000, 255000),
        ] {
            for mode in [3, 4, 7, 8] {
                for (fee, slip, delay) in
                    [(0.0015, 0.0005, 0), (0.003, 0.0015, 0), (0.0015, 0.0005, 1)]
                {
                    let r = replay(
                        data.each_ref().map(|x| &x[a..z]),
                        &Plan {
                            budget: 500.,
                            on: [true; 6],
                            mode,
                        },
                        fee,
                        slip,
                        delay,
                    )
                    .unwrap();
                    println!(
                        "{name},{mode},{fee},{slip},{delay},{:.5},{:.5},{:.5},{},{},{},{},{},{},{}",
                        r.net,
                        r.draw * 100.,
                        r.fees,
                        r.closed,
                        r.wins,
                        r.open,
                        r.pauses,
                        r.locks,
                        r.timed,
                        r.high
                    );
                }
            }
        }
        return;
    }
    if std::env::args().any(|x| x == "--gates") {
        println!("set,mode,filter,closed,wins,open,net_tl,draw_pct,fees_tl");
        for (name, a, z) in [("prior", 45000, 165000), ("separate", 0, 45000)] {
            for mode in 0..3 {
                for filter in 1..=2 {
                    let r = run(
                        data.each_ref().map(|x| &x[a..z]),
                        &Plan {
                            budget: 500.,
                            on: [true; 6],
                            mode,
                        },
                        0.0015,
                        0.0005,
                        0,
                        filter,
                    )
                    .unwrap();
                    println!(
                        "{name},{mode},{filter},{},{},{},{:.5},{:.5},{:.5}",
                        r.closed,
                        r.wins,
                        r.open,
                        r.net,
                        100. * r.draw,
                        r.fees
                    );
                }
            }
        }
        return;
    }
    println!("set,mode,fee,slip,delay,net_tl,draw_pct,fees_tl,closed,wins,open,pauses,locks,timed,max_positions");
    for (name, a, z) in [
        ("prior", 45000, 165000),
        ("separate", 0, 45000),
        ("first", 0, 15000),
        ("middle", 15000, 30000),
        ("last", 30000, 45000),
    ] {
        for mode in 0..NAMES.len() {
            for (fee, slip, delay) in [
                (0.0015, 0.0005, 0),
                (0.003, 0.0015, 0),
                (0.0015, 0.0005, 1),
                (0., 0., 0),
            ] {
                let r = replay(
                    data.each_ref().map(|x| &x[a..z]),
                    &Plan {
                        on: [true; 6],
                        budget: 500.,
                        mode,
                    },
                    fee,
                    slip,
                    delay,
                )
                .unwrap();
                println!(
                    "{name},{mode},{fee},{slip},{delay},{:.5},{:.5},{:.5},{},{},{},{},{},{},{}",
                    r.net,
                    r.draw * 100.,
                    r.fees,
                    r.closed,
                    r.wins,
                    r.open,
                    r.pauses,
                    r.locks,
                    r.timed,
                    r.high
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_exit_uses_open() {
        let bar = Bar {
            o: 100.,
            h: 110.,
            l: 98.,
            c: 105.,
            v: 1.,
            t: 45 * M,
        };
        assert_eq!(fill(5, 100., bar, 0., 0., 45 * M, &mut false), 100.);
        assert!((fill(6, 100., bar, 0., 0., 44 * M, &mut false) - 99.35).abs() < 1e-9);
        assert_eq!(
            fill(6, 100., Bar { v: 0., ..bar }, 0., 0., 45 * M, &mut false),
            0.
        );
    }
    #[test]
    fn simultaneous_and_gaps() {
        let mut b: Vec<_> = (0..126)
            .map(|i| Bar {
                t: i * M,
                o: 100.,
                c: 100.,
                l: 99.9,
                h: 100.1,
                v: 1.,
            })
            .collect();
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
            h: 98.6,
            v: 1.,
        };
        b[120].l = 96.;
        let p = Plan {
            budget: 500.,
            on: [true; 6],
            mode: 3,
        };
        let r = replay([&b; 6], &p, 0.0015, 0.0005, 0).unwrap();
        assert_eq!((r.high, r.closed, r.pauses), (2, 2, 1));
        assert!(r.net < 0. && r.net >= -5. && r.fees > 0.);
        let mut chunks = [&b[..]; 6];
        chunks[2] = &b[1..];
        assert!(replay(chunks, &p, 0., 0., 0).is_none());
    }
}

#[test]
fn steps_reject_tiny_exit_without_charging_fees() {
    let mut b: Vec<_> = (0..200)
        .map(|i| Bar {
            t: i * M,
            o: 2000000.,
            c: 2000000.,
            h: 2000000.,
            l: 2000000.,
            v: 1.,
        })
        .collect();
    for x in &mut b[119..] {
        x.o = 1900000.;
        x.c = x.o;
        x.l = x.o;
        x.h = x.o;
    }
    let p = Plan {
        budget: 500.,
        on: [true, false, false, false, false, false],
        mode: 10,
    };
    let s = with_steps([&b; 6], &p, 0.0015, 0.0005).unwrap();
    assert_eq!(s.skipped, 1);
    assert_eq!(s.fees, 0.);
    assert_eq!(s.closed, 0);
    let r = replay([&b; 6], &p, 0.0015, 0.0005, 0).unwrap();
    assert_eq!(r.closed, 1);
    assert_eq!(r.timed, 1);
    assert!(r.net < 0.);
}
