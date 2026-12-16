//! The phone's look: our own palette, three skins and bundled OFL type
//! (Rubik, Barlow Condensed, Lilita One). Original styling; no third-party
//! game fonts or artwork.

use rune::{Color, El, Family, TextStyle, Tx, col, el, row, text};
use split_core::{Intent, Skin};

use crate::AppState;
use crate::fonts;

/// `#rrggbb` (sRGB) to Rune's linear colour.
pub fn c(hex: &str) -> Color {
    let h = hex.trim_start_matches('#');
    let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_or(1.0, |v| f32::from(v) / 255.0);
    let lin = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    Color { r: lin(ch(0)), g: lin(ch(2)), b: lin(ch(4)), a: 1.0 }
}

/// The palette. Original hex values, nothing sampled from any game.
pub struct Palette;

#[allow(non_snake_case)]
impl Palette {
    /// Handset body and rim.
    pub fn BEZEL() -> Color { c("#1b1c1f") }
    pub fn RIM() -> Color { c("#8e9299") }
    /// Screen base and cards.
    pub fn NIGHT() -> Color { c("#0f1115") }
    pub fn CARD() -> Color { c("#1e222a") }
    pub fn LINE() -> Color { c("#353b47") }
    pub fn CORAL() -> Color { c("#ff6b5a") }
    pub fn TEAL() -> Color { c("#19c2b0") }
    pub fn MAGENTA() -> Color { c("#e5489b") }
    pub fn AMBER() -> Color { c("#f2b33d") }
    /// The selection highlight.
    pub fn GOLD() -> Color { c("#ffd23f") }
    pub fn INK() -> Color { c("#08090b") }
    pub fn PAPER() -> Color { c("#f4f1ea") }
    pub fn FOG() -> Color { c("#a9afba") }
}

/// What a skin changes: the shell, the wallpaper, the icons. Never features.
pub struct Look {
    pub shell: Color,
    pub rim: Color,
    pub wallpaper: [(f32, Color); 3],
    pub screen: Color,
    /// Icon corner radius (Tile is square).
    pub icon_radius: f32,
    /// Glossy highlight on icons (Chrome).
    pub gloss: bool,
    /// Icons are a washed tint rather than saturated (Candy Shell).
    pub wash: bool,
}

pub fn look(skin: Skin) -> Look {
    match skin {
        Skin::Chrome => Look {
            shell: Palette::BEZEL(),
            rim: Palette::RIM(),
            wallpaper: [(0.0, c("#10202a")), (0.55, c("#1d3b45")), (1.0, c("#c8574c"))],
            screen: Palette::NIGHT(),
            icon_radius: 16.0,
            gloss: true,
            wash: false,
        },
        Skin::CandyShell => Look {
            shell: Palette::CORAL(),
            rim: c("#ffb3a8"),
            wallpaper: [(0.0, c("#4a1638")), (0.5, c("#b8406f")), (1.0, Palette::AMBER())],
            screen: c("#16121a"),
            icon_radius: 20.0,
            gloss: false,
            wash: true,
        },
        Skin::Tile => Look {
            shell: c("#050505"),
            rim: c("#2b2b2b"),
            wallpaper: [(0.0, c("#050505")), (0.5, c("#0b0c0e")), (1.0, c("#101216"))],
            screen: c("#050505"),
            icon_radius: 2.0,
            gloss: false,
            wash: false,
        },
    }
}

pub fn display(size: f32) -> TextStyle {
    TextStyle::new(size, 400.0).family(Family::Named(fonts::DISPLAY)).lh(size * 1.04)
}

pub fn label_style(size: f32) -> TextStyle {
    TextStyle::new(size, 700.0).family(Family::Named(fonts::LABEL)).tracking(size * 0.05)
}

pub fn body(size: f32) -> TextStyle {
    TextStyle::new(size, 400.0).family(Family::Named(fonts::UI)).lh(size * 1.35)
}

pub fn mono(size: f32) -> TextStyle {
    TextStyle::new(size, 700.0).family(Family::SystemMono).features("'tnum' 1")
}

/// Display type with a hard outline and drop: the HUD voice.
pub fn shout(s: impl Into<String>, size: f32, color: Color) -> El {
    text(s.into())
        .font(display(size))
        .color(color)
        .text_stroke((size / 16.0).clamp(1.0, 4.0), Palette::INK())
        .text_shadow(0.0, size / 18.0, 0.0, Palette::INK())
}

pub fn line(s: impl Into<String>, size: f32, color: Color) -> El {
    text(s.into()).font(body(size)).color(color).wrap()
}

pub fn kicker(s: impl Into<String>, color: Color) -> El {
    text(s.into().to_uppercase()).font(label_style(14.0)).color(color)
}

/// Five HUD stars, `lit` of them on.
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

/// A tap target that sends an intent through the adapter.
pub fn tap(el: El, intent: Intent) -> El {
    el.on_press_tx(move |s: &mut AppState, tx: &mut Tx| s.send(tx, intent.clone()))
        .press_scale(0.96)
        .focusable(true)
}

/// The primary action: a fat slab in the selection colour.
pub fn big_button(key: &str, label: &str, intent: Intent) -> El {
    let face = el()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .min_h(68.0)
        .radius(16.0)
        .center()
        .fill(Palette::GOLD())
        .border(3.0, Palette::INK())
        .shadow(6.0, 0.0, Palette::INK())
        .child(text(label).font(display(30.0)).color(Palette::INK()));
    tap(face, intent)
}

pub fn ghost_button(key: &str, label: &str, intent: Intent) -> El {
    let face = el()
        .key(key)
        .role("button")
        .label(label)
        .w_full()
        .min_h(48.0)
        .radius(12.0)
        .center()
        .fill(Palette::CARD())
        .border(2.0, Palette::LINE())
        .child(text(label.to_uppercase()).font(label_style(16.0)).color(Palette::PAPER()));
    tap(face, intent)
}

pub fn card() -> El {
    col().w_full().p(16.0).gap(8.0).radius(16.0).fill(Palette::CARD()).border(2.0, Palette::LINE())
}

/// An app's title row: the app's name in the HUD voice.
pub fn title_bar(title: &str) -> El {
    row().key("title").w_full().items_center().child(shout(title.to_uppercase(), 30.0, Palette::PAPER()).grow(1.0).truncate())
}

/// Label/value pair for stat grids.
pub fn stat(key: &str, label: &str, value: String, color: Color) -> El {
    col()
        .key(key)
        .grow(1.0)
        .basis0()
        .p(12.0)
        .gap(2.0)
        .radius(14.0)
        .fill(Palette::CARD())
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
