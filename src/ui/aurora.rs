use super::*;
pub const WHITE: Color32 = Color32::WHITE;
pub fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub fn font(size: f32, bold: bool) -> FontId {
    if bold {
        FontId::new(size, FontFamily::Name("Inter Bold".into()))
    } else {
        FontId::proportional(size)
    }
}
pub fn install(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (name, family, bytes) in [
        (
            "Inter",
            FontFamily::Proportional,
            &include_bytes!("../../fonts/450.ttf")[..],
        ),
        (
            "Inter Bold",
            FontFamily::Name("Inter Bold".into()),
            &include_bytes!("../../fonts/680.ttf")[..],
        ),
    ] {
        f.font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        f.families.entry(family).or_default().insert(0, name.into());
    }
    ctx.set_fonts(f);
}
pub fn r(o: Pos2, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(o + vec2(x, y), vec2(w, h))
}
pub fn text(p: &Painter, at: Pos2, s: impl ToString, size: f32, col: Color32, bold: bool) {
    p.text(
        at,
        Align2::LEFT_CENTER,
        s.to_string(),
        font(size, bold),
        col,
    );
}
pub fn center(p: &Painter, at: Pos2, s: &str, size: f32, col: Color32) {
    p.text(at, Align2::CENTER_CENTER, s, font(size, true), col);
}
pub fn line(p: &Painter, a: Pos2, b: Pos2, w: f32, c: Color32) {
    p.line_segment([a, b], Stroke::new(w, c));
}
pub fn panel(p: &Painter, rect: Rect) {
    for j in 1..=14 {
        p.rect_filled(
            rect.translate(vec2(0., 5.)).expand(j as f32),
            24 + j,
            Color32::from_rgba_unmultiplied(66, 55, 151, 1),
        );
    }
    p.rect_filled(rect, 23, WHITE);
}
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let k = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0., 1.)) as u8;
    Color32::from_rgb(k(a.r(), b.r()), k(a.g(), b.g()), k(a.b(), b.b()))
}
pub fn texture(ctx: &Context, kind: usize) -> TextureHandle {
    let mut px = vec![];
    for j in 0..128 {
        for i in 0..512 {
            let x = i as f32 / 511.;
            let y = j as f32 / 127.;
            let c = match kind {
                0 => {
                    let c = mix(rgb(0x12102f), rgb(0x123962), x * x);
                    mix(
                        c,
                        rgb(0x5e27bf),
                        0.83 * (-((x - 0.71) * 3.6).powi(2) - ((y - 1.12) * 1.48).powi(2)).exp(),
                    )
                }
                1 => mix(
                    mix(rgb(0xebe8ff), rgb(0xe0f7ff), x),
                    rgb(0xf6f7fc),
                    y * 1.25,
                ),
                _ => mix(rgb(0xf1efff), rgb(0xdff7fe), x * 0.8 + y * 0.2),
            };
            px.push(c);
        }
    }
    ctx.load_texture(
        format!("gradient{kind}"),
        ColorImage {
            size: [512, 128],
            pixels: px,
        },
        TextureOptions::LINEAR,
    )
}
pub fn paint_tex(u: &Ui, t: &TextureHandle, rect: Rect, radius: u8) {
    Image::new(t).corner_radius(radius).paint_at(u, rect)
}
fn glow(p: &Painter, c: Pos2, k: f32, color: Color32) {
    for j in (1..=10).rev() {
        p.circle_filled(c, k * j as f32, color.gamma_multiply(0.13 / j as f32 * 2.));
    }
    p.circle_filled(c, 1.6 * k, WHITE);
}
pub fn orb(p: &Painter, rect: Rect, t: f32, active: bool) {
    use std::f32::consts::TAU;
    let w = rect.width();
    let o = rect.min;
    let c = o + vec2(w * 0.78, rect.height() / 2. + 3. * (t * 0.8).sin());
    let scale = (w / 840.).min(1.);
    let p = &p.with_clip_rect(rect.shrink(2.));
    for i in 0..96 {
        let x = (i * 173 % 233) as f32 / 233.;
        let y = ((i * i * 67 + i * 23) % 991) as f32 / 991.;
        p.circle_filled(
            o + vec2(w * (0.32 + x * 0.65), 10. + y * (rect.height() - 20.)),
            0.4 + x * 0.6,
            WHITE.gamma_multiply(0.3 + 0.23 * (t * 1.5 + i as f32).sin()),
        );
    }
    for j in 0..29 {
        let f = j as f32 / 28.;
        let points = (0..108)
            .map(|i| {
                let x = i as f32 / 107.;
                o + vec2(
                    w * (0.31 + 0.683 * x),
                    99. + (x * 6.5 + 1.25 + f * 0.75 + t.sin() * 0.18).sin() * (45. + f * 26.)
                        + f * 10.
                        + 28. * (1. - x * 5.).max(0.),
                )
            })
            .collect();
        p.add(Shape::line(
            points,
            Stroke::new(0.75, rgb(0x7b94ff).gamma_multiply(0.06 + f * f * 0.19)),
        ));
    }
    for i in 0..5 {
        let f = i as f32;
        let pt = |a: f32| {
            c + vec2(
                (125. + f * 6.) * a.cos(),
                (34. + 4. * f) * a.sin() - a.cos() * (48. - f * 12.),
            ) * scale
        };
        p.add(Shape::line(
            (0..=108).map(|k| pt(k as f32 * TAU / 108.)).collect(),
            Stroke::new(0.75, rgb(0xb5b6ff).gamma_multiply(0.25)),
        ));
        glow(
            p,
            pt(t * (0.36 + 0.08 * f) + f * 2.35),
            1.55 * scale,
            rgb(0x61dfff),
        );
    }
    for i in 1..=20 {
        p.circle_filled(
            c,
            (62. + i as f32 * 1.65) * scale,
            rgb(0x784bff).gamma_multiply(0.022),
        );
    }
    let rot = t * 0.39;
    let (sn, cs) = rot.sin_cos();
    for j in 0..94 {
        let f = j as f32 / 94.;
        let a = TAU * f;
        let (sa, ca) = a.sin_cos();
        let color = mix(
            rgb(0xfc48ff),
            rgb(0x15eaff),
            (0.5 + 1.1 * (a + rot).cos()).clamp(0., 1.),
        );
        let mut points = Vec::with_capacity(69);
        for k in 0..=68 {
            let b = TAU * k as f32 / 68.;
            let (sb, cb) = b.sin_cos();
            let rad = scale
                * (58.
                    + 8. * (3. * a + 2. * b + t * 0.8).sin()
                    + 4. * (4. * b - rot).cos()
                    + if active { 3. * (t * 2.).sin() } else { 0. });
            let x = ca * cb;
            let y = sb * 0.88 + sa * cb * 0.48;
            points.push(c + vec2(cs * x - sn * y, sn * x + cs * y) * rad);
        }
        if j % 4 == 0 {
            p.add(Shape::line(
                points.clone(),
                Stroke::new(3., color.gamma_multiply(0.07)),
            ));
        }
        p.add(Shape::line(
            points,
            Stroke::new(0.78, color.gamma_multiply(0.64)),
        ));
    }
}
pub const COLOUR: [u32; 6] = [0xffa02c, 0x687cff, 0x7537d6, 0x24344f, 0xe1a000, 0xb98420];
pub fn heading(p: &Painter, o: Pos2, account: bool) {
    let col = rgb(if account { 0x009d83 } else { 0x6845fa });
    p.rect_filled(
        r(o, 0., 0., 40., 40.),
        12,
        rgb(if account { 0xdaf9f2 } else { 0xeeeaff }),
    );
    if account {
        p.rect_stroke(
            r(o, 11., 12., 18., 16.),
            3,
            Stroke::new(1.6, col),
            StrokeKind::Inside,
        );
        p.rect(
            r(o, 22., 18., 9., 6.),
            2,
            rgb(0xdaf9f2),
            Stroke::new(1.5, col),
            StrokeKind::Inside,
        );
        line(p, o + vec2(12., 16.), o + vec2(28., 16.), 1.4, col);
    } else {
        for (y, x) in [(14., 23.), (20., 16.), (26., 21.)] {
            line(p, o + vec2(11., y), o + vec2(29., y), 1.65, col);
            p.circle(o + vec2(x, y), 2., WHITE, Stroke::new(1.5, col));
        }
    }
    text(
        p,
        o + vec2(52., 20.),
        if account {
            "Hesap kontrolü"
        } else {
            "İşlem planı"
        },
        20.,
        NAVY,
        true,
    );
}
pub fn button(
    u: &mut Ui,
    id: impl std::hash::Hash,
    rect: Rect,
    label: &str,
    bg: Color32,
    fg: Color32,
    rad: u8,
) -> bool {
    let resp = u
        .interact(rect, u.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let t = u
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.14);
    let rr = rect.translate(vec2(0., -1.3 * t));
    u.painter()
        .rect_filled(rr, rad, mix(bg, rgb(0xbfbaff), 0.32 * t));
    center(u.painter(), rr.center(), label, 14., fg);
    resp.clicked()
}

pub fn candles(u: &mut Ui, rows: &[Row; 6], plan: &Plan, idx: &mut usize, len: &mut usize) {
    let Some(first) = plan.on.iter().position(|x| *x) else {
        return;
    };
    if !plan.on[*idx] {
        *idx = first
    }
    card(WHITE).show(u,|u|{
 u.set_width(u.available_width());
 u.horizontal(|u|{
 for k in 0..6{if plan.on[k]{u.selectable_value(idx,k,coins()[k]);}}
 u.with_layout(Layout::right_to_left(Align::Center),|u|{for (n,label) in [(180,"3 saat"),(60,"1 saat"),(30,"30 dk")]{u.selectable_value(len,n,label);}});
 });
 let bars=&rows[*idx].bars;
 let bars=&bars[bars.len().saturating_sub(*len)..];
 if bars.len()<2{u.label("Geçmiş yükleniyor…");return}
 let (area,resp)=u.allocate_exact_size(vec2(u.available_width(),169.),Sense::hover());
 let p=u.painter();
 let chart=area.shrink2(vec2(0.,6.));
 let x0=chart.left();let dx=(chart.width()-100.)/bars.len() as f32;
 let lo=bars.iter().map(|b|b.l).fold(f64::INFINITY,f64::min);
 let hi=bars.iter().map(|b|b.h).fold(0.,f64::max);
 let vmax=bars.iter().map(|b|b.v).fold(1e-8,f64::max);
 let y=|v:f64|chart.top()+32.+92.*((hi-v)/(hi-lo).max(1e-9))as f32;
 for val in [lo,(lo+hi)/2.,hi]{let yy=y(val);line(p,pos2(x0,yy),pos2(chart.right()-100.,yy),1.,PAPER);text(p,pos2(chart.right()-91.,yy),price(val),11.,DIM,false);}
 let mut chosen=bars.len()-1;
 if let Some(m)=resp.hover_pos(){chosen=(((m.x-x0)/dx)as usize).min(chosen);let x=x0+(chosen as f32+0.5)*dx;line(p,pos2(x,chart.top()+25.),pos2(x,chart.bottom()),1.,BLUE);}
 for(i,b)in bars.iter().enumerate(){
 let x=x0+(i as f32+0.5)*dx;
 let col=if b.c>=b.o{rgb(0x00ac94)}else{rgb(0xf06579)};
 line(p,pos2(x,y(b.h)),pos2(x,y(b.l)),1.,col);
 let h=(y(b.o)-y(b.c)).abs().max(1.);
 p.rect_filled(Rect::from_center_size(pos2(x,(y(b.o)+y(b.c))/2.),vec2(dx*0.65,h)),1,col);
 let vh=22.*(b.v/vmax)as f32;
 p.rect_filled(r(pos2(x,chart.bottom()),-dx*0.325,-vh,dx*0.65,vh),1,col.gamma_multiply(0.3));
 }
 let b=bars[chosen];text(p,chart.left_top()+vec2(0.,8.),format!("{}/TRY    {:02}.{:02} TSİ      Açılış  {}     Yüksek  {}     Düşük  {}     Kapanış  {}",coins()[*idx],(b.t/3600000+3)%24,b.t/M%60,price(b.o),price(b.h),price(b.l),price(b.c)),13.,NAVY,true);
 });
}
