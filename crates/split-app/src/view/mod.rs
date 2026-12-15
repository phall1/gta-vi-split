//! `view(&State) -> El`: pure rendering. No handler here mutates state
//! directly; every tap is an `Intent` sent through `AppState::send`.

pub mod kit;
mod phone;
mod health;
mod mission;
mod outcome;

use rune::{Cx, El};
use split_core::Screen;

use crate::AppState;

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let safe = cx.safe_area();
    let st = &s.core;
    let page = match st.screen {
        Screen::Boot => phone::boot(st, safe),
        Screen::Phone => phone::home(st, safe),
        Screen::Missions => mission::list(st, safe),
        Screen::Briefing => mission::briefing(st, safe),
        Screen::Workout => mission::workout(st, safe),
        Screen::Passed => outcome::passed(st, safe),
        Screen::Wasted => outcome::wasted(st, safe),
        Screen::RapSheet => outcome::rap_sheet(st, safe),
        Screen::Health => health::page(st, safe),
    };
    rune::col().key("root").w_full().h_full().fill(kit::Palette::INK()).child(page)
}
