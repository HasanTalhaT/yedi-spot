use super::*;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Event {
    pub ts: u64,
    pub kind: String,
    pub market: String,
    pub strategy: String,
    pub order: String,
    pub qty: Option<f64>,
    pub price: Option<f64>,
    pub net: Option<f64>,
    pub detail: String,
}
impl Event {
    pub fn new(kind: &str, mode: Option<usize>, k: Option<usize>, detail: &str) -> Self {
        Self {
            ts: now(),
            kind: kind.into(),
            market: k
                .and_then(|k| coins().get(k).copied())
                .unwrap_or("")
                .to_string(),
            strategy: mode.and_then(|m| NAMES.get(m)).unwrap_or(&"").to_string(),
            detail: detail.into(),
            ..Default::default()
        }
    }
    pub fn trade(kind: &str, p: &Position, detail: &str) -> Self {
        Self {
            order: p.id.clone(),
            qty: Some(p.qty),
            price: Some(p.entry),
            ..Self::new(kind, p.mode, Some(p.k), detail)
        }
    }
    pub fn time(&self) -> String {
        let seconds = self.ts / 1000 + 10800;
        let mut days = seconds / 86400;
        if days > 365000 {
            return "—".into();
        }
        let mut year = 1970;
        let leap = |y: u64| y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        loop {
            let n = if leap(year) { 366 } else { 365 };
            if days < n {
                break;
            }
            days -= n;
            year += 1
        }
        let mut month = 1;
        for len in [
            31,
            if leap(year) { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ] {
            if days < len {
                break;
            }
            days -= len;
            month += 1
        }
        format!(
            "{:02}.{:02}.{} {:02}:{:02}:{:02}",
            days + 1,
            month,
            year,
            seconds / 3600 % 24,
            seconds / 60 % 60,
            seconds % 60
        )
    }
}
type Records = std::collections::VecDeque<Event>;
#[derive(Default, Clone)]
pub struct History(Arc<Records>);
impl std::ops::Deref for History {
    type Target = Records;
    fn deref(&self) -> &Records {
        self.0.as_ref()
    }
}
impl Serialize for History {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.as_ref().serialize(s)
    }
}
impl<'de> Deserialize<'de> for History {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut entries = Records::deserialize(d)?;
        entries.truncate(2000);
        Ok(Self(Arc::new(entries)))
    }
}
impl Journal {
    pub fn record(&mut self, event: Event) {
        let records = Arc::make_mut(&mut self.events.0);
        records.push_front(event);
        records.truncate(2000);
    }
    pub fn export(&self, dir: &std::path::Path) -> std::io::Result<PathBuf> {
        use std::io::Write;
        let path = dir.join(format!("Yedi-islemler-{}.csv", now()));
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)?;
        let mut csv=String::from("\u{feff}Zaman TSİ;Olay;Piyasa;Strateji;Emir kimliği;Miktar;Fiyat TL;Tahmini net TL;Açıklama\r\n");
        let quote = |s: &str| {
            let guard = if s.trim_start().starts_with(['=', '+', '-', '@']) {
                "'"
            } else {
                ""
            };
            format!(
                "\"{guard}{}\"",
                s.replace(['\r', '\n'], " ").replace('"', "\"\"")
            )
        };
        let number = |v: Option<f64>| {
            v.map(|x| format!("{x:.8}").replace('.', ","))
                .unwrap_or_default()
        };
        for e in self.events.iter().rev() {
            csv.push_str(
                &[
                    quote(&e.time()),
                    quote(&e.kind),
                    quote(&e.market),
                    quote(&e.strategy),
                    quote(&e.order),
                    number(e.qty),
                    number(e.price),
                    number(e.net),
                    quote(&e.detail),
                ]
                .join(";"),
            );
            csv.push_str("\r\n");
        }
        f.write_all(csv.as_bytes())?;
        f.sync_all()?;
        Ok(path)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_and_csv() {
        let mut j: Journal = serde_json::from_str(r#"{"owner":"not-for-export"}"#).unwrap();
        assert!(j.events.is_empty());
        let e = Event {
            ts: 0,
            kind: "Stop".into(),
            detail: "=test;\"a\"".into(),
            net: Some(-1.25),
            ..Default::default()
        };
        assert_eq!(e.time(), "01.01.1970 03:00:00");
        j.record(e);
        let j: Journal = serde_json::from_slice(&serde_json::to_vec(&j).unwrap()).unwrap();
        let p = j.export(&std::env::temp_dir()).unwrap();
        let text = fs::read_to_string(&p).unwrap();
        assert!(
            text.contains("-1,25000000")
                && text.contains("'=test")
                && !text.contains("not-for-export")
        );
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn rotation() {
        let mut j = Journal::default();
        for t in 0..2001 {
            j.record(Event {
                ts: t,
                ..Default::default()
            })
        }
        assert_eq!(j.events.len(), 2000);
        assert_eq!(j.events.front().unwrap().ts, 2000);
        assert_eq!(j.events.back().unwrap().ts, 1);
    }
}

#[test]
fn snapshots_keep_previous_logs() {
    let mut j: Journal = serde_json::from_str(r#"{"events":[]}"#).unwrap();
    j.record(Event::new("Alış", Some(0), Some(1), ""));
    let prev = j.clone();
    assert!(Arc::ptr_eq(&prev.events.0, &j.events.0));
    j.record(Event::new("Hedef satışı", Some(0), Some(1), ""));
    assert_eq!(prev.events.len(), 1);
    assert_eq!(j.events.len(), 2);
    assert!(serde_json::to_value(&j).unwrap()["events"].is_array());
}
