//! The Record app: totals and past sessions.

use rune::{El, ScrollSpec, col, row, text};
use split_core::State;

use super::kit::*;
use super::phone::{BACK, shell};

pub fn page(s: &State, safe: [f32; 4]) -> El {
    let c = &s.log;
    let h = c.history(20);
    let totals = row()
        .w_full()
        .gap(10.0)
        .child(stat("rec-sessions", "Sessions", c.sessions.len().to_string(), Palette::GOLD()))
        .child(stat("rec-sets", "Sets", h.total_sets.to_string(), Palette::PAPER()))
        .child(stat("rec-volume", "Lb moved", format!("{:.0}", h.total_volume_lb), Palette::PAPER()));
    let mut history = col().w_full().gap(8.0).key("history");
    if c.sessions.is_empty() {
        history = history.child(card().key("no-record").child(kicker("No sessions on file", Palette::FOG())).child(line("Log a set in Gym. It'll show up here.", 15.0, Palette::PAPER())));
    }
    for (i, r) in h.sessions.iter().enumerate() {
        let days = ((s.now - r.ended_at.unwrap_or(r.started_at)) / 86_400.0).floor().max(0.0);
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
                .child(col().grow(1.0).min_w(0.0).child(text(r.plan().title()).font(display(19.0)).color(Palette::PAPER()).truncate()).child(text(format!("{} sets · {:.0} lb · {:.0} min", r.sets.len(), r.volume_lb(), r.minutes())).font(body(12.0)).color(Palette::FOG())))
                .child(text(when).font(mono(13.0)).color(Palette::FOG())),
        );
    }
    let app = col()
        .child(title_bar("Record"))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(col().w_full().gap(14.0).pb(12.0).child(totals).child(kicker("Sessions", Palette::GOLD())).child(history)));
    shell(s, safe, "record", false, app, [None, None, BACK])
}
