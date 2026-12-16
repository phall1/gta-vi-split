//! The Skins app: three original phone skins. They change the shell, the
//! wallpaper and the icons, never what the phone does.

use rune::{El, col, el, row, text};
use split_core::{App, Intent, Skin, State};

use super::kit::*;
use super::phone::{BACK, app_glyph, shell};

fn option(s: &State, skin: Skin) -> El {
    let lk = look(skin);
    let on = s.career.skin == skin;
    let swatch = el().size(64.0, 96.0).radius(14.0).fill(lk.shell).border(3.0, lk.rim).p(5.0).child(el().w_full().h_full().radius(9.0).linear_gradient(std::f32::consts::PI, lk.wallpaper));
    let icons = [App::Gym, App::Texts, App::Health].into_iter().fold(row().gap(6.0), |r, a| r.child(app_glyph(a, 28.0, &lk)));
    let face = row()
        .key(format!("skin-{}", skin.name().to_lowercase().replace(' ', "-")))
        .role("button")
        .label(format!("Skin: {}{}", skin.name(), if on { ", selected" } else { "" }))
        .w_full()
        .items_center()
        .gap(14.0)
        .p(12.0)
        .radius(16.0)
        .fill(Palette::CARD())
        .border(if on { 3.5 } else { 2.0 }, if on { Palette::GOLD() } else { Palette::LINE() })
        .child(swatch)
        .child(col().grow(1.0).min_w(0.0).gap(8.0).child(shout(skin.name().to_uppercase(), 24.0, Palette::PAPER())).child(icons))
        .child(text(if on { "ON" } else { "" }).font(label_style(16.0)).color(Palette::GOLD()));
    tap(face, Intent::SetSkin(skin))
}

pub fn page(s: &State, safe: [f32; 4]) -> El {
    let list = Skin::ALL.into_iter().fold(col().w_full().gap(10.0), |c, k| c.child(option(s, k)));
    let app = col().child(title_bar("Skins")).child(line("Changes the phone. Not the workout.", 15.0, Palette::FOG())).child(list);
    shell(s, safe, "skins", false, app, [None, None, BACK])
}
