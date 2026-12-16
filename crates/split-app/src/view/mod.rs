//! `view(&State) -> El`: pure rendering. No handler here mutates state
//! directly; every tap is an `Intent` sent through `AppState::send`.

pub mod kit;
mod gym;
mod health;
mod phone;
mod record;
mod skins;
mod texts;

use rune::{Cx, El};
use split_core::Screen;

use crate::AppState;

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let safe = cx.safe_area();
    let st = &s.core;
    let page = match st.screen {
        Screen::Home => phone::home(st, safe),
        Screen::Gym => gym::gym(st, safe),
        Screen::Summary => gym::summary(st, safe),
        Screen::Texts => texts::page(st, safe),
        Screen::Record => record::page(st, safe),
        Screen::Health => health::page(st, safe),
        Screen::Skins => skins::page(st, safe),
    };
    rune::col().key("root").w_full().h_full().fill(kit::Palette::INK()).child(page)
}
