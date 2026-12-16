//! The Record app: totals and past sessions.

use rune::{El, ScrollSpec, col, row, text};
use split_core::program::day;
use split_core::State;

use super::kit::*;
use super::phone::{BACK, shell};

pub fn page(s: &State, safe: [f32; 4]) -> El {
    let c = &s.career;
    let totals = row()
        .w_full()
        .gap(10.0)
        .child(stat("rec-sessions", "Sessions", c.runs.len().to_string(), Palette::GOLD()))
        .child(stat("rec-sets", "Sets", c.total_sets().to_string(), Palette::PAPER()))
        .child(stat("rec-volume", "Lb moved", format!("{:.0}", c.total_volume()), Palette::PAPER()));
    let mut history = col().w_full().gap(8.0).key("history");
    if c.runs.is_empty() {
        history = history.child(card().key("no-record").child(kicker("No sessions on file", Palette::FOG())).child(line("Log a set in Gym. It'll show up here.", 15.0, Palette::PAPER())));
    }
    for (i, r) in c.runs.iter().enumerate().rev().take(20) {
        let days = ((s.now - r.ended_at) / 86_400.0).floor().max(0.0);
        let when = if days < 1.0 { "today".to_string() } else { format!("{days:.0}d ago") };
        history = history.child(
            row()
                .key(format!("run-{i}"))
                .w_full()
                .items_center()
                .gap(10.0)
                .p(12.0)
                .radius(14.0)
                .fill(Palette::CARD())
                .child(col().grow(1.0).min_w(0.0).child(text(day(r.day).title()).font(display(19.0)).color(Palette::PAPER()).truncate()).child(text(format!("{} sets · {:.0} lb · {:.0} min", r.sets, r.volume_lb, r.minutes())).font(body(12.0)).color(Palette::FOG())))
                .child(text(when).font(mono(13.0)).color(Palette::FOG())),
        );
    }
    let app = col()
        .child(title_bar("Record"))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(col().w_full().gap(14.0).pb(12.0).child(totals).child(kicker("Sessions", Palette::GOLD())).child(history)));
    shell(s, safe, "record", false, app, [None, None, BACK])
}
