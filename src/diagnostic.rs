use super::*;
#[derive(Clone, Default)]
pub struct Counts {
    pub signals: usize,
    pub rejected: std::collections::BTreeMap<&'static str, usize>,
}
impl Counts {
    pub fn add(&mut self, s: Signal, m: usize) {
        if s.allow(m) {
            self.signals += 1
        } else {
            *self.rejected.entry(s.label(m)).or_default() += 1
        }
    }
    pub fn total(&self) -> usize {
        self.signals + self.rejected.values().sum::<usize>()
    }
}
pub fn mask(s: Signal) -> u16 {
    (0..NAMES.len()).fold(0, |v, m| v | ((s.allow(m) as u16) << m))
}
#[cfg(not(windows))]
pub fn study() {
    let end = fs::read_to_string("data/end")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let data = COINS.map(|c| {
        let mut all = Vec::new();
        for i in (0..315).rev() {
            let v =
                serde_json::from_slice(&fs::read(format!("data/{c}-{i}.json")).unwrap()).unwrap();
            all.extend(parse_bars(&v, end).unwrap());
        }
        assert_eq!(all.len(), 315000);
        assert!(all.windows(2).all(|w| w[1].t == w[0].t + M));
        assert_eq!(all.last().unwrap().t + M, end);
        all
    });
    println!("period,mode,scenario,net_tl,dd_pct,fees_tl,closed,wins,open");
    let mut report =
        String::from("period,coin,mode,minutes,signals,normal_ok,stress_ok,reason,rejected\n");
    for (name, a, z) in [("fresh", 0, 60000), ("old", 60000, 315000)] {
        let group = data.each_ref().map(|x| &x[a..z]);
        for (k, b) in group.iter().enumerate() {
            let mut counts: [Counts; NAMES.len()] = Default::default();
            let mut signals = Vec::new();
            let mut gates = [[0usize; 2]; 3];
            for i in 0..b.len() - 1 {
                let sig = signal(&b[..=i]);
                signals.push(mask(sig));
                if i < 119 {
                    continue;
                }
                for (m, c) in counts.iter_mut().enumerate() {
                    c.add(sig, m)
                }
                if i + 1 >= KEEP {
                    let range = i + 1 - KEEP..i + 1;
                    for m in 0..3 {
                        if !sig.allow(m) {
                            continue;
                        }
                        for (n, (fee, slip)) in
                            [(0.0015, 0.0005), (0.003, 0.0015)].into_iter().enumerate()
                        {
                            if !replay_signals(
                                &b[range.clone()],
                                m,
                                fee,
                                slip,
                                false,
                                0,
                                Some(&signals[range.clone()]),
                            )
                            .acceptable()
                            {
                                break;
                            }
                            gates[m][n] += 1;
                        }
                    }
                }
            }
            for (m, c) in counts.iter().enumerate() {
                let g = gates
                    .get(m)
                    .map(|v| format!("{},{}", v[0], v[1]))
                    .unwrap_or(",".to_owned());
                for (s, n) in &c.rejected {
                    report.push_str(&format!(
                        "{name},{},{m},{},{},{g},\"{s}\",{n}\n",
                        COINS[k],
                        c.total(),
                        c.signals
                    ));
                }
            }
        }
        for mode in [3, 4, 8, 9] {
            for (scenario, fee, slip, d) in [
                ("base", 0.0015, 0.0005, 0),
                ("stress", 0.003, 0.0015, 0),
                ("delay", 0.0015, 0.0005, 1),
            ] {
                let r = portfolio::replay(
                    group,
                    &Plan {
                        budget: 500.,
                        on: [true; 6],
                        mode,
                    },
                    fee,
                    slip,
                    d,
                )
                .unwrap();
                println!(
                    "{name},{mode},{scenario},{:.5},{:.5},{:.5},{},{},{}",
                    r.net,
                    100. * r.draw,
                    r.fees,
                    r.closed,
                    r.wins,
                    r.open
                );
            }
        }
    }
    fs::write("reasons27.csv", report).unwrap();
}
impl Stats {
    pub fn explanation(&self) -> &'static str {
        if self.blocked {
            return "Satış adımı karşılanamadı";
        }
        if self.open {
            "Açık test pozisyonu"
        } else if self.n < 3 {
            "3 kapanış gerekli"
        } else if self.net <= 0. {
            "Net kazanç yok"
        } else if self.dd > 0.02 {
            "Düşüş %2 üzerinde"
        } else {
            "Geçti"
        }
    }
}
pub fn explain(row: &Row, m: usize) -> String {
    if !live_mode(m) {
        return "Yalnız analiz".into();
    }
    if row.bars.len() < KEEP {
        return "Geçmiş eksik".into();
    }
    for (name, v) in [("Normal", row.test[m]), ("Stres", row.stress[m])] {
        if !v.acceptable() {
            return format!("{name} · {}", v.explanation());
        }
    }
    "İki test geçti".into()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decision_timing() {
        let mut b: Vec<_> = (0..121)
            .map(|t| Bar {
                t: t * M,
                o: 100.,
                c: 100.,
                h: 100.1,
                l: 99.9,
                v: 1.,
            })
            .collect();
        b[117].l = 98.;
        b[117].v = 12.;
        b[119].c = 99.2;
        b[119].h = 99.3;
        b[119].o = 99.;
        b[119].l = 98.9;
        b[120] = Bar {
            t: 120 * M,
            o: 99.2,
            h: 99.55,
            l: 99.2,
            c: 99.5,
            v: 2.,
        };
        assert!(!signal(&b[..120]).allow(9));
        assert!(signal(&b).allow(9));
        b[117].v = 1.;
        assert!(!signal(&b).allow(9));
        assert_eq!(timeout(9), 180 * M);
    }
    #[test]
    fn counts_and_results_match() {
        let b: Vec<_> = (0..KEEP)
            .map(|t| {
                let v = t % 160;
                let c = if v == 118 {
                    98.
                } else if v == 119 {
                    98.4
                } else {
                    100.
                };
                Bar {
                    t: t as u64 * M,
                    o: c - 0.1,
                    c,
                    h: if v == 121 { 106. } else { c + 0.1 },
                    l: c - 0.15,
                    v: if v == 118 { 5. } else { 1. },
                }
            })
            .collect();
        let masks: Vec<_> = (0..b.len()).map(|i| mask(signal(&b[..=i]))).collect();
        for m in 0..NAMES.len() {
            let mut counts = Counts::default();
            for i in 119..b.len() - 1 {
                counts.add(signal(&b[..=i]), m)
            }
            assert_eq!(counts.total(), 4320);
            assert_eq!(
                counts.signals,
                masks[119..KEEP - 1]
                    .iter()
                    .filter(|x| *x & (1 << m) != 0)
                    .count()
            );
            for (fee, slip) in [(0.0015, 0.0005), (0.003, 0.0015)] {
                let a = backtest(&b, m, fee, slip);
                let z = replay_signals(&b, m, fee, slip, false, 0, Some(&masks));
                assert_eq!(
                    (a.n, a.wins, a.net, a.dd, a.open),
                    (z.n, z.wins, z.net, z.dd, z.open)
                );
                if m == 3 {
                    assert!(a.n > 0)
                }
            }
        }
    }
}
#[test]
fn scalp_explains_both_checks() {
    let mut r = Row::default();
    r.bars = vec![Bar::default(); KEEP];
    assert_eq!(explain(&r, SCALP), "Normal · 3 kapanış gerekli");
    r.test[SCALP] = Stats {
        n: 4,
        net: 0.02,
        ..Default::default()
    };
    assert_eq!(explain(&r, SCALP), "Stres · 3 kapanış gerekli");
    r.stress[SCALP] = r.test[SCALP];
    assert_eq!(explain(&r, SCALP), "İki test geçti");
}
