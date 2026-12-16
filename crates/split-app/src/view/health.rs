//! The Health app on the in-game phone: connect, waiting, denied,
//! unavailable, empty, and your numbers.

use rune::{El, ScrollSpec, col, row, text};
use split_core::{HealthAccess, HealthData, Intent, State};

use super::kit::*;
use super::phone::{BACK, shell};

fn explainer(title: &str, tone: rune::Color, words: &str) -> El {
    card().key("health-state").child(shout(title, 30.0, tone)).child(line(words, 15.0, Palette::PAPER()))
}

const PROMISE: &str = "Reads workouts, heart rate, resting heart rate, active energy, steps and body mass. Writes a strength workout when you finish a session. Nothing leaves this phone: no accounts, no servers, no analytics.";

fn connect() -> El {
    col()
        .w_full()
        .gap(14.0)
        .child(explainer("APPLE HEALTH", Palette::GOLD(), "Connect it and every session you finish is filed as a strength workout: time, sets, calories."))
        .child(line(PROMISE, 13.0, Palette::FOG()))
        .child(big_button("connect-health", "CONNECT HEALTH", Intent::ConnectHealth))
}

fn denied() -> El {
    col()
        .w_full()
        .gap(14.0)
        .child(explainer("NOT CONNECTED", Palette::CORAL(), "Fine. Sessions still save on this phone. Nothing goes to Health."))
        .child(line("Changed your mind? Settings › Health › Data Access & Devices › GTA VI Split.", 13.0, Palette::FOG()))
        .child(ghost_button("open-settings", "Open Settings", Intent::OpenHealthSettings))
        .child(ghost_button("retry-health", "Ask again", Intent::ConnectHealth))
}

fn metric(key: &str, label: &str, value: Option<f64>, unit: &str, digits: usize, tone: rune::Color) -> El {
    let v = value.map_or("—".to_string(), |v| format!("{v:.digits$}"));
    stat(key, label, format!("{v} {unit}").trim().to_string(), tone)
}

fn numbers(s: &State, d: &HealthData) -> El {
    let lb = d.body_mass_kg.map(|kg| kg * 2.204_62);
    let grid = col()
        .w_full()
        .gap(10.0)
        .child(row().w_full().gap(10.0).child(metric("hr", "Heart rate", d.heart_rate_bpm, "bpm", 0, Palette::MAGENTA())).child(metric("rhr", "Resting", d.resting_hr_bpm, "bpm", 0, Palette::PAPER())))
        .child(row().w_full().gap(10.0).child(metric("kcal", "Active today", d.active_kcal_today, "kcal", 0, Palette::CORAL())).child(metric("steps", "Steps", d.steps_today, "", 0, Palette::TEAL())))
        .child(row().w_full().gap(10.0).child(metric("mass", "Body mass", lb, "lb", 1, Palette::PAPER())).child(stat("ours", "From this app", d.workouts.iter().filter(|w| w.ours).count().to_string(), Palette::GOLD())));
    let mut list = col().w_full().gap(8.0).key("workouts");
    if d.workouts.is_empty() {
        list = list.child(card().key("no-workouts").child(kicker("No workouts on file", Palette::FOG())).child(line("Finish a session and it shows up here and in Apple Health.", 14.0, Palette::PAPER())));
    }
    for (i, w) in d.workouts.iter().take(8).enumerate() {
        let days = ((s.now - w.start) / 86_400.0).floor().max(0.0);
        let when = if days < 1.0 { "today".to_string() } else { format!("{days:.0}d ago") };
        list = list.child(
            row()
                .key(format!("workout-{i}"))
                .w_full()
                .items_center()
                .gap(10.0)
                .p(12.0)
                .radius(14.0)
                .fill(Palette::CARD())
                .child(text(if w.ours { "★" } else { "•" }).font(display(20.0)).color(if w.ours { Palette::GOLD() } else { Palette::FOG() }))
                .child(col().grow(1.0).min_w(0.0).child(text(w.name.clone()).font(body(14.0)).color(Palette::PAPER()).truncate()).child(text(format!("{when} · {:.0} min · {:.0} kcal", w.minutes, w.kcal)).font(body(12.0)).color(Palette::FOG()))),
        );
    }
    col().w_full().gap(14.0).child(kicker("Connected · reading Apple Health", Palette::TEAL())).child(grid).child(kicker("Recent workouts", Palette::GOLD())).child(list)
}

pub fn page(s: &State, safe: [f32; 4]) -> El {
    let body = match (s.health, &s.health_data) {
        (HealthAccess::Unknown, _) => connect(),
        (HealthAccess::Requesting, _) => explainer("WAITING ON APPLE", Palette::TEAL(), "The permission sheet is up. Take your time."),
        (HealthAccess::Denied, _) => denied(),
        (HealthAccess::Unavailable, _) => explainer("NO HEALTH APP", Palette::FOG(), "This device doesn't have Apple Health. Everything else works."),
        (HealthAccess::Authorized, None) => explainer("READING…", Palette::TEAL(), "Reading Apple Health."),
        (HealthAccess::Authorized, Some(d)) => numbers(s, d),
    };
    let app = col().child(title_bar("Health")).child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(body.pb(12.0)));
    shell(s, safe, "health", false, app, [None, None, BACK])
}
