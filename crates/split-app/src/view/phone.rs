//! Boot (loading screen) and the in-game phone (the hub).

use rune::{El, ScrollSpec, col, el, row, text};
use split_core::copy::{LOADING_TIPS, STATIONS, WANTED_LINES};
use split_core::{Intent, State, brand, program};

use super::kit::*;

pub fn boot(s: &State, safe: [f32; 4]) -> El {
    let logo = col()
        .items_center()
        .gap(0.0)
        .child(shout("GRAND THEFT", 44.0, Palette::PAPER()))
        .child(shout("ABS", 120.0, Palette::GOLD()).key("logo-abs"))
        .child(shout("VI SPLIT", 54.0, Palette::MAGENTA()).key("logo-six"));
    let sun = el().size(260.0, 260.0).radius(130.0).linear_gradient(
        std::f32::consts::PI,
        [(0.0, Palette::GOLD()), (0.6, Palette::SUNSET()), (1.0, Palette::MAGENTA())],
    );
    let tip = col()
        .key("tip")
        .w_full()
        .p(14.0)
        .gap(6.0)
        .radius(14.0)
        .fill(Palette::INK().alpha(0.72))
        .child(kicker("Loading Vibe City…", Palette::CYAN()))
        .child(line(LOADING_TIPS[s.tip], 15.0, Palette::PAPER()));
    let hero = el().w_full().h(330.0).center().child(sun.opacity(0.92)).child(el().absolute(0.0, 34.0).w_full().center().child(logo));
    let start = big_button("start", "PRESS START", Intent::StartGame);
    screen(safe, "boot", sunset_bg())
        .justify_between()
        .child(col().w_full().items_center().gap(6.0).pt(18.0).child(kicker(brand::TAGLINE, Palette::PAPER())))
        .child(hero)
        .child(col().w_full().gap(14.0).child(tip).child(start).child(text(brand::DISCLAIMER).font(body(11.0)).color(Palette::FOG()).wrap()))
}

fn hud(s: &State) -> El {
    let left = col()
        .gap(2.0)
        .child(kicker(brand::CITY, Palette::CYAN()))
        .child(shout(s.rank(), 22.0, Palette::PAPER()).key("rank"));
    let right = col()
        .items_end()
        .gap(4.0)
        .child(shout(money(s.career.cash), 30.0, Palette::CASH()).key("cash"))
        .child(stars(s.wanted(), 22.0));
    row().w_full().justify_between().items_start().child(left).child(right)
}

fn wanted_card(s: &State) -> El {
    let lvl = s.wanted() as usize;
    let tone = if lvl >= 4 { Palette::BLOOD() } else { Palette::GOLD() };
    card()
        .key("wanted")
        .child(kicker(format!("Wanted level · {lvl}/5"), tone))
        .child(line(WANTED_LINES[lvl], 15.0, Palette::PAPER()))
}

fn next_mission(s: &State) -> El {
    let m = program::mission(s.career.next_mission);
    let face = col()
        .key("next-mission")
        .role("button")
        .label(format!("Next mission: {}", m.title))
        .w_full()
        .p(18.0)
        .gap(6.0)
        .radius(22.0)
        .linear_gradient(std::f32::consts::FRAC_PI_2 * 1.4, [(0.0, c("#3a0f5c")), (1.0, c("#b8336a"))])
        .border(3.0, Palette::INK())
        .shadow(6.0, 0.0, Palette::INK())
        .child(kicker(format!("Next mission · {} · {} min", m.code, m.eta_minutes()), Palette::GOLD()))
        .child(shout(m.title, 36.0, Palette::PAPER()))
        .child(line(m.muscles, 14.0, Palette::FOG()));
    tap(face, Intent::Select(s.career.next_mission))
}

fn app_icon(key: &str, glyph: &str, name: &str, tint: rune::Color, intent: Intent) -> El {
    let icon = el()
        .size(64.0, 64.0)
        .radius(18.0)
        .center()
        .linear_gradient(std::f32::consts::PI, [(0.0, tint), (1.0, tint.mix(Palette::INK(), 0.45))])
        .border(2.0, Palette::INK())
        .child(text(glyph).font(rune::TextStyle::new(30.0, 800.0)).color(Palette::PAPER()));
    let face = col().key(key).role("button").label(name).items_center().gap(6.0).grow(1.0).child(icon).child(
        text(name).font(label_style(12.0)).color(Palette::PAPER()),
    );
    tap(face, intent)
}

fn radio(s: &State) -> El {
    let st = &STATIONS[s.station];
    let face = row()
        .key("radio")
        .role("button")
        .label(format!("Radio: {} {}. Tap to change station", st.name, st.freq))
        .w_full()
        .items_center()
        .gap(12.0)
        .p(14.0)
        .radius(18.0)
        .fill(Palette::INK().alpha(0.6))
        .border(2.0, Palette::LINE())
        .child(text("◉").font(rune::TextStyle::new(26.0, 800.0)).color(Palette::MAGENTA()))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(kicker(format!("{} {}", st.name, st.freq), Palette::CYAN()))
                .child(text(format!("♪ {}", st.songs[s.song])).font(body(14.0)).color(Palette::PAPER()).truncate())
                .child(text(st.tagline).font(body(12.0)).color(Palette::FOG()).truncate()),
        )
        .child(text("⏭").font(rune::TextStyle::new(20.0, 700.0)).color(Palette::FOG()));
    tap(face, Intent::NextStation)
}

pub fn home(s: &State, safe: [f32; 4]) -> El {
    let apps = row()
        .w_full()
        .justify_between()
        .child(app_icon("app-missions", "✦", "MISSIONS", Palette::MAGENTA(), Intent::OpenMissions))
        .child(app_icon("app-rap", "☰", "RAP SHEET", Palette::SUNSET(), Intent::OpenRapSheet))
        .child(app_icon("app-health", "♥", "HEALTH", Palette::BLOOD(), Intent::OpenHealth))
        .child(app_icon("app-tips", "?", "TIPS", c("#3b6cff"), Intent::NextTip));
    let tip = text(LOADING_TIPS[s.tip]).font(body(13.0)).color(Palette::FOG()).wrap().key("home-tip");
    let body_col = col()
        .w_full()
        .gap(14.0)
        .child(next_mission(s))
        .child(wanted_card(s))
        .child(radio(s))
        .child(apps)
        .child(tip)
        .child(text(format!("Days you've trained while waiting for the big release: {}", s.career.passed)).font(body(12.0)).color(Palette::FOG()).wrap());
    screen(safe, "phone", sunset_bg())
        .child(hud(s))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(body_col.pb(12.0)))
}
