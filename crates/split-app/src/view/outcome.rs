//! MISSION PASSED, WASTED and the rap sheet.

use rune::{El, ScrollSpec, col, el, row, text};
use split_core::copy::{PASSED_LINES, WASTED_LINES, pick};
use split_core::program::mission;
use split_core::{Intent, Run, SaveStatus, State, brand};

use super::kit::*;

fn run_stats(r: &Run) -> El {
    row()
        .w_full()
        .gap(10.0)
        .child(stat("stat-sets", "Sets", r.sets.to_string(), Palette::PAPER()))
        .child(stat("stat-volume", "Lb moved", format!("{:.0}", r.volume_lb), Palette::PAPER()))
        .child(stat("stat-time", "Minutes", format!("{:.0}", r.minutes()), Palette::PAPER()))
}

fn health_receipt(s: &State, r: &Run) -> El {
    let (tone, title, detail) = match &s.save {
        SaveStatus::Saved => (Palette::CASH(), "Logged to Apple Health ✓", format!("Strength workout · {:.0} kcal · {} sets. The evidence is on file.", r.energy_kcal, r.sets)),
        SaveStatus::Saving => (Palette::CYAN(), "Laundering to Apple Health…", "Writing your workout to HealthKit.".to_string()),
        SaveStatus::Skipped => (Palette::FOG(), "Off the books", "HealthKit is off, so this job stays between you and the crew. Connect it from the phone's Health app.".to_string()),
        SaveStatus::Failed(why) => (Palette::BLOOD(), "Health didn't take it", format!("{why} Your career is saved on this phone either way.")),
        SaveStatus::Idle => (Palette::FOG(), "", String::new()),
    };
    card().key("health-receipt").child(kicker(title, tone)).child(line(detail, 14.0, Palette::PAPER()))
}

pub fn passed(s: &State, safe: [f32; 4]) -> El {
    let Some(r) = &s.last_run else { return screen(safe, "passed", night_bg()) };
    let m = mission(r.mission);
    let banner = col()
        .w_full()
        .items_center()
        .gap(4.0)
        .py(26.0)
        .linear_gradient(std::f32::consts::PI, [(0.0, Palette::INK().alpha(0.0)), (0.5, Palette::INK().alpha(0.8)), (1.0, Palette::INK().alpha(0.0))])
        .child(shout("MISSION", 64.0, Palette::GOLD()).key("passed-title"))
        .child(shout("PASSED", 84.0, Palette::GOLD()))
        .child(shout(format!("RESPECT +{}", 10 + r.sets), 30.0, Palette::PAPER()).key("respect"))
        .child(shout(format!("+{}", money(r.cash)), 46.0, Palette::CASH()).key("payout"));
    screen(safe, "passed", sunset_bg())
        .child(col().w_full().items_center().pt(10.0).child(kicker(format!("Mission {} · {}", m.code, m.title), Palette::PAPER())))
        .child(banner)
        .child(line(pick(&PASSED_LINES, u64::from(r.sets)), 16.0, Palette::PAPER()))
        .child(run_stats(r))
        .child(health_receipt(s, r))
        .child(el().grow(1.0))
        .child(big_button("continue", "CONTINUE", Intent::Continue))
}

pub fn wasted(s: &State, safe: [f32; 4]) -> El {
    let sets = s.last_run.as_ref().map_or(0, |r| r.sets);
    let bg = col().linear_gradient(std::f32::consts::PI, [(0.0, c("#2b2b2b")), (0.6, c("#3d1418")), (1.0, c("#14080a"))]);
    screen(safe, "wasted", bg)
        .child(el().grow(1.0))
        .child(col().w_full().items_center().gap(8.0).child(shout("WASTED", 112.0, Palette::BLOOD()).key("wasted-title")).child(kicker("Hospital bill: your pride", Palette::PAPER())))
        .child(line(pick(&WASTED_LINES, u64::from(sets) + u64::from(s.career.wasted)), 18.0, Palette::PAPER()))
        .child(card().child(kicker("Paid out", Palette::FOG())).child(shout("$0", 34.0, Palette::BLOOD())).child(line(format!("{sets} sets logged before you bailed. Nothing gets written to Apple Health for a bailed job."), 14.0, Palette::FOG())))
        .child(el().grow(1.0))
        .child(big_button("respawn", "RESPAWN", Intent::Continue))
}

pub fn rap_sheet(s: &State, safe: [f32; 4]) -> El {
    let c = &s.career;
    let grid = col()
        .w_full()
        .gap(10.0)
        .child(row().w_full().gap(10.0).child(stat("rs-cash", "Cash", money(c.cash), Palette::CASH())).child(stat("rs-respect", "Respect", c.respect.to_string(), Palette::GOLD())))
        .child(row().w_full().gap(10.0).child(stat("rs-passed", "Jobs done", c.passed.to_string(), Palette::PAPER())).child(stat("rs-wasted", "Wasted", c.wasted.to_string(), Palette::BLOOD())))
        .child(row().w_full().gap(10.0).child(stat("rs-volume", "Lb moved", format!("{:.0}", c.total_volume()), Palette::PAPER())).child(stat("rs-rank", "Rank", s.rank().to_string(), Palette::CYAN())));
    let mut history = col().w_full().gap(8.0).key("history");
    if c.runs.is_empty() {
        history = history.child(
            card()
                .key("clean-record")
                .items_center()
                .child(shout("CLEAN RECORD", 34.0, Palette::PAPER()))
                .child(line("No priors. No PRs. Suspiciously well rested. Your first mission is waiting on the phone.", 15.0, Palette::FOG())),
        );
    }
    for (i, r) in c.runs.iter().enumerate().rev().take(12) {
        let m = mission(r.mission);
        let (tag, tone) = if r.passed { ("PASSED", Palette::CASH()) } else { ("WASTED", Palette::BLOOD()) };
        history = history.child(
            row()
                .key(format!("run-{i}"))
                .w_full()
                .items_center()
                .gap(10.0)
                .p(12.0)
                .radius(14.0)
                .fill(Palette::CARD())
                .child(col().grow(1.0).min_w(0.0).child(text(m.title).font(display(19.0)).color(Palette::PAPER()).truncate()).child(text(format!("{} sets · {:.0} lb · {:.0} min", r.sets, r.volume_lb, r.minutes())).font(body(12.0)).color(Palette::FOG())))
                .child(col().items_end().child(kicker(tag, tone)).child(text(if r.passed { format!("+{}", money(r.cash)) } else { "$0".into() }).font(mono(14.0)).color(tone))),
        );
    }
    screen(safe, "rap-sheet", night_bg())
        .child(top_bar("RAP SHEET", Intent::OpenPhone))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(col().w_full().gap(14.0).pb(12.0).child(grid).child(kicker("Known jobs", Palette::GOLD())).child(history).child(text(brand::DISCLAIMER).font(body(11.0)).color(Palette::FOG()).wrap())))
}
