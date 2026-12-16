//! The Gym app: today's lift, prefilled; one tap on LOG SET logs it and
//! starts the rest timer. Also the saved-session summary.

use rune::{El, TextStyle, col, el, row, text};
use split_core::copy::{DONE_LINES, REST_LINES, pick};
use split_core::program::{DAYS, by_number};
use split_core::{Gym, Intent, SaveStatus, Session, State, brand};

use super::kit::*;
use super::phone::{BACK, SoftKeys, shell};

fn stepper(key: &str, label: &str, value: String, down: Intent, up: Intent) -> El {
    let btn = |k: String, glyph: &'static str, name: String, i: Intent| {
        tap(
            el().key(k).role("button").label(name).size(56.0, 56.0).radius(28.0).center().fill(Palette::INK()).border(2.0, Palette::LINE()).child(
                text(glyph).font(TextStyle::new(28.0, 800.0)).color(Palette::PAPER()),
            ),
            i,
        )
    };
    col()
        .key(key)
        .grow(1.0)
        .basis0()
        .items_center()
        .gap(6.0)
        .p(12.0)
        .radius(20.0)
        .fill(Palette::CARD())
        .border(2.0, Palette::LINE())
        .child(kicker(label, Palette::FOG()))
        .child(shout(value, 44.0, Palette::PAPER()))
        .child(row().gap(14.0).child(btn(format!("{key}-down"), "–", format!("{label} down"), down)).child(btn(format!("{key}-up"), "+", format!("{label} up"), up)))
}

/// Six day chips. Before the first set any day can be picked; after it the day is locked.
fn day_picker(s: &State) -> El {
    let locked = s.sets_done() > 0;
    DAYS.iter().enumerate().fold(row().key("days").w_full().gap(6.0), |r, (i, d)| {
        let on = d.number == s.plan().number;
        let chip = el()
            .key(format!("day-{i}"))
            .role("button")
            .label(format!("Day {}: {}", d.number, d.name))
            .grow(1.0)
            .basis0()
            .h(34.0)
            .radius(10.0)
            .center()
            .fill(if on { Palette::GOLD() } else { Palette::CARD() })
            .border(2.0, if on { Palette::INK() } else { Palette::LINE() })
            .child(text(d.number.to_string()).font(label_style(16.0)).color(if on { Palette::INK() } else if locked { Palette::FOG().alpha(0.4) } else { Palette::FOG() }));
        r.child(tap(chip, Intent::PickDay(i)))
    })
}

fn progress(s: &State) -> El {
    let done = s.sets_done();
    let total = s.plan().total_sets();
    (0..total).fold(row().w_full().gap(3.0).key("progress"), |r, n| {
        r.child(el().grow(1.0).h(6.0).radius(3.0).fill(if n < done { Palette::GOLD() } else { Palette::PAPER().alpha(0.15) }))
    })
}

fn clock(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// The rest timer, in place, under the lift. Logging the next set ends it.
fn rest_strip(s: &State, w: &Gym) -> Option<El> {
    let rest = w.rest?;
    let left = (rest.ends_at - s.now).max(0.0).ceil() as u64;
    let frac = ((rest.ends_at - s.now) / (rest.ends_at - rest.started_at).max(1.0)).clamp(0.0, 1.0) as f32;
    Some(
        card()
            .key("rest")
            .role("status")
            .label("Resting")
            .border(3.0, Palette::TEAL())
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(col().gap(2.0).child(kicker("Rest", Palette::TEAL())).child(text(pick(&REST_LINES, u64::from(s.sets_done()))).font(body(14.0)).color(Palette::PAPER())))
                    .child(shout(clock(left), 54.0, Palette::PAPER()).key("rest-clock")),
            )
            .child(el().w_full().h(8.0).radius(4.0).fill(Palette::PAPER().alpha(0.12)).child(el().w_frac(frac).h_full().radius(4.0).fill(Palette::TEAL())))
            .child(row().w_full().gap(10.0).child(ghost_button("rest-more", "+30 s", Intent::ExtendRest).grow(1.0).basis0()).child(ghost_button("rest-skip", "Skip rest", Intent::SkipRest).grow(1.0).basis0())),
    )
}

pub fn gym(s: &State, safe: [f32; 4]) -> El {
    let Some(w) = &s.gym else { return shell(s, safe, "gym", false, col(), [None, None, BACK]) };
    let d = s.plan();
    let ex = s.current();
    let started = s.sets_done() > 0;
    let header = col()
        .w_full()
        .gap(8.0)
        .child(row().w_full().justify_between().child(kicker(brand::GYM_APP, Palette::FOG())).child(kicker(format!("{}/{} sets", s.sets_done(), d.total_sets()), Palette::FOG())))
        .child(shout(d.title().to_uppercase(), 30.0, Palette::GOLD()).key("day-title"))
        .child(day_picker(s))
        .child(progress(s));
    let lift = col()
        .key("lift")
        .w_full()
        .gap(2.0)
        .child(kicker(format!("Set {} of {} · {}", (s.position().1 + 1).min(ex.sets), ex.sets, ex.equipment.name), Palette::TEAL()))
        .child(shout(ex.lift.to_uppercase(), 40.0, Palette::PAPER()).key("lift-name"))
        .child(text(format!("{} × {} · rest {}", ex.sets, ex.reps, clock(u64::from(ex.rest_secs)))).font(body(14.0)).color(Palette::FOG()));
    let load = if w.load > 0.0 { format!("{:.0}", w.load) } else { "BW".into() };
    let controls = row()
        .w_full()
        .gap(12.0)
        .child(stepper("load", "LB", load, Intent::LoadStep(-5.0), Intent::LoadStep(5.0)))
        .child(stepper("reps", "REPS", w.reps.to_string(), Intent::RepsStep(-1), Intent::RepsStep(1)));
    let mut app = col().child(header).child(lift).child(controls);
    match rest_strip(s, w) {
        Some(strip) => app = app.child(strip),
        None if !started => app = app.child(text(d.note).font(body(15.0)).color(Palette::FOG()).wrap().key("day-note")),
        None => {}
    }
    app = app.child(el().grow(1.0)).child(big_button("log-set", "LOG SET", Intent::LogSet));
    // Undo and Finish live on the soft keys; there are no confirmation dialogs.
    let keys: SoftKeys = if !started { [None, None, BACK] } else { [Some(("Undo", Intent::UndoSet)), Some(("Finish", Intent::Finish)), BACK] };
    shell(s, safe, "gym", false, app, keys)
}

fn health_receipt(s: &State, r: &Session) -> El {
    let (tone, title, detail) = match &s.save {
        SaveStatus::Saved => (Palette::TEAL(), "Saved to Apple Health ✓", format!("Strength workout · {:.0} kcal · {} sets.", r.energy_kcal, r.sets.len())),
        SaveStatus::Saving => (Palette::TEAL(), "Saving to Apple Health…", "Writing the workout to HealthKit.".to_string()),
        SaveStatus::Skipped => (Palette::FOG(), "Not in Apple Health", "Health isn't connected. The session is saved on this phone.".to_string()),
        SaveStatus::Failed(why) => (Palette::CORAL(), "Apple Health said no", format!("{why} The session is saved on this phone.")),
        SaveStatus::Idle => (Palette::FOG(), "", String::new()),
    };
    card().key("health-receipt").child(kicker(title, tone)).child(line(detail, 14.0, Palette::PAPER()))
}

pub fn summary(s: &State, safe: [f32; 4]) -> El {
    let Some(r) = &s.last else { return shell(s, safe, "summary", false, col(), [None, None, BACK]) };
    let next = by_number(s.log.next_day);
    let stats = row()
        .w_full()
        .gap(10.0)
        .child(stat("stat-sets", "Sets", r.sets.len().to_string(), Palette::PAPER()))
        .child(stat("stat-volume", "Lb moved", format!("{:.0}", r.volume_lb()), Palette::PAPER()))
        .child(stat("stat-time", "Minutes", format!("{:.0}", r.minutes()), Palette::PAPER()));
    let app = col()
        .child(col().w_full().gap(4.0).pt(80.0).child(kicker(r.plan().title(), Palette::GOLD())).child(shout("SESSION LOGGED", 48.0, Palette::PAPER()).key("summary-title")).child(line(pick(&DONE_LINES, r.sets.len() as u64), 16.0, Palette::FOG())))
        .child(stats)
        .child(health_receipt(s, r))
        .child(el().grow(1.0))
        .child(big_button("next-day", &format!("NEXT: {}", next.title().to_uppercase()), Intent::NextDay));
    shell(s, safe, "summary", true, app, [None, None, BACK])
}
