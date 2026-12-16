//! The Texts app: the coach's thread. Coaching arrives here, never as a dialog.

use rune::{El, ScrollSpec, col, row, text};
use split_core::copy::REPLIES;
use split_core::{Intent, State, brand};

use super::kit::*;
use super::phone::{BACK, shell};

fn ago(now: f64, at: f64) -> String {
    let mins = ((now - at) / 60.0).max(0.0);
    match mins {
        m if m < 1.0 => "now".into(),
        m if m < 60.0 => format!("{m:.0}m"),
        m if m < 1440.0 => format!("{:.0}h", m / 60.0),
        m => format!("{:.0}d", m / 1440.0),
    }
}

pub fn page(s: &State, safe: [f32; 4]) -> El {
    let thread = s.career.texts.iter().enumerate().rev().take(30).collect::<Vec<_>>();
    let mut list = col().key("thread").w_full().gap(10.0).pb(10.0);
    for (i, t) in thread.into_iter().rev() {
        let bubble = col()
            .key(format!("text-{i}"))
            .max_w(300.0)
            .gap(4.0)
            .px(14.0)
            .py(10.0)
            .radius(18.0)
            .fill(if t.mine { Palette::TEAL() } else { Palette::CARD() })
            .border(2.0, if t.mine { Palette::TEAL() } else { Palette::LINE() })
            .child(text(t.body.clone()).font(body(15.0)).color(if t.mine { Palette::INK() } else { Palette::PAPER() }).wrap());
        let stamp = text(ago(s.now, t.at)).font(body(11.0)).color(Palette::FOG());
        let line = if t.mine { row().w_full().justify_end().items_end().gap(6.0).child(stamp).child(bubble) } else { row().w_full().items_end().gap(6.0).child(bubble).child(stamp) };
        list = list.child(line);
    }
    if s.career.texts.is_empty() {
        list = list.child(text("No messages.").font(body(15.0)).color(Palette::FOG()));
    }
    // Pre-written replies, like an in-game phone. Coach doesn't read them.
    let chips = REPLIES.iter().enumerate().fold(row().key("replies").w_full().gap(8.0).justify_end(), |r, (i, words)| {
        r.child(tap(
            text(*words).key(format!("reply-{i}")).role("button").label(format!("Reply: {words}")).font(body(14.0)).color(Palette::INK()).px(14.0).py(8.0).radius(16.0).fill(Palette::TEAL()),
            Intent::Reply(i),
        ))
    });
    let app = col()
        .child(col().w_full().gap(0.0).child(kicker(brand::TEXTS_APP, Palette::TEAL())).child(title_bar("Coach")))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: true }).child(list))
        .child(chips);
    shell(s, safe, "texts", false, app, [None, None, BACK])
}
