//! The Vibe City look: sunset gradients, neon, heavy condensed italics with
//! a hard outline. Original styling; no third-party fonts or artwork. Display
//! type uses the system's Avenir Next Condensed (on every iPhone and Mac),
//! falling back to Inter.

use rune::{Color, El, Family, TextStyle, Tx, col, el, row, text};
use split_core::Intent;

use crate::AppState;

/// `#rrggbb` (sRGB) to Rune's linear colour.
pub fn c(hex: &str) -> Color {
    let h = hex.trim_start_matches('#');
    let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_or(1.0, |v| f32::from(v) / 255.0);
    let lin = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    Color { r: lin(ch(0)), g: lin(ch(2)), b: lin(ch(4)), a: 1.0 }
}

pub struct Palette;

#[allow(non_snake_case)]
impl Palette {
    pub fn NIGHT() -> Color { c("#120821") }
    pub fn DUSK() -> Color { c("#2a0f45") }
    pub fn MAGENTA() -> Color { c("#ff2e88") }
    pub fn SUNSET() -> Color { c("#ff8a3d") }
    pub fn GOLD() -> Color { c("#ffd23f") }
    pub fn CYAN() -> Color { c("#19e3ff") }
    pub fn CASH() -> Color { c("#5dff8f") }
    pub fn BLOOD() -> Color { c("#e0182d") }
    pub fn INK() -> Color { c("#05030a") }
    pub fn PAPER() -> Color { c("#fff6ea") }
    pub fn FOG() -> Color { c("#c9b8e6") }
    pub fn CARD() -> Color { c("#1d0d33") }
    pub fn LINE() -> Color { c("#4a2a73") }
}

pub const DISPLAY: Family = Family::Named("Avenir Next Condensed, Inter");

pub fn display(size: f32) -> TextStyle {
    TextStyle::new(size, 900.0).family(DISPLAY).italic().lh(size * 1.02)
}

pub fn label_style(size: f32) -> TextStyle {
    TextStyle::new(size, 700.0).family(DISPLAY).tracking(size * 0.06)
}

pub fn body(size: f32) -> TextStyle {
    TextStyle::new(size, 500.0).lh(size * 1.35)
}

pub fn mono(size: f32) -> TextStyle {
    TextStyle::new(size, 700.0).family(Family::SystemMono).features("'tnum' 1")
}

/// Big outlined HUD text: the look of every headline in the app.
pub fn shout(s: impl Into<String>, size: f32, color: Color) -> El {
    text(s.into())
        .font(display(size))
        .color(color)
        .text_stroke((size / 14.0).clamp(1.5, 5.0), Palette::INK())
        .text_shadow(0.0, size / 16.0, 0.0, Palette::INK())
}

pub fn line(s: impl Into<String>, size: f32, color: Color) -> El {
    text(s.into()).font(body(size)).color(color).wrap()
}

pub fn kicker(s: impl Into<String>, color: Color) -> El {
    text(s.into().to_uppercase()).font(label_style(13.0)).color(color)
}

/// Five wanted stars, `lit` of them on.
pub fn stars(lit: u8, size: f32) -> El {
    let mut r = row().gap(size * 0.12).key("stars").label(format!("Wanted level {lit} of 5")).role("img");
    for i in 0..5u8 {
        let on = i < lit;
        let star = text("★")
            .font(TextStyle::new(size, 900.0))
            .color(if on { Palette::PAPER() } else { Palette::PAPER().alpha(0.18) })
            .text_stroke(if on { 2.0 } else { 0.0 }, Palette::INK());
        r = r.child(star);
    }
    r
}

pub fn money(amount: u64) -> String {
    let digits = amount.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("${out}")
}

/// A tap target that sends an intent through the adapter.
pub fn tap(el: El, intent: Intent) -> El {
    el.on_press_tx(move |s: &mut AppState, tx: &mut Tx| s.send(tx, intent.clone()))
        .press_scale(0.96)
        .focusable(true)
}

/// The primary action: a fat neon slab.
pub fn big_button(key: &str, label: &str, intent: Intent) -> El {
    let face = el()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .min_h(64.0)
        .radius(18.0)
        .center()
        .linear_gradient(std::f32::consts::FRAC_PI_2, [(0.0, Palette::MAGENTA()), (1.0, Palette::SUNSET())])
        .border(3.0, Palette::INK())
        .shadow(6.0, 0.0, Palette::INK())
        .child(shout(label, 26.0, Palette::PAPER()));
    tap(face, intent)
}

pub fn ghost_button(key: &str, label: &str, intent: Intent) -> El {
    let face = el()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .min_h(52.0)
        .radius(16.0)
        .center()
        .fill(Palette::CARD())
        .border(2.0, Palette::LINE())
        .child(text(label.to_uppercase()).font(label_style(16.0)).color(Palette::FOG()));
    tap(face, intent)
}

pub fn card() -> El {
    col().w_full().p(16.0).gap(8.0).radius(20.0).fill(Palette::CARD()).border(2.0, Palette::LINE())
}

/// A top bar with a back chevron to the phone.
pub fn top_bar(title: &str, back: Intent) -> El {
    let chevron = tap(
        el().key("back").role("button").label("Back").size(44.0, 44.0).radius(22.0).center().fill(Palette::CARD()).border(2.0, Palette::LINE()).child(
            text("‹").font(TextStyle::new(30.0, 800.0)).color(Palette::PAPER()),
        ),
        back,
    );
    row().w_full().items_center().gap(12.0).child(chevron).child(shout(title, 30.0, Palette::PAPER()).grow(1.0).truncate())
}

/// A full screen with safe-area padding over a background.
pub fn screen(safe: [f32; 4], key: &str, bg: El) -> El {
    let [top, right, bottom, left] = safe;
    bg.key(key).w_full().h_full().pt(top + 8.0).pr(right + 18.0).pb(bottom + 12.0).pl(left + 18.0).gap(14.0)
}

pub fn sunset_bg() -> El {
    col().linear_gradient(
        std::f32::consts::PI,
        [(0.0, c("#1a0833")), (0.45, c("#4b1060")), (0.75, c("#b8336a")), (1.0, c("#ff8a3d"))],
    )
}

pub fn night_bg() -> El {
    col().linear_gradient(std::f32::consts::PI, [(0.0, Palette::NIGHT()), (1.0, Palette::DUSK())])
}

/// Label/value pair for stat grids.
pub fn stat(key: &str, label: &str, value: String, color: Color) -> El {
    col()
        .key(key)
        .grow(1.0)
        .basis0()
        .p(12.0)
        .gap(2.0)
        .radius(16.0)
        .fill(Palette::NIGHT().alpha(0.55))
        .border(2.0, Palette::LINE())
        .child(kicker(label, Palette::FOG()))
        .child(shout(value, 26.0, color).truncate())
}

pub trait Ext {
    fn basis0(self) -> Self;
    fn p(self, v: f32) -> Self;
}

impl Ext for El {
    fn basis0(self) -> Self {
        self.min_w(0.0)
    }
    fn p(self, v: f32) -> Self {
        self.px(v).py(v)
    }
}
