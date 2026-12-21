mod aurora;
use super::*;
use aurora::*;
use eframe::egui::*;
use fs2::FileExt;
use zeroize::Zeroize;
const NAVY: Color32 = Color32::from_rgb(27, 33, 63);
const DIM: Color32 = Color32::from_rgb(91, 102, 134);
const BLUE: Color32 = Color32::from_rgb(77, 68, 216);
const GREEN: Color32 = Color32::from_rgb(0, 120, 100);
const RED: Color32 = Color32::from_rgb(172, 62, 52);
const PAPER: Color32 = Color32::from_rgb(242, 245, 251);
fn txt(s: impl Into<String>, sz: f32, c: Color32) -> RichText {
    RichText::new(s).size(sz).color(c)
}
fn card(c: Color32) -> Frame {
    Frame::new().inner_margin(18).fill(c).corner_radius(16)
}
fn action(ui: &mut Ui, t: &str, c: Color32) -> bool {
    ui.add(
        Button::new(txt(t, 15., Color32::WHITE).strong())
            .min_size(vec2(132., 37.))
            .corner_radius(10)
            .fill(c),
    )
    .clicked()
}
fn price(x: f64) -> String {
    if x < 0.01 {
        format!("{x:.8}")
    } else if x >= 100. {
        format!("{x:.2}")
    } else {
        format!("{x:.5}")
    }
}
fn chart(ui: &mut Ui, r: &Row, w: f32) {
    let (rc, _) = ui.allocate_exact_size(vec2(w, 30.), Sense::hover());
    let bars = &r.bars[r.bars.len().saturating_sub(45)..];
    if bars.len() < 2 {
        return;
    }
    let lo = bars.iter().map(|b| b.c).fold(f64::INFINITY, f64::min);
    let hi = bars.iter().map(|b| b.c).fold(0., f64::max);
    let pts = bars
        .iter()
        .enumerate()
        .map(|(i, b)| {
            pos2(
                rc.left() + w * i as f32 / (bars.len() - 1) as f32,
                rc.bottom() - 2. - 26. * ((b.c - lo) / (hi - lo).max(1e-9)) as f32,
            )
        })
        .collect();
    ui.painter().add(Shape::line(
        pts,
        Stroke::new(
            1.6,
            if bars.last().unwrap().c >= bars[0].c {
                GREEN
            } else {
                RED
            },
        ),
    ));
}
fn badge(u: &mut Ui, i: usize) {
    let (rect, _) = u.allocate_exact_size(vec2(92., 32.), Sense::hover());
    let pt = rect.left_center() + vec2(14., 0.);
    let c = [
        (222, 136, 22),
        (99, 105, 225),
        (125, 66, 215),
        (37, 57, 88),
        (199, 141, 5),
        (159, 107, 29),
    ][i];
    let p = u.painter();
    p.circle_filled(pt, 13., Color32::from_rgb(c.0, c.1, c.2));
    p.text(
        pt,
        Align2::CENTER_CENTER,
        &coins()[i][..1],
        FontId::proportional(14.),
        Color32::WHITE,
    );
    p.text(
        pt + vec2(22., 0.),
        Align2::LEFT_CENTER,
        coins()[i],
        FontId::proportional(15.),
        NAVY,
    );
}
fn guard_view(u: &mut Ui, p: &Plan, j: &Journal, rows: &[Row; 6]) {
    let base = j.base(if p.valid() { p.budget } else { 0. });
    let used = j
        .positions
        .iter()
        .map(|p| {
            let q = rows[p.k].book;
            let mark = if q.check(now()).is_ok() {
                q.bid.min(p.floor)
            } else {
                p.floor
            };
            (p.entry * (1. + p.fee) * p.qty - mark * (1. - p.fee) * p.sell_qty).max(0.)
        })
        .sum::<f64>();
    let verified = j.positions.iter().all(|pos| pos.protected);
    let left = (j.room(base) - used).max(0.);
    let pause = j.pause_until.saturating_sub(now());
    let state = if !verified {
        "Koruma belirsiz".into()
    } else if j.lock {
        "Günlük kilit".into()
    } else if pause > 0 {
        format!("{} dk mola", pause.div_ceil(M))
    } else if j.peak >= base * 0.01 && base > 0. {
        "Kâr koruması".into()
    } else {
        "Zarar kontrolü".into()
    };
    u.columns(3, |cols| {
        let muted = Color32::from_rgb(233, 238, 250);
        let values = [
            (
                state,
                if verified && base > 0. {
                    format!("{:.2} TL kalan", left)
                } else {
                    "—".into()
                },
                if !verified || j.lock || pause > 0 {
                    RED
                } else {
                    GREEN
                },
                Color32::from_rgb(222, 246, 240),
            ),
            (
                "Günlük kapanan K/Z".into(),
                format!("{:+.2} TL", j.pnl),
                if j.pnl < 0. { RED } else { NAVY },
                muted,
            ),
            (
                "Açık pozisyon".into(),
                format!("{} / 2", j.positions.len()),
                BLUE,
                Color32::from_rgb(236, 232, 255),
            ),
        ];
        for (c, (label, value, color, bg)) in cols.iter_mut().zip(values) {
            card(bg)
                .inner_margin(Margin::symmetric(14, 13))
                .corner_radius(13)
                .show(c, |u| {
                    u.set_width(u.available_width());
                    u.horizontal(|u| {
                        u.label(txt(label, 13., DIM));
                        u.with_layout(Layout::right_to_left(Align::Center), |u| {
                            u.label(txt(value, 16., color).strong());
                        });
                    });
                });
        }
    });
    if j.lock {
        u.label(txt(
            format!("{} · Yeni alımlar TSİ 00.00'a kadar kapalı.", j.reason),
            14.,
            RED,
        ));
    }
    if pause > 0 {
        u.label(txt(
            "Art arda iki kayıp. Yeni alımlar bir saat durur, mevcut satışlar takip edilir.",
            14.,
            RED,
        ));
    }
}

struct Desk {
    picker: bool,
    search: String,
    slot: usize,
    fit_only: bool,
    expected: Option<([String; 6], usize)>,
    sized: [Option<((u64, u64, u64, usize, u64, u64), Stats, Stats)>; 6],
    watch: forward::Tracker,
    slip_bp: u32,
    fee_bp: u32,
    account_rate: bool,
    forward_tab: bool,
    observed: bool,
    horizon: usize,
    note28: String,
    why: bool,
    scope_coin: Option<usize>,
    log_filter: usize,
    log_page: usize,
    query: String,
    export_msg: String,
    noted: [u64; 6],
    page: usize,
    focus_coin: usize,
    span: usize,
    tex: [TextureHandle; 3],
    phase: f32,
    motion: bool,
    feed: Shared,
    ctrl: Control,
    dir: PathBuf,
    _file: fs::File,
    plan: Plan,
    budget: String,
    account: bool,
    confirm: bool,
    analysis: bool,
    tests: bool,
    compare: Compare,
    portfolio: bool,
    key: String,
    secret: String,
    warning: String,
}
impl Desk {
    fn send(&mut self, c: Cmd) {
        if self.ctrl.tx.send(c).is_err() {
            self.ctrl.live.store(false, Ordering::SeqCst);
            self.warning = "Emir izleyicisi kapalı. Borsadaki emirleri kontrol edin.".into()
        }
    }
    fn stop(&mut self) {
        if self.analysis && !self.ctrl.live.load(Ordering::SeqCst) {
            self.analysis_note("Analiz durdu");
            self.watch.set(None);
            self.analysis = false;
            return;
        }
        self.watch.set(None);
        self.analysis = false;
        self.ctrl.live.store(false, Ordering::SeqCst);
        self.send(Cmd::Stop)
    }
    fn save(&mut self) -> bool {
        if !self.plan.valid() {
            return false;
        }
        if let Err(err) = atomic_save(&self.dir.join("plan.json"), &self.plan) {
            self.warning = format!("Plan kaydedilemedi · {err}");
            return false;
        }
        true
    }
    fn dialogs(&mut self, ctx: &Context, s: &State) {
        if self.picker {
            self.market_dialog(ctx, s);
        }
        if self.account {
            Window::new("Hesap bağlantısı").anchor(Align2::CENTER_CENTER,Vec2::ZERO).resizable(false).collapsible(false).show(ctx,|u|{
 u.set_width(424.);
 u.label("Binance TR • HMAC • Anahtar ve gizli anahtar ayrı alanlara girilir.");
 let wait=s.retry_at.saturating_sub(now()).div_ceil(1000);
 let ready=s.journal_ready && !s.busy && wait==0;
 if !s.journal_ready {
     u.label(txt("İşlem günlüğü kullanılamıyor. Bağlantı devre dışı.",14.,RED));
     u.label(txt(&s.msg,14.,RED));
 } else if s.busy {
     u.label("Hesap sorgulanıyor…");
 } else if wait>0 {
     u.label(txt(format!("İstek sınırı · {wait} sn bekleyin"),14.,RED));
 } else if !s.account_error.is_empty() {
     u.label(txt(&s.account_error,14.,RED));
 } else if !s.msg.is_empty() {
     u.label(txt(&s.msg,14.,DIM));
 }
 {let list=markets::LIST.lock().unwrap();if !list.error.is_empty(){u.label(txt(format!("Piyasa API · {}",list.error),13.,RED));}else if list.at>0{u.label(txt("Herkese açık piyasa API’sine erişildi.",13.,GREEN));}}u.label("Para çekme ve transfer yetkisi vermeyin. İlk kontrolde salt okuma kullanın. Anahtarlar yalnız oturum belleğinde tutulur.");
 if s.journal_ready && (!s.connected || !s.account_error.is_empty()) {
     if !s.journal.positions.is_empty() {
         u.label("Açık emirleri izlemek için önceki API anahtarıyla bağlanın.");
     }
     u.label("API Key");
     u.add_enabled(!s.busy,TextEdit::singleline(&mut self.key).password(true).desired_width(413.));
     u.label("API Secret");
     u.add_enabled(!s.busy,TextEdit::singleline(&mut self.secret).password(true).desired_width(413.));
     if u.add_enabled(ready && !self.key.trim().is_empty() && !self.secret.trim().is_empty(),Button::new("Bağlan ve bakiyeyi oku")).clicked(){
         let key=Secret::new(self.key.trim().into());
         let secret=Secret::new(self.secret.trim().into());
         self.key.zeroize();
         self.secret.zeroize();
         self.send(Cmd::Connect(key,secret));
     }
 } else if !self.key.is_empty() || !self.secret.is_empty() {
     self.key.zeroize();
     self.secret.zeroize();
 }
 if s.connected {
     if s.fresh(now()) {
         u.label(txt(format!("Kullanılabilir {:.2} TL",s.cash),14.,GREEN));
         if s.tradable {
             u.label(format!("Tek yön komisyon üst oranı %{:.3}",s.fee*100.));
         } else if s.verified_fee(now()).is_none() {
             u.label(txt("TRY komisyonu doğrulanamadı veya %0,30 üzerinde.",14.,RED));
         } else {
             u.label(txt("Yeni alımlar kapalı. Hesap yetkisini kontrol edin.",14.,RED));
         }
     } else {
         u.label(txt("Bakiye güncel değil. Yenileyin.",14.,RED));
     }
     if u.add_enabled(ready,Button::new("Bakiyeyi yenile")).clicked(){self.send(Cmd::Refresh)}
     if u.add_enabled(!s.busy && s.journal.positions.is_empty(),Button::new("Bağlantıyı kes")).clicked(){
         self.key.zeroize();
         self.secret.zeroize();
         self.send(Cmd::Disconnect);
         self.account=false;
     }
 }
 if u.button("Kapat").clicked(){self.key.zeroize();self.secret.zeroize();self.account=false}
 });
        }
        if self.confirm && live_mode(self.plan.mode) {
            Window::new("Gerçek emir onayı").anchor(Align2::CENTER_CENTER,Vec2::ZERO).resizable(false).collapsible(false).show(ctx,|u|{
 u.set_width(450.);
 u.label(txt(format!("{}  ·  {:.2} TL",NAMES[self.plan.mode],self.plan.budget),21.,NAVY).strong());
 u.label(coins().iter().enumerate().filter(|(i,_)|self.plan.on[*i]).map(|(_,c)|*c).collect::<Vec<_>>().join("  /  "));
 u.label(txt("Altı piyasadaki birleşik geçmiş test zararla sonuçlandı. Sermayenizi kaybedebilirsiniz.",15.,RED));
 if self.plan.mode==MICRO{u.label(txt("Mikro TL • Net hedef %0,40 • Stop %0,20 • Stop limiti %0,35. Süre sınırı yok.",14.,BLUE));}else if self.plan.mode==SCALP{u.label(txt("Scalping • Net hedef %0,40 • Stop %0,35 • Stop limiti %0,65. Hedef satışı sonrası yeni sinyal aranır. Süre sınırı yok.",14.,BLUE));}else{u.label("Hedef yaklaşık %0,26, stop %0,45.");}
 u.label("Koşullar sağlanınca otomatik limit alım ve bağlı satış gönderilir. En fazla iki pozisyon ve saatte altı alım denemesi. Satış gerçekleşmeyebilir. İşlem başına tahmini risk %0,5. İki kayıp 60 dakika mola başlatır. Günlük %2 sınırı yeni alımları keser. Durdur, açık emirleri iptal etmez. Önceki sürümde açık emir bırakmayın.");
 u.horizontal(|u|{if action(u,"Vazgeç",DIM){self.confirm=false}
 if action(u,"Gerçek parayla başlat",RED) && self.save(){self.confirm=false;self.ctrl.live.store(true,Ordering::SeqCst);self.send(Cmd::Start(self.plan.clone(),coins().map(str::to_string)));}
 });
 });
        }
    }
}
impl Drop for Desk {
    fn drop(&mut self) {
        self.ctrl.live.store(false, Ordering::SeqCst);
        self.key.zeroize();
        self.secret.zeroize()
    }
}
impl eframe::App for Desk {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(if self.motion && self.page == 0 {
            32
        } else {
            250
        }));
        let mut s = self.ctrl.state.lock().unwrap().clone();
        if s.exits_checked == 0
            || s.exits_checked > now()
            || now().saturating_sub(s.exits_checked) > 30000
        {
            for pos in &mut s.journal.positions {
                pos.protected = false;
            }
        }
        let live = self.ctrl.live.load(Ordering::SeqCst);
        if ctx.input(|i| i.viewport().close_requested()) && (s.busy || live) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.stop();
            self.warning =
                "Yeni alımlar kapatıldı. Emir kontrolü tamamlanınca tekrar kapatın.".into()
        }
        let (connected, status, rows) = {
            let f = self.feed.lock().unwrap();
            (f.connected, f.status.clone(), f.rows.clone())
        };
        if let Some((names, k)) = &self.expected {
            if s.journal.markets.as_ref() == Some(names) {
                self.plan.on = std::array::from_fn(|i| i == *k);
                self.focus_coin = *k;
                self.plan.mode = MICRO;
                self.expected = None;
                self.compare = Compare::default();
                self.sized = [None; 6];
                self.noted = [0; 6];
                self.save();
            } else if !s.busy && s.msg.contains("süresi dolunca") {
                self.expected = None;
            }
        }
        let watch_error = self.watch.view.lock().unwrap().error.clone();
        if self.analysis && !live {
            for (k, row) in rows.iter().enumerate() {
                if self.plan.on[k] && row.sig.allow(self.plan.mode) && row.error.is_empty() {
                    if let Some(b) = row
                        .bars
                        .last()
                        .filter(|b| b.t + M == now() / M * M && b.t > self.noted[k])
                    {
                        self.noted[k] = b.t;
                        let mut event = crate::logbook::Event::new(
                            "Analiz sinyali",
                            Some(self.plan.mode),
                            Some(k),
                            &format!(
                                "{} · Emir gönderilmedi",
                                diagnostic::explain(row, self.plan.mode)
                            ),
                        );
                        event.price = Some(b.c);
                        self.send(Cmd::Note(event));
                    }
                }
            }
        }
        let latest = rows
            .iter()
            .flat_map(|r| r.bars.last())
            .map(|b| b.t + M)
            .max()
            .unwrap_or(0);
        let clock = if latest > 0 {
            format!(
                "Son kapanış   {:02}:{:02} TSİ",
                (latest / 3600000 + 3) % 24,
                (latest / M) % 60
            )
        } else {
            "Geçmiş alınıyor".into()
        };
        let modal = self.account || self.confirm || self.picker;
        if self.motion {
            self.phase += ctx.input(|i| i.stable_dt.min(0.08))
                * if live || self.analysis { 1.5 } else { 0.77 };
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx,|u|{
if modal{u.disable()}
let full=u.max_rect();
paint_tex(u,&self.tex[1],full,0);
let width=(full.width()-60.).min(1056.);
let x=(full.width()-width)/2.;
u.painter().rect_filled(r(full.min,0.,0.,full.width(),60.),0,WHITE);
let o=full.min+vec2(x,0.);
let p=u.painter().clone();
line(&p,o+vec2(0.,21.),o+vec2(23.,21.),6.,rgb(0x32baff));
line(&p,o+vec2(22.,19.),o+vec2(11.,43.),7.,BLUE);
text(&p,o+vec2(32.,30.),"Yedi",23.,NAVY,true);
let start=width-414.;
p.rect_filled(r(o,start,6.,414.,48.),15,rgb(0xeff0f8));
let mut offset=start+4.;
for (i,(label,w))in [("Planım",86.),("Piyasalar",98.),("İşlemler",92.),("Test geçmişi",130.)].iter().enumerate(){
let on=self.page==i;
if button(u,("nav",i),r(o,offset,10.,*w,40.),label,if on{WHITE}else{rgb(0xeff0f8)},if on{BLUE}else{DIM},11){self.page=i}
offset+=w;
}
if self.page!=0&&(live||self.analysis){if button(u,"globalstop",r(o,131.,11.,108.,38.),"Durdur",rgb(0xffefeb),RED,15){self.stop()}}
let motion=r(o,start-49.,12.,36.,36.);
if button(u,"fx",motion,if self.motion{"Ⅱ"}else{"▷"},rgb(0xf4f2ff),BLUE,18){self.motion=!self.motion}
u.interact(motion,u.id().with("tip"),Sense::hover()).on_hover_text("Animasyonu duraklat / sürdür");
u.add_space(61.);
ScrollArea::vertical().id_salt(self.page).auto_shrink([false,false]).show(u,|u|{
u.spacing_mut().item_spacing=vec2(10.,12.);
u.add_space(21.);let origin=u.cursor().min+vec2(x,0.);u.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(origin,vec2(width,0.))),|u|{
u.set_width(width);
if s.journal.positions.iter().any(|p|!p.protected){
let names=s.journal.positions.iter().filter(|p|!p.protected).map(|p|coins()[p.k]).collect::<Vec<_>>().join(", ");
u.label(txt(format!("{names} · Koruma doğrulanamadı. Borsada alış ve stop emirlerini hemen kontrol edin."),15.,RED).strong());
}
if !watch_error.is_empty(){u.label(txt(&watch_error,14.,RED));}
if !self.warning.is_empty()||!s.msg.is_empty()||s.busy||s.journal.lock||s.journal.pause_until>now(){
u.horizontal_wrapped(|u|{
if !self.warning.is_empty(){u.label(txt(&self.warning,14.,RED));if u.small_button("Kapat").clicked(){self.warning.clear()}}
if s.busy{u.label("Hesap kontrol ediliyor…");}else if !s.msg.is_empty(){u.label(txt(&s.msg,14.,NAVY));}
if s.journal.lock{u.label(txt(&s.journal.reason,14.,RED));}else if s.journal.pause_until>now(){u.label(txt("İki kayıp nedeniyle mola",14.,RED));}
});
}
if self.page==0{
let (area,_)=u.allocate_exact_size(vec2(width,705.),Sense::hover());self.home(u,&s,&rows,connected,live,r(area.min,0.,0.,width,188.),&clock);
}else{
self.tests=self.page==3;
if self.page==1{self.forward_tab=false;self.portfolio=false;self.why=false;}
if self.page==2{
u.label(txt("İşlemler",26.,NAVY).strong());
 guard_view(u,&self.plan,&s.journal,&rows);
 if matches!(self.plan.mode,SCALP|MICRO){
 card(WHITE).show(u,|u|{
 u.set_width(u.available_width());
 u.label(txt("Scalping döngüsü",18.,NAVY).strong());
 u.label(txt(if !s.journal.positions.is_empty(){"Satış izleniyor • Hedef veya stop gerçekleşmeden aynı piyasaya tekrar girilmez."}else if live{"Yeni sinyal bekleniyor • Koşullar uygunsa limit alış ve bağlı satış gönderilir."}else if self.analysis{"Sinyaller izleniyor • Analiz açık, emir gönderilmez."}else{"Döngü durdu • Başlat yalnızca analizi açar."},14.,BLUE));
 u.label(if self.plan.mode==MICRO{"Net hedef %0,40   ·   Stop %0,20   ·   Stop limiti %0,35   ·   En fazla 6 deneme/saat"}else{"Net hedef %0,40   ·   Stop %0,35   ·   Stop limiti %0,65   ·   En fazla 6 deneme/saat"});
 });
 }
 if !s.journal.positions.is_empty(){
 u.label(txt(format!("Bugünkü tahmini kapanış {:+.2} TL • {} açık / bekleyen emir grubu",s.journal.pnl,s.journal.positions.len()),14.,NAVY));
 for p in &s.journal.positions{let q=rows[p.k].book;u.label(txt(format!("{}   {}",coins()[p.k],if !p.protected{"Borsadaki korumayı hemen kontrol edin!".into()}else if q.check(now()).is_ok(){format!("Bağlı satış • Tahmini açık {:+.2} TL",p.sell_qty*q.bid*(1.-p.fee)-p.qty*p.entry*(1.+p.fee))}else{"Anlık fiyat bekleniyor".into()}),14.,RED));}
 }

card(WHITE).show(u,|u|{u.set_width(u.available_width());u.label(txt(if s.journal.positions.is_empty(){"İzlenen açık pozisyon yok"}else{"Emir takibi etkin"},18.,NAVY).strong());
u.label("Durdur, yeni alımları keser. Borsadaki açık emirleri iptal etmez.");
for (i,why) in s.block.iter().enumerate(){if self.plan.on[i]&&!why.is_empty(){u.label(format!("{}    {why}",coins()[i]));}}
});
market_health(u,&self.plan,&rows,connected);self.money_test(u,&s,&rows);
self.history(u,&s.journal);
}else{
u.label(txt(if self.tests{"Test geçmişi"}else{"Piyasalar"},26.,NAVY).strong());
u.label(txt(format!("{}    ·    {}    ·    {}",NAMES[self.plan.mode],if connected{"WebSocket bağlı"}else{&status},if self.tests{"Son üç günün hareketli testi"}else{"1 dakika"}),14.,DIM));
 for(k,row) in rows.iter().enumerate(){if self.plan.on[k]&&row.bars.len()<KEEP&&!row.history_error.is_empty(){u.label(txt(format!("{}  ·  {}",coins()[k],row.history_error),13.,RED));}}
 if self.tests && !self.portfolio && !self.why && !self.forward_tab {self.money_test(u,&s,&rows);}
 if !self.tests{candles(u,&rows,&self.plan,&mut self.focus_coin,&mut self.span);}
 card(Color32::WHITE).show(u,|u|{
 u.set_width(u.available_width());
 u.horizontal(|u|{
 u.label(txt(if self.forward_tab{"Sinyal sonrası"}else if self.why{"Sinyal analizi"}else if self.portfolio{"Portföy testi"}else if self.tests{"Geçmiş test"}else{"Piyasa takibi"},19.,NAVY).strong());
 u.label(txt(clock,13.,DIM));
 if self.tests{u.with_layout(Layout::right_to_left(Align::Center),|u|{
if u.selectable_label(self.forward_tab,"Sinyal sonrası").clicked(){self.forward_tab=true;self.why=false;self.portfolio=false}
if u.selectable_label(self.why,"Neden bekliyor?").clicked(){self.forward_tab=false;self.why=true;self.portfolio=false}
if u.selectable_label(self.portfolio,"Portföy").clicked(){self.forward_tab=false;self.portfolio=true;self.why=false}
if u.selectable_label(!self.portfolio&&!self.why&&!self.forward_tab,"Parite testi").clicked(){self.forward_tab=false;self.portfolio=false;self.why=false}
});}
 });
 if self.forward_tab{self.forward_panel(u,&rows,s.verified_fee(now()));return}
 if self.why{why_panel(u,&self.plan,&rows,&mut self.scope_coin);return}
 if self.portfolio{self.compare.show(u,&rows,&self.plan);return}
 let w=u.available_width();
 if self.plan.mode==REBOUND{u.label(txt("5 dk düşüş ≥ %4  •  Hedef %5  •  Stop %5  •  60 dk çıkış  •  Yalnız analiz",13.,BLUE));}else if self.plan.mode==SURGE{u.label(txt("1 dk yükseliş ≥ %2  •  Hedef %3  •  Stop %2  •  15 dk çıkış  •  Yalnız analiz",13.,BLUE));}else if self.plan.mode==MICRO{u.label(txt("Mikro TL  •  Geri çekilme sonrası tepki  •  Net hedef %0,40  •  Stop %0,20",13.,BLUE));}else if self.plan.mode==SCALP{u.label(txt("Scalping  •  Net hedef %0,40  •  Stop %0,35  •  Satıştan sonra yeni sinyal beklenir",13.,BLUE));}else if self.plan.mode==11{u.label(txt("Şok sonrası ilk teyit  •  Hedef %2,5  •  Stop %2  •  15 dk çıkış  •  Yalnız analiz",13.,BLUE));}else if self.plan.mode==10{u.label(txt("15 dk −%4 veya 60 dk −%6  •  Hedef %4  •  Stop %4  •  60 dk çıkış  •  Yalnız analiz",13.,BLUE));}else if self.plan.mode==9{u.label(txt("5 dk hacimli dönüş  •  1 dk kırılım  •  Hedef %1,8  •  Stop %1,4  •  180 dk çıkış  •  Yalnız analiz",13.,BLUE));}else if self.plan.mode==8{u.label(txt("Tepe takibi  •  %1,6 yükselişten sonra %0,85 geri çekilme  •  Yalnız analiz",13.,BLUE));}else if self.plan.mode==7{u.label(txt("VWAP teyitli  •  Hedef %1,2  •  Stop %1,1  •  120 dk çıkış  •  Yalnız analiz",13.,BLUE));}else if self.plan.mode>=5{u.label(txt("1 dk kapanış   •   Hedef %1,2   •   Stop %0,65   •   45 dk sonra çıkış denemesi   •   Sadece analiz",13.,BLUE));}else if !live_mode(self.plan.mode){let (goal,stop,_)=bands(self.plan.mode);u.label(txt(format!("60 dk hacim ağırlıklı ortalamaya dönüş  ·  Test hedefi %{:.1}  ·  Stop %{:.1}  ·  Canlı emir göndermez",goal*100.,stop*100.),13.,BLUE));}
 Grid::new("market").num_columns(6).min_col_width(54.).spacing(vec2(15.,12.)).show(u,|u|{
 for label in if self.tests{["Piyasa","Mum","Kârlı / toplam","Net getiri","Düşüş","Test durumu"]}else{["Piyasa","Fiyat · TL","Son 45 dk","RSI 14","Hacim","Durum"]}{u.label(txt(label,13.,DIM).strong());}u.end_row();
 for(i,r)in rows.iter().enumerate(){if !self.plan.on[i]{continue}
 badge(u,i);
 let st=r.test[self.plan.mode];let b=r.bars.last();let q=r.book;let t=now();
 if self.tests{
 u.add_sized([92.,28.],Label::new(format!("{}",r.bars.len())).halign(Align::Min));
 u.add_sized([106.,28.],Label::new(format!("{} / {}",st.wins,st.n)).halign(Align::Min));u.label(txt(format!("{:+.2}%",100.*st.net),15.,if st.net.abs()<0.00005{DIM}else if st.net>0.{GREEN}else{RED}));u.label(format!("{:.2}%",100.*st.dd));
 u.label(if b.is_none(){"Veri yok"}else if r.bars.len()<KEEP{"Geçmiş eksik"}else if st.open{"Açık test pozisyonu"}else if st.n==0&&r.reasons[self.plan.mode].signals>0{"Kapanan işlem yok"}else if st.n==0{"Sinyal yok"}else if st.n<3{"3 kapanış gerekli"}else if st.net<=0.{"Net kazanç yok"}else if st.dd>0.02{"Düşüş %2 üzerinde"}else if !live_mode(self.plan.mode){"Yalnız analiz"}else if !r.stress[self.plan.mode].acceptable(){"Stres testi geçilmedi"}else{"İki test geçti"});
 }else{
 let recent=q.at>0&&t.saturating_sub(q.at)<2500;
 u.add_sized([107.,28.],Label::new(txt(if recent{price(q.bid)}else{b.map(|b|price(b.c)).unwrap_or("—".into())},15.,NAVY)).halign(Align::Min));
 chart(u,r,(w*0.19).min(210.));
 u.label(if b.is_some(){format!("{:.0}",r.sig.rsi)}else{"—".into()});
 u.label(format!("{:.2}×",r.sig.volume));
 let why=if !r.error.is_empty(){&r.error[..]}else if b.is_none(){"Mumlar yükleniyor"}else if b.unwrap().t+M!=t/M*M{"Yeni kapanış bekleniyor"}else if live&&!s.block[i].is_empty(){&s.block[i]}else if !self.analysis&&!live{"Hazır"}else{r.sig.label(self.plan.mode)};
 u.label(txt(why,14.,if r.error.is_empty()&&b.is_some_and(|x|x.t+M==t/M*M)&&r.sig.allow(self.plan.mode)&&self.analysis{GREEN}else{DIM}));
 }
 u.end_row();
 }
 });
 u.separator();
 u.label(txt(if self.tests{"3 gün + 120 mum ısınma • Yön başına %0,15 komisyon ve %0,05 kayma varsayımı. Gerçek işlemde hesap ücreti ayrıca sınanır."}else{"Fiyat, güncel alış veya son kapanış. Hacim, önceki 20 dakikanın ortalamasına göre gösterilir."},13.,DIM));
 });
 u.label(txt("Tahmini risk  •  İşlem başına %0,5   /   Günlük %2   /   İki kayıpta 60 dk mola. Durdur, açık emirleri iptal etmez.",13.,DIM));
 }
 }
 });});});
        if modal {
            ctx.layer_painter(LayerId::background()).rect_filled(
                ctx.screen_rect(),
                0,
                Color32::from_black_alpha(65),
            );
        }
        self.dialogs(ctx, &s);
    }
}
pub fn run() {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Yedi22");
    let _ = fs::create_dir_all(&dir);
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("app.lock"))
        .ok();
    let lock = file.filter(|f| f.try_lock_exclusive().is_ok());
    let saved = fs::read(dir.join("plan.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Plan>(&b).ok())
        .filter(Plan::valid);
    let warning =
        if saved.is_none() && (dir.join("plan.json").exists() || dir.join("plan.next").exists()) {
            "Plan okunamadı. Varsayılan bütçe ve piyasaları kontrol edin.".into()
        } else {
            String::new()
        };
    let plan = saved.unwrap_or(Plan {
        budget: 500.,
        on: [false, true, true, true, true, true],
        mode: SCALP,
    });
    let opt = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1140., 820.])
            .with_min_inner_size([980., 690.]),
        ..Default::default()
    };
    let run = eframe::run_native(
        "Yedi 35",
        opt,
        Box::new(move |cc| {
            install(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(Visuals::light());
            cc.egui_ctx.style_mut(|s| {
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(15.));
                s.text_styles
                    .insert(TextStyle::Button, FontId::proportional(15.));
                s.spacing.interact_size.y = 29.;
                s.visuals.selection.bg_fill = Color32::from_rgb(221, 222, 255);
            });
            let Some(file) = lock else {
                return Ok(Box::new(Locked) as Box<dyn eframe::App>);
            };
            if let Ok(j) = Journal::load(&dir.join("islemler.json")) {
                if let Some(names) = j.markets {
                    markets::apply(names);
                }
            }
            markets::start();
            let feed = start_feed();
            let ctrl = worker(feed.clone(), dir.clone());
            Ok(Box::new(Desk {
                picker: false,
                search: String::new(),
                slot: 0,
                fit_only: false,
                expected: None,
                sized: [None; 6],
                watch: forward::Tracker::start(feed.clone(), dir.clone()),
                slip_bp: 5,
                fee_bp: 15,
                account_rate: true,
                forward_tab: false,
                observed: false,
                horizon: 2,
                note28: String::new(),
                log_filter: 0,
                log_page: 0,
                query: String::new(),
                export_msg: String::new(),
                noted: [0; 6],
                why: false,
                scope_coin: None,
                page: 0,
                focus_coin: 1,
                span: 60,
                tex: std::array::from_fn(|i| texture(&cc.egui_ctx, i)),
                phase: 0.,
                motion: true,
                feed,
                ctrl,
                dir,
                _file: file,
                budget: plan.budget.to_string(),
                plan,
                account: false,
                analysis: false,
                confirm: false,
                tests: false,
                compare: Compare::default(),
                portfolio: false,
                key: String::new(),
                secret: String::new(),
                warning,
            }))
        }),
    );
    if run.is_err() {
        startup_failure()
    }
}
fn startup_failure() {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn MessageBoxW(h: isize, msg: *const u16, title: *const u16, kind: u32) -> i32;
        }
        let msg: Vec<u16> =
            "Pencere açılamadı. Ekran sürücünüzü ve OpenGL desteğini kontrol edin.\0"
                .encode_utf16()
                .collect();
        let title: Vec<u16> = "Yedi 35\0".encode_utf16().collect();
        // The UTF-16 buffers include their terminators and outlive this synchronous call.
        unsafe {
            MessageBoxW(0, msg.as_ptr(), title.as_ptr(), 16);
        }
    }
}
struct Locked;
impl eframe::App for Locked {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |u| {
            u.heading("Yedi zaten açık veya kayıt klasörü kilitli.");
        });
    }
}
struct Compare {
    steps: bool,
    key: Option<(u64, u64, [bool; 6], u64)>,
    scores: Vec<(usize, portfolio::Result24, portfolio::Result24)>,
}
impl Default for Compare {
    fn default() -> Self {
        Self {
            steps: true,
            key: None,
            scores: vec![],
        }
    }
}
impl Compare {
    fn show(&mut self, u: &mut Ui, rows: &[Row; 6], p: &Plan) {
        let Some(first) = p.on.iter().position(|x| *x) else {
            u.label("Önce piyasa seçin.");
            return;
        };
        if !p.valid() {
            u.label("Bütçeyi kontrol edin.");
            return;
        }
        let t = rows[first].bars.last().map_or(0, |b| b.t);
        if rows.iter().enumerate().any(|(k, r)| {
            p.on[k] && (r.bars.len() != KEEP || r.bars.last().map_or(0, |b| b.t) != t)
        }) {
            let mut ready = 0;
            let mut total = 0;
            for (k, r) in rows.iter().enumerate() {
                if p.on[k] {
                    total += 1;
                    if r.bars.len() == KEEP {
                        ready += 1
                    }
                    if !r.error.is_empty() {
                        u.label(txt(format!("{}   {}", coins()[k], r.error), 14., RED));
                    }
                }
            }
            u.add(
                ProgressBar::new(ready as f32 / total as f32)
                    .text(format!("Geçmiş yükleniyor   {ready} / {total} piyasa")),
            );
            u.label("Her piyasa için aynı dakikada biten 4.440 mum bekleniyor.");
            return;
        }
        if u.checkbox(
            &mut self.steps,
            "Miktar adımını ve %98 satış koşulunu uygula",
        )
        .changed()
        {
            self.key = None;
        }
        if self.steps {
            u.label(txt(
                "Sabit adımlarla yaklaşık uygunluk testi. Satılamayan kalıntılar nakit sayılmaz.",
                13.,
                DIM,
            ));
        }
        let key = (
            t,
            p.budget.to_bits(),
            p.on,
            if self.steps {
                markets::LIST.lock().unwrap().at
            } else {
                0
            },
        );
        if self.key != Some(key) {
            self.scores.clear();
            let bars = rows.each_ref().map(|r| r.bars.as_slice());
            let replay = |q: &Plan, fee, slip| {
                if self.steps {
                    portfolio::with_steps(bars, q, fee, slip)
                } else {
                    portfolio::replay(bars, q, fee, slip, 0)
                }
            };
            for mode in 0..NAMES.len() {
                let q = Plan { mode, ..p.clone() };
                if let (Some(a), Some(b)) = (replay(&q, 0.0015, 0.0005), replay(&q, 0.003, 0.0015))
                {
                    self.scores.push((mode, a, b))
                }
            }
            self.key = Some(key);
        }
        if self.scores.is_empty() {
            u.label("Eksik dakika var. Test bekliyor.");
            return;
        }
        u.label(txt(format!("3 gün   /   {:.2} TL   /   En çok 2 pozisyon   /   Nakit getirisi 0,00 TL   /   Gerçek emir gönderilmez",p.budget),14.,DIM));
        if self.steps {
            if let Some((_, a, _)) = self.scores.iter().find(|v| v.0 == p.mode) {
                u.label(txt(
                    format!(
                        "{}  ·  Miktar nedeniyle atlanan giriş sayısı  {}",
                        NAMES[p.mode], a.skipped
                    ),
                    14.,
                    BLUE,
                ));
            }
        }
        Grid::new("compare")
            .num_columns(9)
            .spacing(vec2(19., 6.))
            .min_row_height(26.)
            .show(u, |u| {
                for s in [
                    "Strateji",
                    "Net TL",
                    "Stres TL",
                    "Ücret TL",
                    "Düşüş",
                    "Kâr / kapanış",
                    "Açık",
                    "Mola",
                    "Net sonuç",
                ] {
                    u.label(txt(s, 14., DIM).strong());
                }
                u.end_row();
                for &(m, a, b) in &self.scores {
                    let active = m == p.mode;
                    u.label(txt(NAMES[m], 15., if active { BLUE } else { NAVY }).strong());
                    for result in [a, b] {
                        if result.closed == 0 && result.open == 0 {
                            u.label(txt("—", 15., DIM));
                            continue;
                        }
                        let v = result.net;
                        u.label(
                            txt(
                                format!("{:+.2}", v),
                                15.,
                                if v.abs() < 0.005 {
                                    DIM
                                } else if v > 0. {
                                    GREEN
                                } else {
                                    RED
                                },
                            )
                            .strong(),
                        );
                    }
                    u.label(format!("{:.2}", a.fees));
                    u.label(format!("%{:.2}", a.draw * 100.));
                    u.label(format!("{} / {}", a.wins, a.closed));
                    u.label(a.open.to_string());
                    u.label(a.pauses.to_string());
                    if a.closed == 0 && a.open == 0 {
                        u.label(txt(
                            if a.skipped > 0 {
                                format!("{} giriş elendi", a.skipped)
                            } else {
                                "İşlem yok".to_owned()
                            },
                            13.,
                            DIM,
                        ));
                        u.end_row();
                        continue;
                    }
                    let scale = self
                        .scores
                        .iter()
                        .map(|v| v.1.net.abs())
                        .fold(0.01, f64::max);
                    let (rc, _) = u.allocate_exact_size(vec2(142., 22.), Sense::hover());
                    let mid = rc.center();
                    let end = mid + vec2((70. * a.net / scale) as f32, 0.);
                    let draw = u.painter();
                    draw.rect_filled(Rect::from_center_size(mid, vec2(142., 10.)), 5., PAPER);
                    draw.rect_filled(
                        Rect::from_two_pos(mid - vec2(0., 5.), end + vec2(0., 5.)),
                        3.,
                        if a.net > 0. { GREEN } else { RED },
                    );
                    draw.line_segment(
                        [mid - vec2(0., 8.), mid + vec2(0., 8.)],
                        Stroke::new(1., DIM),
                    );
                    u.end_row();
                }
            });
        u.separator();
        u.label(txt("Yön başına komisyon / kayma   •   Normal %0,15 / %0,05   •   Stres %0,30 / %0,15   •   Canlı giriş filtresi hariç",13.,DIM));
    }
}
impl Desk {
    fn home(
        &mut self,
        u: &mut Ui,
        s: &State,
        rows: &[Row; 6],
        connected: bool,
        live: bool,
        hero: Rect,
        clock: &str,
    ) {
        let p = u.painter().clone();
        let o = hero.min;
        let w = hero.width();
        let t = self.phase;
        let count = self.plan.on.iter().filter(|x| **x).count();
        let active = live || self.analysis;
        let valid = self.plan.valid();
        let n = rows
            .iter()
            .enumerate()
            .filter(|(i, row)| {
                self.plan.on[*i] && row.bars.last().is_some_and(|x| x.t + M == now() / M * M)
            })
            .count();
        paint_tex(u, &self.tex[0], hero, 26);
        orb(&p, hero, t, active);
        let blue = rgb(0x6745f6);
        let dot = o + vec2(36., 26.);
        p.circle_filled(
            dot,
            8. + 2. * (2. * t).sin(),
            rgb(0x71dfff).gamma_multiply(0.16),
        );
        p.circle_filled(dot, 4., if live { rgb(0xff9e79) } else { rgb(0x72e3ff) });
        text(
            &p,
            o + vec2(49., 26.),
            format!(
                "{:.2} TL   ·   {count} piyasa   ·   {}",
                self.plan.budget,
                if live {
                    "Gerçek işlem"
                } else {
                    "Yalnız analiz"
                }
            ),
            13.,
            rgb(0xd4d7ff),
            true,
        );
        text(
            &p,
            o + vec2(30., 62.),
            if !s.journal_ready {
                if s.msg.is_empty() {
                    "Günlük okunuyor"
                } else {
                    "İşlemler kilitli"
                }
            } else if live {
                "Gerçek işlem açık"
            } else if active {
                "Piyasalar izleniyor"
            } else if !valid {
                "Planı tamamla"
            } else {
                "Başlamaya hazır"
            },
            35.,
            WHITE,
            true,
        );
        text(
            &p,
            o + vec2(32., 98.),
            if !s.journal_ready {
                "Günlük doğrulanmadan analiz ve emirler başlatılamaz."
            } else if live {
                "Durdurmak açık emirleri iptal etmez."
            } else if active {
                if connected {
                    "Dakikalık kapanışlar izleniyor. Emir gönderilmez."
                } else {
                    "Canlı bağlantı bekleniyor. Emir gönderilmez."
                }
            } else {
                "Planını seç ve Başlat’a bas."
            },
            14.,
            rgb(0xd6d7f8),
            false,
        );
        if !s.journal_ready && !s.msg.is_empty() {
            text(
                &p,
                o + vec2(32., 144.),
                "Dosyaları silmeden yedekleyin ve borsadaki emirleri kontrol edin.",
                14.,
                WHITE,
                true,
            );
        }
        if s.journal_ready
            && button(
                u,
                "run",
                r(o, 32., 121., 146., 48.),
                if active { "Durdur" } else { "Başlat" },
                WHITE,
                if active { RED } else { rgb(0x301b66) },
                24,
            )
        {
            if active {
                self.stop()
            } else if valid {
                let saved = self.save();
                self.analysis_note("Analiz başladı");
                self.watch.set(Some(&self.plan));
                self.analysis = true;
                if saved {
                    self.warning.clear()
                }
            } else {
                self.warning = "Piyasa seçin ve piyasa başına en az 10 TL ayırın.".into()
            }
        }
        if active {
            text(
                &p,
                o + vec2(200., 145.),
                format!("{} sn  ·  Sonraki kapanış", 60 - now() / 1000 % 60),
                13.,
                WHITE,
                false,
            );
        }
        let left = (w - 18.) * 0.518;
        let a = o + vec2(0., 205.);
        let b = a + vec2(left + 18., 0.);
        let right = w - left - 18.;
        panel(&p, r(a, 0., 0., left, 498.));
        panel(&p, r(b, 0., 0., right, 498.));
        let a = a + vec2(24., 20.);
        let b = b + vec2(24., 20.);
        let l = left - 48.;
        let d = right - 48.;
        heading(&p, a, false);
        heading(&p, b, true);
        let before = (self.budget.clone(), self.plan.mode, self.plan.on);
        let edit = !live && !s.busy && self.expected.is_none();
        text(&p, a + vec2(0., 70.), "Strateji", 14., DIM, false);
        let cr = r(a, l - 218., 51., 218., 39.);
        p.rect(
            cr,
            11,
            rgb(0xf5f3ff),
            Stroke::new(1., rgb(0xddd7ff)),
            StrokeKind::Inside,
        );
        u.scope_builder(UiBuilder::new().max_rect(cr.shrink2(vec2(7., 4.))), |u| {
            if !edit {
                u.disable()
            }
            u.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            u.visuals_mut().override_text_color = Some(rgb(0x4830c5));
            ComboBox::from_id_salt("strat")
                .height(270.)
                .width(204.)
                .selected_text(RichText::new(NAMES[self.plan.mode]).font(font(14., true)))
                .show_ui(u, |u| {
                    for i in [REBOUND, SURGE, MICRO, SCALP].into_iter().chain(0..SCALP) {
                        let m = &NAMES[i];
                        u.selectable_value(&mut self.plan.mode, i, *m);
                    }
                });
        });
        text(
            &p,
            a + vec2(0., 108.),
            if self.plan.mode == REBOUND {
                "5 dk düşüş ≥ %4  ·  60 dk çıkış  ·  Yalnız analiz"
            } else if self.plan.mode == SURGE {
                "1 dk artış ≥ %2  ·  15 dk çıkış  ·  Yalnız analiz"
            } else if self.plan.mode == MICRO {
                "1 dk  ·  Tepki  ·  Net hedef %0,40  ·  Stop %0,20"
            } else if self.plan.mode == SCALP {
                "1 dk  ·  Net hedef %0,40  ·  Stop %0,35  ·  Tekrar tara"
            } else if !live_mode(self.plan.mode) {
                "1 dk kapanış  ·  Araştırma modu, emir kapalı"
            } else {
                "1 dk kapanış  ·  Normal ve yüksek maliyet testi"
            },
            12.5,
            blue,
            false,
        );
        text(&p, a + vec2(0., 138.), "Yatırım bütçesi", 14., DIM, false);
        let boxr = r(a, 0., 154., l, 56.);
        p.rect(
            boxr,
            14,
            rgb(0xf6f7fb),
            Stroke::new(1., rgb(0xe3e7f2)),
            StrokeKind::Inside,
        );
        text(&p, a + vec2(14., 182.), "₺", 19., DIM, true);
        if edit {
            u.put(
                boxr.shrink2(vec2(39., 7.)),
                TextEdit::singleline(&mut self.budget)
                    .font(font(23., true))
                    .frame(false)
                    .text_color(NAVY)
                    .char_limit(12)
                    .vertical_align(Align::Center)
                    .desired_width(l - 80.),
            );
            self.plan.budget = self
                .budget
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && *x >= 0. && *x <= 1e7)
                .unwrap_or_default();
        } else {
            text(&p, a + vec2(40., 182.), &self.budget, 23., NAVY, true);
        }
        text(&p, a + vec2(0., 232.), "Piyasalar", 14., DIM, false);
        if edit
            && button(
                u,
                "catalog",
                r(a, 84., 217., 163., 30.),
                "Tüm TRY pariteleri",
                rgb(0xeeeaff),
                blue,
                9,
            )
        {
            self.slot = self.plan.on.iter().position(|x| !*x).unwrap_or(0);
            self.picker = true;
        }
        if edit
            && button(
                u,
                "all",
                r(a, l - 105., 218., 105., 28.),
                if count == 6 {
                    "Seçimi sil"
                } else {
                    "Tümünü seç"
                },
                WHITE,
                blue,
                9,
            )
        {
            self.plan.on = [count != 6; 6]
        }
        let cw = (l - 16.) / 3.;
        for i in 0..6 {
            let cell = r(
                a,
                (i % 3) as f32 * (cw + 8.),
                250. + (i / 3) as f32 * 48.,
                cw,
                40.,
            );
            let resp = u.interact(cell, u.id().with(("coin", i)), Sense::click());
            if edit && resp.clicked() {
                self.plan.on[i] = !self.plan.on[i]
            }
            let on = self.plan.on[i];
            if edit && resp.hovered() {
                u.ctx().set_cursor_icon(CursorIcon::PointingHand)
            }
            p.rect(
                cell,
                11,
                if on { rgb(0xf1efff) } else { WHITE },
                Stroke::new(
                    1.,
                    if resp.hovered() {
                        blue
                    } else if on {
                        rgb(0xd7d1ff)
                    } else {
                        rgb(0xe0e4f2)
                    },
                ),
                StrokeKind::Inside,
            );
            let pt = cell.left_center() + vec2(20., 0.);
            p.circle_filled(pt, 11., rgb(COLOUR[i]));
            if coins()[i] != COINS[i] {
                center(&p, pt, &coins()[i][..1], 13., WHITE);
            } else {
                match i {
                    1 => {
                        p.add(Shape::convex_polygon(
                            vec![
                                pt + vec2(0., -7.),
                                pt + vec2(4., 0.),
                                pt + vec2(0., 6.),
                                pt - vec2(4., 0.),
                            ],
                            WHITE,
                            Stroke::NONE,
                        ));
                        line(&p, pt - vec2(4., 0.), pt + vec2(0., 2.), 1., BLUE);
                        line(&p, pt + vec2(0., 2.), pt + vec2(4., 0.), 1., BLUE);
                    }
                    2 => {
                        for y in [-4., 0., 4.] {
                            line(
                                &p,
                                pt + vec2(-5., y + 0.8),
                                pt + vec2(5., y - 0.8),
                                2.,
                                WHITE,
                            );
                        }
                    }
                    _ => center(&p, pt, ["₿", "", "", "×", "◇", "Ð"][i], 14., WHITE),
                }
            }
            text(
                &p,
                pt + vec2(19., 0.),
                coins()[i],
                13.5,
                if on { rgb(0x3c299c) } else { DIM },
                true,
            );
            let check = cell.right_center() - vec2(17., 0.);
            p.rect(
                Rect::from_center_size(check, vec2(15., 15.)),
                4,
                if on { blue } else { WHITE },
                Stroke::new(1., if on { blue } else { rgb(0xb9bfd2) }),
                StrokeKind::Inside,
            );
            if on {
                line(&p, check - vec2(4., 0.), check + vec2(-1., 3.), 1.9, WHITE);
                line(&p, check + vec2(-1., 3.), check + vec2(4., -3.), 1.9, WHITE);
            }
        }
        let each = (l + 3.) / self.plan.on.iter().filter(|x| **x).count().max(1) as f32;
        let mut start = 0.;
        for i in 0..6 {
            if self.plan.on[i] {
                p.rect_filled(r(a, start, 352., each - 3., 6.), 3, rgb(COLOUR[i]));
                start += each;
            }
        }
        text(
            &p,
            a + vec2(0., 378.),
            if self.plan.valid() {
                format!("{:.2} TL / piyasa", self.plan.part())
            } else {
                "Piyasa başına en az 10 TL gerekli".into()
            },
            14.,
            if self.plan.valid() { NAVY } else { RED },
            true,
        );
        line(&p, a + vec2(0., 400.), a + vec2(l, 400.), 1., rgb(0xe4e6f2));
        text(
            &p,
            a + vec2(0., 424.),
            "Gerçek parayla işlem",
            14.,
            NAVY,
            true,
        );
        let switch = r(a, l - 46., 411., 46., 26.);
        let res = u
            .interact(switch, u.id().with("live"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let anim = u.ctx().animate_bool(res.id.with("on"), live);
        p.rect_filled(switch, 13, if live { RED } else { rgb(0xbec6d3) });
        p.circle_filled(
            switch.left_center() + vec2(13. + 20. * anim, 0.),
            10.,
            WHITE,
        );
        let block = if !s.journal_ready {
            "Günlük kullanılamıyor."
        } else if !live_mode(self.plan.mode) {
            "Bu strateji yalnızca analiz için."
        } else if !s.connected {
            "Önce hesabınızı bağlayın."
        } else if !s.fresh(now()) {
            "Hesap bakiyesini yenileyin."
        } else if !s.tradable {
            "İşlem yetkisi veya komisyon doğrulanmadı."
        } else if s.busy {
            "Hesap kontrolü sürüyor."
        } else if !connected {
            "WebSocket bağlantısı bekleniyor."
        } else if !self.plan.valid() {
            "İşlem planını tamamlayın."
        } else if s.cash < self.plan.budget {
            "Kullanılabilir bakiye yetersiz."
        } else if s.journal.lock || s.journal.pause_until > now() {
            "Risk koruması etkin."
        } else if !s.journal.positions.is_empty() {
            "Açık pozisyon var."
        } else {
            ""
        };
        if res.clicked() {
            if live {
                self.stop()
            } else if block.is_empty() {
                if self.analysis {
                    self.analysis_note("Analiz durdu");
                }
                self.watch.set(None);
                self.analysis = false;
                self.confirm = true
            } else {
                self.warning = block.into()
            }
        }
        text(
            &p,
            a + vec2(0., 451.),
            if live {
                "Otomatik emir gönderimi etkin."
            } else {
                "Kapalıyken hesabınızdan emir gönderilmez."
            },
            12.5,
            if live { RED } else { DIM },
            false,
        );
        if before != (self.budget.clone(), self.plan.mode, self.plan.on) {
            if self.analysis {
                self.send(Cmd::Note(crate::logbook::Event::new(
                    "Analiz durdu",
                    Some(before.1),
                    None,
                    "Plan değişti",
                )));
            }
            self.watch.set(None);
            self.analysis = false;
            self.warning.clear();
            self.save();
        }
        paint_tex(u, &self.tex[2], r(b, 0., 52., d, 125.), 17);
        text(
            &p,
            b + vec2(18., 75.),
            "Kullanılabilir bakiye",
            14.,
            DIM,
            false,
        );
        text(
            &p,
            b + vec2(18., 113.),
            if s.fresh(now()) {
                format!("{:.2} TL", s.cash)
            } else {
                "—".into()
            },
            30.,
            NAVY,
            true,
        );
        text(
            &p,
            b + vec2(18., 153.),
            if s.connected && !s.fresh(now()) {
                "Bakiye güncel değil · Hesabım’dan yenileyin"
            } else if s.connected {
                "Hesap bağlı"
            } else {
                "Hesap bağlı değil"
            },
            13.,
            DIM,
            false,
        );
        for (idx, (name, val, good)) in [
            (
                "Piyasa verisi",
                format!("{n}/{count} güncel"),
                n == count && count > 0,
            ),
            (
                "WebSocket",
                if connected {
                    "Bağlı".into()
                } else {
                    "Bekleniyor".into()
                },
                connected,
            ),
            (
                "Günlük zarar sınırı",
                format!("{:.2} TL", s.journal.base(self.plan.budget) * 0.02),
                false,
            ),
            ("İki kayıp sonrası", "60 dk mola".into(), false),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 207. + idx as f32 * 42.;
            text(&p, b + vec2(0., y), name, 14., DIM, false);
            if idx < 2 {
                p.rect_filled(
                    r(b, d - 118., y - 14., 118., 28.),
                    14,
                    rgb(if good { 0xe4f8f0 } else { 0xfff4e6 }),
                );
                let color = if good { GREEN } else { rgb(0xa15c12) };
                p.circle_filled(b + vec2(d - 103., y), 4., color);
                center(&p, b + vec2(d - 53., y), &val, 12.5, color);
            } else {
                p.text(
                    b + vec2(d, y),
                    Align2::RIGHT_CENTER,
                    val,
                    font(14., true),
                    NAVY,
                );
            }
            line(
                &p,
                b + vec2(0., y + 21.),
                b + vec2(d, y + 21.),
                1.,
                rgb(0xeef0f7),
            );
        }
        text(&p, b + vec2(0., 374.), clock, 12., DIM, false);
        if !s.journal_ready {
            center(
                &p,
                b + vec2(d / 2., 418.),
                "Hesap bağlantısı kilitli",
                14.,
                RED,
            );
            return;
        }
        if button(
            u,
            "connect",
            r(b, 0., 396., d, 44.),
            if live {
                "Hesap için önce durdurun"
            } else if s.connected {
                "Hesabım"
            } else {
                "Hesabı bağla"
            },
            rgb(0xeeeaff),
            rgb(0x4a2ccd),
            13,
        ) && !live
        {
            self.account = true
        }
        center(
            &p,
            b + vec2(d / 2., 460.),
            if live {
                "Açık emirleri İşlemler’de izleyin."
            } else {
                "Analiz için hesap gerekmez."
            },
            12.,
            DIM,
        );
    }
}
impl Desk {
    fn analysis_note(&mut self, kind: &str) {
        let coins = coins()
            .iter()
            .enumerate()
            .filter(|(k, _)| self.plan.on[*k])
            .map(|(_, c)| *c)
            .collect::<Vec<_>>()
            .join(" · ");
        self.send(Cmd::Note(crate::logbook::Event::new(
            kind,
            Some(self.plan.mode),
            None,
            &format!("{:.2} TL  |  {coins}  |  Emir yok", self.plan.budget),
        )));
    }
    fn history(&mut self, u: &mut Ui, j: &Journal) {
        card(WHITE).show(u, |u| {
            u.set_width(u.available_width());
            u.horizontal(|u| {
                u.label(txt("İşlem günlüğü", 19., NAVY).strong());
                u.label(txt(format!("{} / 2.000 kayıt", j.events.len()), 13., DIM));
                u.with_layout(Layout::right_to_left(Align::Center), |u| {
                    if u.add_enabled(
                        !j.events.is_empty(),
                        Button::new(txt("Tümünü CSV’ye aktar", 14., WHITE))
                            .fill(BLUE)
                            .corner_radius(9),
                    )
                    .clicked()
                    {
                        self.export_msg = match j.export(&self.dir) {
                            Ok(path) => format!("Kaydedildi  ·  {}", path.display()),
                            Err(_) => "CSV yazılamadı. Klasör izinlerini kontrol edin.".into(),
                        };
                    }
                    #[cfg(windows)]
                    if u.button("Klasörü aç").clicked() {
                        if std::process::Command::new("explorer.exe")
                            .arg(&self.dir)
                            .spawn()
                            .is_err()
                        {
                            self.export_msg = "Klasör açılamadı.".into();
                        }
                    }
                });
            });
            if !self.export_msg.is_empty() {
                u.label(txt(&self.export_msg, 13., DIM));
            }
            u.horizontal(|u| {
                for (i, s) in ["Tümü", "Emirler", "Kapanışlar", "Analiz", "Uyarılar"]
                    .iter()
                    .enumerate()
                {
                    if u.selectable_value(&mut self.log_filter, i, *s).clicked() {
                        self.log_page = 0
                    }
                }
                u.with_layout(Layout::right_to_left(Align::Center), |u| {
                    if u.add(
                        TextEdit::singleline(&mut self.query)
                            .hint_text("Piyasa veya emir ara")
                            .desired_width(178.),
                    )
                    .changed()
                    {
                        self.log_page = 0
                    }
                });
            });
            let q = self.query.trim().to_lowercase();
            let filtered: Vec<_> = j
                .events
                .iter()
                .filter(|e| {
                    let ok = match self.log_filter {
                        1 => !e.order.is_empty(),
                        2 => e.net.is_some(),
                        3 => e.kind.starts_with("Analiz"),
                        4 => {
                            e.kind.contains("uyarısı")
                                || e.kind == "Uyarı"
                                || e.kind == "Test engeli"
                                || e.kind == "Risk molası"
                        }
                        _ => true,
                    };
                    ok && (q.is_empty()
                        || [&e.market, &e.kind, &e.order, &e.strategy, &e.detail]
                            .iter()
                            .any(|s| s.to_lowercase().contains(&q)))
                })
                .collect();
            let pages = filtered.len().div_ceil(8).max(1);
            self.log_page = self.log_page.min(pages - 1);
            if filtered.is_empty() {
                u.add_space(8.);
                u.label(txt(
                    if j.events.is_empty() {
                        "Henüz kayıt yok. Analiz ve emir olayları burada görünecek."
                    } else {
                        "Eşleşen kayıt yok."
                    },
                    14.,
                    DIM,
                ));
            }
            for e in filtered.iter().skip(self.log_page * 8).take(8) {
                u.separator();
                let col = if let Some(net) = e.net {
                    if net > 0. {
                        GREEN
                    } else {
                        RED
                    }
                } else if e.kind.starts_with("Analiz") {
                    BLUE
                } else {
                    NAVY
                };
                u.horizontal_wrapped(|u| {
                    u.label(txt(e.time(), 13., DIM));
                    u.label(txt(&e.kind, 14., col).strong());
                    if !e.market.is_empty() {
                        u.label(txt(format!("{} / TRY", e.market), 14., NAVY).strong());
                    }
                    u.label(txt(&e.strategy, 13., DIM));
                    if let Some(v) = e.qty {
                        u.label(txt(format!("{v:.8} adet"), 13., NAVY));
                    }
                    if let Some(v) = e.price {
                        u.label(txt(format!("{} TL", price(v)), 13., NAVY));
                    }
                    if let Some(v) = e.net {
                        u.label(txt(format!("≈ {v:+.2} TL"), 15., col).strong());
                    }
                });
                u.horizontal_wrapped(|u| {
                    if !e.order.is_empty() {
                        u.label(txt(&e.order, 12., DIM));
                    }
                    u.label(txt(&e.detail, 13., DIM));
                });
            }
            u.separator();
            u.horizontal(|u| {
                u.label(txt(
                    "TSİ   ·   Net sonuçlar tahminidir. Analiz kayıtları emir değildir.",
                    13.,
                    DIM,
                ));
                u.with_layout(Layout::right_to_left(Align::Center), |u| {
                    if u.add_enabled(self.log_page + 1 < pages, Button::new("Eski"))
                        .clicked()
                    {
                        self.log_page += 1
                    }
                    u.label(format!("{} / {pages}", self.log_page + 1));
                    if u.add_enabled(self.log_page > 0, Button::new("Yeni"))
                        .clicked()
                    {
                        self.log_page -= 1
                    }
                });
            });
        });
    }
}

fn why_panel(u: &mut Ui, p: &Plan, rows: &[Row; 6], selected: &mut Option<usize>) {
    if selected.is_some_and(|k| !p.on[k]) {
        *selected = None
    }
    u.horizontal_wrapped(|u| {
        u.selectable_value(selected, None, "Tümü");
        for (k, on) in p.on.iter().enumerate() {
            if *on {
                u.selectable_value(selected, Some(k), coins()[k]);
            }
        }
    });
    let mut sum = diagnostic::Counts::default();
    let mut missing = vec![];
    for (k, r) in rows.iter().enumerate() {
        if !p.on[k] || selected.is_some_and(|v| v != k) {
            continue;
        }
        if r.bars.len() != KEEP || r.bars.last().is_none_or(|x| x.t + M != now() / M * M) {
            missing.push(coins()[k]);
            continue;
        }
        let c = &r.reasons[p.mode];
        sum.signals += c.signals;
        for (&why, &n) in &c.rejected {
            *sum.rejected.entry(why).or_default() += n;
        }
    }
    if !missing.is_empty() {
        u.label(txt(
            format!("Güncel 4.440 mum bekleniyor  ·  {}", missing.join(", ")),
            14.,
            DIM,
        ));
        return;
    }
    let total = sum.total();
    if total == 0 {
        u.label("Piyasa seçin.");
        return;
    }
    u.add_space(4.);
    u.columns(3, |cols| {
        for (i, (label, v, col, bg)) in [
            ("İncelenen kapanış", total, NAVY, 0xf1f3fa),
            ("Sinyal", sum.signals, GREEN, 0xe3f8f1),
            ("Elenen", total - sum.signals, BLUE, 0xf0edff),
        ]
        .into_iter()
        .enumerate()
        {
            Frame::new()
                .fill(rgb(bg))
                .inner_margin(13)
                .corner_radius(13)
                .show(&mut cols[i], |u| {
                    u.set_width(u.available_width());
                    u.horizontal(|u| {
                        u.label(txt(label, 14., DIM));
                        u.with_layout(Layout::right_to_left(Align::Center), |u| {
                            u.label(
                                RichText::new(v.to_string())
                                    .font(font(18., true))
                                    .color(col),
                            );
                        });
                    });
                });
        }
    });
    u.label(txt("İlk karşılanmayan koşul   ·   Son 3 gün", 15., NAVY).strong());
    let mut reject: Vec<_> = sum.rejected.iter().collect();
    reject.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for (why, &n) in reject {
        let (rc, _) = u.allocate_exact_size(vec2(u.available_width(), 21.), Sense::hover());
        let pr = n as f32 / total as f32;
        let width = rc.width() - 390.;
        text(u.painter(), rc.left_center(), why, 14., NAVY, false);
        let start = rc.left_center() + vec2(235., -5.);
        u.painter()
            .rect_filled(Rect::from_min_size(start, vec2(width, 10.)), 5, PAPER);
        u.painter().rect_filled(
            Rect::from_min_size(start, vec2((width * pr).max(1.), 10.)),
            5,
            BLUE,
        );
        u.painter().text(
            rc.right_center(),
            Align2::RIGHT_CENTER,
            format!("{n}     %{:.2}", pr * 100.),
            font(13., true),
            DIM,
        );
    }
    u.separator();
    u.label(txt("Her piyasa ve dakika bir kez sayılır. Sinyal, emir anlamına gelmez. Son kapanışın sonraki mumu henüz yok.",13.,DIM));
    Grid::new("decision")
        .num_columns(3)
        .spacing(vec2(28., 3.))
        .show(u, |u| {
            for a in ["Piyasa", "Son kapanış", "Güncel test koşulu"] {
                u.label(txt(a, 13., DIM));
            }
            u.end_row();
            for (k, row) in rows.iter().enumerate() {
                if !p.on[k] || selected.is_some_and(|v| v != k) {
                    continue;
                }
                u.label(txt(coins()[k], 14., NAVY).strong());
                u.label(if row.sig.allow(p.mode) {
                    "Sinyal var"
                } else {
                    row.sig.label(p.mode)
                });
                u.label(diagnostic::explain(row, p.mode));
                u.end_row();
            }
        });
}
impl Desk {
    fn forward_panel(&mut self, u: &mut Ui, rows: &[Row; 6], rate: Option<f64>) {
        let watch = self.watch.view.lock().unwrap();
        let mut selected = 0;
        use forward::{Point, Summary, WINDOWS};
        u.horizontal_wrapped(|u| {
            u.selectable_value(&mut self.observed, false, "Son 3 gün");
            u.selectable_value(&mut self.observed, true, "Canlı takip");
            u.with_layout(Layout::right_to_left(Align::Center), |u| {
                if u.add_enabled(
                    !watch.entries.is_empty(),
                    Button::new(txt("Canlı veriyi CSV’ye aktar", 13., WHITE))
                        .fill(BLUE)
                        .corner_radius(9),
                )
                .clicked()
                {
                    self.note28 = match watch.export(&self.dir) {
                        Ok(p) => format!("Kaydedildi  ·  {}", p.display()),
                        Err(_) => "CSV yazılamadı. Klasör izinlerini kontrol edin.".into(),
                    };
                }
            });
        });
        if !self.note28.is_empty() {
            u.label(txt(&self.note28, 13., DIM));
        }
        let mut by_coin = [[Summary::default(); 4]; 6];
        let mut pending = [0; 4];
        if self.observed {
            for x in &watch.entries {
                if x.symbol() != coins()[x.k] || x.mode != self.plan.mode || !self.plan.on[x.k] {
                    continue;
                }
                selected += 1;
                for (i, m) in x.marks.iter().enumerate() {
                    match m {
                        Point::Seen(_, bid) => by_coin[x.k][i].add(x.ask, *bid),
                        Point::Missing => by_coin[x.k][i].missed += 1,
                        Point::Waiting => pending[i] += 1,
                    }
                }
            }
            u.label(txt(
                format!(
                    "{}  ·  {} kayıt  ·  İlk satış fiyatından sonraki alış fiyatına",
                    if self.analysis {
                        "Analiz açık"
                    } else {
                        "Yeni kayıt için Planım’da Başlat’a basın"
                    },
                    selected
                ),
                13.,
                DIM,
            ));
        } else {
            for (k, row) in rows.iter().enumerate() {
                if !self.plan.on[k] {
                    continue;
                }
                if row.bars.len() != KEEP
                    || row.bars.last().is_none_or(|b| b.t + M != now() / M * M)
                {
                    u.label(txt(
                        format!("{} için güncel 4.440 mum bekleniyor.", coins()[k]),
                        14.,
                        DIM,
                    ));
                    return;
                }
                by_coin[k] = row.outcomes[self.plan.mode];
            }
            u.label(txt("Kapanış sinyalinden sonraki açılıştan ölçülür. Süresi dolmayan sinyaller sayılmaz.",13.,DIM));
        }
        drop(watch);
        let mut totals = [Summary::default(); 4];
        for c in &by_coin {
            for i in 0..4 {
                totals[i].combine(c[i]);
            }
        }
        let mean = |s: Summary, v: f64| {
            if s.n == 0 {
                "—".to_string()
            } else {
                format!("{:+.3}%", v / s.n as f64)
            }
        };
        let color = |s: Summary| {
            if s.n == 0 {
                DIM
            } else if s.sum > 0. {
                GREEN
            } else if s.sum < 0. {
                RED
            } else {
                DIM
            }
        };
        u.columns(4, |cols| {
            for (i, col) in cols.iter_mut().enumerate() {
                let v = totals[i];
                let active = i == self.horizon;
                let (rc, resp) =
                    col.allocate_exact_size(vec2(col.available_width(), 111.), Sense::click());
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.horizon = i;
                }
                let p = col.painter();
                let o = rc.min + vec2(14., 0.);
                p.rect(
                    rc,
                    15,
                    if active { rgb(0xf1efff) } else { PAPER },
                    Stroke::new(1., if active { BLUE } else { PAPER }),
                    StrokeKind::Inside,
                );
                text(
                    p,
                    o + vec2(0., 20.),
                    format!("{} dk   ·   Ort. net", WINDOWS[i]),
                    13.,
                    if active { BLUE } else { DIM },
                    true,
                );
                text(p, o + vec2(0., 49.), mean(v, v.sum), 23., color(v), true);
                text(
                    p,
                    o + vec2(0., 77.),
                    format!("Stres   {}", mean(v, v.stress)),
                    12.5,
                    DIM,
                    false,
                );
                text(
                    p,
                    o + vec2(0., 96.),
                    format!("{} ölçüm   ·   {} eksik", v.n, v.missed),
                    12.,
                    DIM,
                    false,
                );
            }
        });
        let i = self.horizon;
        u.label(
            txt(
                format!(
                    "{} dakika sonra   ·   {}{}",
                    WINDOWS[i],
                    NAMES[self.plan.mode],
                    if self.observed {
                        format!("   ·   {} bekliyor", pending[i])
                    } else {
                        String::new()
                    }
                ),
                16.,
                NAVY,
            )
            .strong(),
        );
        u.label(txt(format!("Ortalama brüt hareket   {}     ·     Başabaş için gereken artış   +{:.3}%     ·     Stres   +{:.3}%",mean(totals[i],totals[i].gross),forward::breakeven(false),forward::breakeven(true)),13.,DIM));
        Frame::new()
            .fill(rgb(0xf1efff))
            .corner_radius(12)
            .inner_margin(12)
            .show(u, |u| {
                u.set_width(u.available_width());
                u.horizontal_wrapped(|u| {
                    u.label(txt("Maliyet senaryosu", 14., NAVY).strong());
                    if rate.is_some() {
                        u.checkbox(&mut self.account_rate, "Hesap oranı");
                    }
                    let use_account = rate.is_some() && self.account_rate;
                    if use_account {
                        u.label(format!("Ücret %{:0.3}", rate.unwrap() * 100.));
                    } else {
                        u.label("Ücret");
                        u.add(
                            Slider::new(&mut self.fee_bp, 0..=30)
                                .custom_formatter(|x, _| format!("%{:.2}", x / 100.)),
                        );
                    }
                    u.label("Kayma");
                    u.add(
                        Slider::new(&mut self.slip_bp, 0..=30)
                            .custom_formatter(|x, _| format!("%{:.2}", x / 100.)),
                    );
                    if u.button("Sıfırla").clicked() {
                        self.fee_bp = 15;
                        self.slip_bp = 5;
                        self.account_rate = false;
                    }
                });
                let fee = rate
                    .filter(|_| self.account_rate)
                    .unwrap_or(self.fee_bp as f64 / 10000.);
                let slip = self.slip_bp as f64 / 10000.;
                let required = forward::threshold(fee, slip);
                u.horizontal_wrapped(|u| {
                    u.label(
                        txt(
                            format!("{} dk   ·   Başabaş +{:.3}%", WINDOWS[i], required),
                            14.,
                            BLUE,
                        )
                        .strong(),
                    );
                    if totals[i].n > 0 {
                        let value =
                            forward::repriced(totals[i].gross / totals[i].n as f64, fee, slip);
                        u.label(
                            txt(
                                format!("Ortalama net {value:+.3}%"),
                                14.,
                                if value > 0. { GREEN } else { RED },
                            )
                            .strong(),
                        );
                    }
                    u.label(txt(
                        "Yalnız bu satırı etkiler. Emir ayarları değişmez.",
                        12.,
                        DIM,
                    ));
                });
            });
        if self.observed && totals[i].n == 0 {
            u.label(txt("Bu seçimde henüz tamamlanmış canlı ölçüm yok. Geçmiş mumlar canlı sonuçlara eklenmez.",14.,BLUE));
        }
        Grid::new("horizon-table")
            .num_columns(7)
            .spacing(vec2(20., 5.))
            .min_row_height(26.)
            .show(u, |u| {
                for h in [
                    "Piyasa",
                    "Pozitif / toplam",
                    "Pozitif oranı",
                    "Ort. brüt",
                    "Ort. net",
                    "Stres",
                    "Net karşılaştırma",
                ] {
                    u.label(txt(h, 13., DIM).strong());
                }
                u.end_row();
                let scale = by_coin
                    .iter()
                    .filter(|r| r[i].n > 0)
                    .map(|r| (r[i].sum / r[i].n as f64).abs())
                    .fold(0.01, f64::max);
                for (k, c) in by_coin.iter().enumerate() {
                    if !self.plan.on[k] {
                        continue;
                    }
                    let v = c[i];
                    badge(u, k);
                    u.label(format!("{} / {}", v.wins, v.n));
                    u.label(if v.n > 0 {
                        format!("%{:.1}", 100. * v.wins as f64 / v.n as f64)
                    } else {
                        "—".into()
                    });
                    u.label(txt(mean(v, v.gross), 14., DIM));
                    u.label(txt(mean(v, v.sum), 14., color(v)).strong());
                    u.label(txt(mean(v, v.stress), 14., DIM));
                    let (rc, _) = u.allocate_exact_size(vec2(160., 20.), Sense::hover());
                    let mid = rc.center();
                    let p = u.painter();
                    p.rect_filled(Rect::from_center_size(mid, vec2(160., 10.)), 5, PAPER);
                    if v.n > 0 {
                        p.rect_filled(
                            Rect::from_two_pos(
                                mid - vec2(0., 5.),
                                mid + vec2((78. * v.sum / v.n as f64 / scale) as f32, 5.),
                            ),
                            4,
                            color(v),
                        );
                    }
                    line(p, mid - vec2(0., 8.), mid + vec2(0., 8.), 1., DIM);
                    u.end_row();
                }
            });
        u.separator();
        u.label(txt(
            "Yön başına ücret / kayma    •    Normal %0,15 / %0,05    •    Stres %0,30 / %0,15",
            13.,
            DIM,
        ));
        u.label(txt("Sinyaller bağımsız ölçülür ve çakışabilir. Stop, hedef ve portföy kuralları uygulanmaz. Emir gönderilmez.",13.,DIM));
    }
}

fn market_health(u: &mut Ui, plan: &Plan, rows: &[Row; 6], connected: bool) {
    let t = now();
    card(WHITE).show(u,|u|{
        u.set_width(u.available_width());
        u.horizontal(|u|{
            u.label(txt("Piyasa kontrolü",18.,NAVY).strong());
            u.label(if connected{txt("●  WebSocket bağlı",13.,GREEN)}else{txt("●  Akış kesildi",13.,RED)});
        });
        Grid::new("market_health").spacing(vec2(32.,7.)).show(u,|u|{
            for h in ["Parite","Fiyat yaşı","Makas","1 dk mum","Sinyal kontrolü","Geçmiş test"]{u.label(txt(h,13.,DIM));}u.end_row();
            for (k,r) in rows.iter().enumerate().filter(|(k,_)|plan.on[*k]){
                let q=r.book;
                let fresh=q.at>0 && q.at<=t && t-q.at<=2500 && connected;
                let age=if q.at==0 || q.at>t{"—".into()}else{format!("{:.1} sn",(t-q.at) as f64/1000.)};
                let spread=if fresh && q.bid>0. && q.ask>q.bid{format!("%{:.3}",100.*(q.ask/q.bid-1.))}else{"—".into()};
                let reason=if !connected{Err("Bağlantı bekleniyor".into())}else if !r.error.is_empty(){Err(r.error.clone())}else if r.bars.len()<KEEP{Err("Geçmiş yükleniyor".into())}else if let Err(e)=q.check(t){Err(e)}else{r.gate(plan.mode,t).map(|_|())};
                u.label(txt(format!("{}/TRY",coins()[k]),14.,NAVY).strong());
                u.label(txt(age,14.,if fresh{GREEN}else{RED}));
                u.label(txt(spread,14.,NAVY));
                u.label(txt(format!("{} / {KEEP}",r.bars.len()),14.,NAVY));
                u.label(match reason{Ok(())=>txt("Sinyal var",14.,GREEN),Err(e)=>txt(e,14.,DIM)});
                u.label(txt(diagnostic::explain(r,plan.mode),13.,DIM));
                u.end_row();
            }
        });
        u.label(txt("Sinyal, alım onayı değildir. Gerçek emir için geçmiş test, maliyet ve hesap kontrolleri de gerekir.",13.,DIM));
    });
}
impl Desk {
    fn market_dialog(&mut self, ctx: &Context, s: &State) {
        Window::new("TRY piyasaları").anchor(Align2::CENTER_CENTER,Vec2::ZERO).resizable(false).collapsible(false).show(ctx,|u|{
   u.set_width(675.);
   let list=markets::LIST.lock().unwrap();
   let fee=s.verified_fee(now()).unwrap_or(0.0015);
   let fresh=now().abs_diff(list.at)<90000;
   u.horizontal(|u|{
    u.add(TextEdit::singleline(&mut self.search).hint_text("Coin ara").desired_width(140.));
    u.checkbox(&mut self.fit_only,"Bütçeye uygun");
    u.label(format!("{} piyasa · {:.2} TL · %{:.3} ücret",list.data.len(),self.plan.budget,fee*100.));
    if u.button("Kapat").clicked(){self.picker=false;}
   });
   if !list.error.is_empty(){u.label(txt(&list.error,13.,RED));}
   if list.data.is_empty(){u.label("Binance TR listesi bekleniyor…");return;}
   let editable=s.journal_ready && !s.busy && !self.analysis && !self.ctrl.live.load(Ordering::SeqCst) && s.journal.positions.is_empty() && s.journal.until.iter().all(|&x|x<=now());
   if !editable{u.label(txt("Değiştirmek için durdurun. Açık pozisyon ve soğuma süresi olmamalı.",13.,RED));}
   u.horizontal(|u|{u.label("Değiştirilecek alan");for (i,c) in coins().iter().enumerate(){u.selectable_value(&mut self.slot,i,*c);}});
   u.label(txt("Tek seç, bütçeyi tek pariteye ayırır ve Mikro TL modunu seçer. Emir göndermez.",13.,DIM));
   u.label(txt("Ön kontrol yaklaşık 45 sn arayla yenilenir. Emir öncesi canlı fiyat ve ek testler gerekir.",13.,DIM));
   let query=self.search.trim().to_ascii_uppercase();
   let mut entries=vec![];
   for (name,(rule,q)) in &list.data{
    if !name.contains(&query){continue;}
    let check=if fresh{preflight(rule,*q,s.journal.base(self.plan.budget),self.plan.budget,fee)}else{Err("Eski veri".into())};
    if self.fit_only && check.is_err(){continue;}
    let spread=if q.bid>0. && q.ask>q.bid{100.*(q.ask/q.bid-1.)}else{f64::INFINITY};
    entries.push((name,q,spread,check));
   }
   entries.sort_by(|a,b|a.3.is_err().cmp(&b.3.is_err()).then(a.2.total_cmp(&b.2)));
   u.label(txt(format!("{} sonuç  ·  Alış fiyatı   /   Makas   /   Tahmini emir tutarı",entries.len()),14.,BLUE));
   if entries.is_empty(){u.label(txt("Eşleşme yok. Bütçe filtresini kapatıp tutarın üzerine gelerek nedeni görebilirsiniz.",13.,RED));}
   ScrollArea::vertical().max_height(320.).show_rows(u,30.,entries.len(),|u,range|{
    for i in range{
     let (name,q,spread,result)=&entries[i];
     u.horizontal(|u|{
      u.add_sized([106.,26.],Label::new(txt(format!("{name}/TRY"),14.,NAVY).strong()));
      u.add_sized([105.,26.],Label::new(price(q.ask)));
      u.add_sized([74.,26.],Label::new(if spread.is_finite(){format!("%{spread:.3}")}else{"—".into()}));
      u.add_sized([130.,26.],Label::new(match result{Ok(x)=>txt(format!("{x:.2} TL"),14.,GREEN),Err(_)=>txt("Uygun değil",14.,DIM)})).on_hover_text(result.as_ref().err().cloned().unwrap_or_default());
      let mut names=coins().map(str::to_string);
      let existing=names.iter().position(|x|x==*name);
      let k=existing.unwrap_or(self.slot);
      names[k]=name.to_string();
      let swap=u.add_enabled(editable && existing.is_none(),Button::new("Değiştir")).clicked();
      let single=u.add_enabled(editable,Button::new("Tek seç")).clicked();
      if single||swap{
        if existing.is_none(){self.send(Cmd::Markets(names.clone()));}
        if single{
         if existing.is_some(){self.plan.on=std::array::from_fn(|i|i==k);self.plan.mode=MICRO;self.focus_coin=k;self.save();}
         else{self.expected=Some((names,k));}
        }
        self.sized=[None;6];self.compare=Compare::default();self.noted=[0;6];self.picker=false;
      }
     });
    }
   });
  });
    }
    fn money_test(&mut self, u: &mut Ui, s: &State, rows: &[Row; 6]) {
        let p = &self.plan;
        if !matches!(p.mode, MICRO | SCALP) || !p.valid() {
            return;
        }
        let fee = s.verified_fee(now()).unwrap_or(0.0015).max(0.0015);
        let risk = s.journal.base(p.budget) * 0.005;
        card(WHITE).show(u, |u| {
            u.set_width(u.available_width());
            u.label(
                txt(
                    format!("Bütçe testi  ·  {:.2} TL / piyasa", p.part()),
                    18.,
                    NAVY,
                )
                .strong(),
            );
            u.label(txt(
                "3 gün  ·  Alış ücreti coinden, satış ücreti TL’den düşülür  ·  Kalan miktar nakit sayılmaz",
                13.,
                DIM,
            ));
            for (k, r) in rows.iter().enumerate().filter(|(i, _)| p.on[*i]) {
                let c = coins()[k];
                if r.bars.len() < KEEP {
                    u.label(format!("{c} · Mumlar bekleniyor"));
                    continue;
                }
                let Some(rule) = markets::rule(k) else {
                    u.label(format!("{c} · Güncel borsa kuralları bekleniyor"));
                    continue;
                };
                let key = (
                    r.bars.last().unwrap().t,
                    p.part().to_bits(),
                    fee.to_bits(),
                    p.mode,
                    risk.to_bits(),
                    markets::LIST.lock().unwrap().at,
                );
                if self.sized[k].is_none_or(|x| x.0 != key) {
                    self.sized[k] = Some((
                        key,
                        sized_test(r, &rule, p, fee, 0.0005, risk),
                        sized_test(r, &rule, p, fee, 0.0015, risk),
                    ));
                }
                let (_, a, b) = self.sized[k].unwrap();
                let status = match r.book.check(now()).and_then(|_| {
                    preflight_mode(
                        &rule,
                        r.book,
                        s.journal.base(p.budget),
                        p.part(),
                        fee,
                        p.mode,
                    )
                }) {
                    Err(e) => e,
                    Ok(_) if !a.acceptable() => a.explanation().into(),
                    Ok(_) if !b.acceptable() => format!("Stres · {}", b.explanation()),
                    Ok(_) => "Bütçe testi geçti".into(),
                };
                u.horizontal_wrapped(|u| {
                    u.label(txt(c, 14., NAVY).strong());
                    u.label(format!(
                        "{} / {} kârlı   {}    {:+.3} TL   /   Stres {:+.3} TL   ·   Düşüş %{:.2}",
                        a.wins,
                        a.n,
                        if a.n == 0 {
                            "—".into()
                        } else {
                            format!("(%{:.1})", 100. * a.wins as f64 / a.n as f64)
                        },
                        a.net * p.part(),
                        b.net * p.part(),
                        a.dd * 100.
                    ));
                    if a.n>0 {
                        u.label(txt(format!("Kapananlar  ·  Brüt {:+.3} TL   −   Ücret {:.3} TL   −   Kalıntı {:.3} TL   =   Net {:+.3} TL",a.gross,a.commission,a.dust,a.gross-a.commission-a.dust),13.,DIM));
                    }
                    u.label(txt(
                        &status,
                        13.,
                        if status == "Bütçe testi geçti" {
                            GREEN
                        } else {
                            DIM
                        },
                    ));
                });
            }
        });
    }
}
