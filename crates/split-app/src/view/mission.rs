//! Mission list, briefing and the workout itself (rest timer and bail dialog included).

use rune::{El, ScrollSpec, TextStyle, col, el, row, text};
use split_core::copy::{REST_LINES, pick};
use split_core::program::{MISSIONS, mission};
use split_core::{Intent, Session, State};

use super::kit::*;

pub fn list(s: &State, safe: [f32; 4]) -> El {
    let mut items = col().w_full().gap(12.0).pb(12.0);
    for (i, m) in MISSIONS.iter().enumerate() {
        let next = i == s.career.next_mission;
        let face = row()
            .key(format!("mission-{i}"))
            .role("button")
            .label(format!("Mission {}: {}", m.code, m.title))
            .w_full()
            .items_center()
            .gap(14.0)
            .p(14.0)
            .radius(18.0)
            .fill(if next { c("#3a0f5c") } else { Palette::CARD() })
            .border(if next { 3.0 } else { 2.0 }, if next { Palette::GOLD() } else { Palette::LINE() })
            .child(el().size(54.0, 54.0).radius(14.0).center().fill(Palette::INK()).child(shout(m.code, 24.0, Palette::GOLD())))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .child(shout(m.title, 24.0, Palette::PAPER()).truncate())
                    .child(text(m.muscles).font(body(13.0)).color(Palette::FOG()).truncate())
                    .child(kicker(if next { "★ Crew is waiting".to_string() } else { format!("{} sets · {} min", m.total_sets(), m.eta_minutes()) }, if next { Palette::GOLD() } else { Palette::CYAN() })),
            );
        items = items.child(tap(face, Intent::Select(i)));
    }
    screen(safe, "missions", night_bg())
        .child(top_bar("MISSIONS", Intent::OpenPhone))
        .child(line("Six days. Six jobs. One split. Pick your crime.", 15.0, Palette::FOG()))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(items))
}

pub fn briefing(s: &State, safe: [f32; 4]) -> El {
    let m = mission(s.selected);
    let mut lifts = col().w_full().gap(8.0);
    for e in m.exercises {
        let load = s.career.load_for(e);
        let load = if load > 0.0 { format!("{load:.0} lb") } else { "bodyweight".into() };
        lifts = lifts.child(
            row()
                .w_full()
                .items_center()
                .gap(10.0)
                .p(12.0)
                .radius(14.0)
                .fill(Palette::CARD())
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(text(format!("“{}”", e.alias)).font(display(19.0)).color(Palette::PAPER()).truncate())
                        .child(text(e.lift).font(body(13.0)).color(Palette::FOG()).truncate()),
                )
                .child(col().items_end().child(text(format!("{}×{}", e.sets, e.reps)).font(mono(16.0)).color(Palette::GOLD())).child(text(load).font(body(12.0)).color(Palette::FOG()))),
        );
    }
    let dossier = card()
        .key("dossier")
        .child(kicker(format!("Mission {} · {}", m.code, m.muscles), Palette::GOLD()))
        .child(line(m.briefing, 16.0, Palette::PAPER()))
        .child(kicker(format!("{} sets · about {} min · payout: $1 per lb moved", m.total_sets(), m.eta_minutes()), Palette::CYAN()));
    screen(safe, "briefing", night_bg())
        .child(top_bar(m.title, Intent::OpenMissions))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(ScrollSpec { stick_bottom: false }).child(col().w_full().gap(12.0).pb(12.0).child(dossier).child(lifts)))
        .child(big_button("start-mission", "START MISSION", Intent::StartMission))
}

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
        .min_w(0.0)
        .items_center()
        .gap(6.0)
        .p(12.0)
        .radius(20.0)
        .fill(Palette::CARD())
        .border(2.0, Palette::LINE())
        .child(kicker(label, Palette::FOG()))
        .child(shout(value, 40.0, Palette::PAPER()))
        .child(row().gap(14.0).child(btn(format!("{key}-down"), "–", format!("{label} down"), down)).child(btn(format!("{key}-up"), "+", format!("{label} up"), up)))
}

fn progress(w: &Session) -> El {
    let m = w.mission();
    let mut r = row().w_full().gap(4.0).key("progress");
    let mut n = 0u32;
    let done = w.sets_done();
    for e in m.exercises {
        for _ in 0..e.sets {
            let lit = n < done;
            r = r.child(el().grow(1.0).h(8.0).radius(4.0).fill(if lit { Palette::GOLD() } else { Palette::PAPER().alpha(0.15) }));
            n += 1;
        }
    }
    r
}

pub fn workout(s: &State, safe: [f32; 4]) -> El {
    let Some(w) = &s.session else { return screen(safe, "workout", night_bg()) };
    let ex = w.current();
    let header = row()
        .w_full()
        .justify_between()
        .items_center()
        .child(col().gap(2.0).child(kicker(format!("Mission {} · heat", w.mission().code), Palette::CYAN())).child(stars(w.heat(), 20.0)))
        .child(col().items_end().gap(2.0).child(kicker("Loot so far", Palette::FOG())).child(shout(money(w.volume().round() as u64), 26.0, Palette::CASH()).key("loot")));
    let objective = card()
        .key("objective")
        .child(kicker(format!("Objective · set {} of {}", (w.set + 1).min(ex.sets), ex.sets), Palette::GOLD()))
        .child(shout(format!("“{}”", ex.alias), 32.0, Palette::PAPER()))
        .child(line(format!("{} · target {} reps · rest {} s", ex.lift, ex.reps, ex.rest_secs), 14.0, Palette::FOG()));
    let load = if w.load > 0.0 { format!("{:.0}", w.load) } else { "BW".into() };
    let controls = row()
        .w_full()
        .gap(12.0)
        .child(stepper("load", "LB", load, Intent::LoadStep(-5.0), Intent::LoadStep(5.0)))
        .child(stepper("reps", "REPS", w.reps.to_string(), Intent::RepsStep(-1), Intent::RepsStep(1)));
    let footer = row()
        .w_full()
        .gap(10.0)
        .child(ghost_button("bail", "Bail", Intent::BailAsk).grow(1.0).basis0())
        .child(ghost_button("finish", "Finish early", Intent::FinishEarly).grow(1.0).basis0());
    let mut page = screen(safe, "workout", night_bg())
        .child(header)
        .child(progress(w))
        .child(objective)
        .child(controls)
        .child(el().grow(1.0))
        .child(big_button("complete-set", "SET DONE", Intent::CompleteSet))
        .child(footer);
    if w.rest.is_some() {
        page = page.child(rest_overlay(s, w));
    }
    if w.confirm_bail {
        page = page.child(bail_overlay());
    }
    page
}

fn overlay(key: &str) -> El {
    col().key(key).absolute(0.0, 0.0).w_full().h_full().center().px(22.0).fill(Palette::INK().alpha(0.82))
}

fn rest_overlay(s: &State, w: &Session) -> El {
    let rest = w.rest.unwrap_or(split_core::Rest { started_at: s.now, ends_at: s.now });
    let left = (rest.ends_at - s.now).max(0.0).ceil() as u64;
    let total = (rest.ends_at - rest.started_at).max(1.0);
    let frac = ((rest.ends_at - s.now) / total).clamp(0.0, 1.0) as f32;
    let next = w.current();
    let panel = col()
        .w_full()
        .items_center()
        .gap(14.0)
        .p(22.0)
        .radius(26.0)
        .fill(Palette::CARD())
        .border(3.0, Palette::CYAN())
        .child(kicker("Lay low", Palette::CYAN()))
        .child(shout(format!("{}:{:02}", left / 60, left % 60), 96.0, Palette::PAPER()).key("rest-clock"))
        .child(el().w_full().h(10.0).radius(5.0).fill(Palette::PAPER().alpha(0.12)).child(el().w_frac(frac).h_full().radius(5.0).fill(Palette::CYAN())))
        .child(line(pick(&REST_LINES, w.sets_done() as u64), 16.0, Palette::PAPER()))
        .child(kicker(format!("Up next · {} · set {}", next.alias, (w.set + 1).min(next.sets)), Palette::GOLD()))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .child(ghost_button("rest-more", "+30 s", Intent::ExtendRest).grow(1.0).basis0())
                .child(ghost_button("rest-skip", "Skip rest", Intent::SkipRest).grow(1.0).basis0()),
        );
    overlay("rest").child(panel)
}

fn bail_overlay() -> El {
    let panel = col()
        .w_full()
        .items_center()
        .gap(14.0)
        .p(22.0)
        .radius(26.0)
        .fill(Palette::CARD())
        .border(3.0, Palette::BLOOD())
        .child(shout("BAIL ON THE JOB?", 38.0, Palette::BLOOD()))
        .child(line("Your crew will remember this. The barbell will remember this. Kevin the gator will tell everyone.", 16.0, Palette::PAPER()))
        .child(big_button("bail-cancel", "STAY IN", Intent::BailCancel))
        .child(ghost_button("bail-confirm", "I'm out (WASTED)", Intent::BailConfirm));
    overlay("bail-dialog").child(panel)
}
