//! The in-game phone: an original handset (bezel, rim, earpiece, maker's
//! mark) around a screen with a status bar, the HUD, a feature-phone soft-key
//! strip and in-phone notification banners. Every app is drawn inside
//! [`shell`], so the whole UI reads as one phone. Also the home screen: a
//! Today card over a 4-column grid of rounded-square icons.

use rune::{El, TextStyle, Transition, col, el, row, text};
use split_core::program::day;
use split_core::{App, Intent, State, brand};

use super::kit::*;

/// Up to three soft keys: left, centre, right.
pub type SoftKeys = [Option<(&'static str, Intent)>; 3];

/// The usual right soft key: back to the home screen.
pub const BACK: Option<(&str, Intent)> = Some(("Back", Intent::Home));

fn status_bar(s: &State) -> El {
    let bars = (0..4).fold(row().gap(2.0).items_end(), |r, i| r.child(el().size(4.0, 5.0 + i as f32 * 3.0).radius(1.0).fill(Palette::PAPER())));
    let battery = row()
        .items_center()
        .gap(1.0)
        .child(el().size(24.0, 12.0).radius(3.0).border(1.5, Palette::PAPER()).p(2.0).child(el().w_frac(0.7).h_full().radius(1.0).fill(Palette::PAPER())))
        .child(el().size(2.0, 5.0).radius(1.0).fill(Palette::PAPER()));
    row()
        .key("status-bar")
        .w_full()
        .h(30.0)
        .px(16.0)
        .items_center()
        .child(row().gap(6.0).items_center().basis0().grow(1.0).child(bars).child(text(brand::CARRIER).font(label_style(13.0)).color(Palette::PAPER())))
        .child(text(s.clock()).key("clock").font(label_style(15.0)).color(Palette::PAPER()))
        .child(row().gap(8.0).items_center().justify_end().basis0().grow(1.0).child(stars(s.wanted(), 14.0)).child(battery))
}

fn soft_keys(keys: SoftKeys) -> El {
    let tones = [Palette::TEAL(), Palette::PAPER(), Palette::CORAL()];
    let mut strip = row().key("soft-keys").w_full().h(46.0).px(10.0).items_center().fill(Palette::INK().alpha(0.55));
    for (i, k) in keys.into_iter().enumerate() {
        let cell = row().grow(1.0).basis0().h_full().px(8.0).items_center();
        let cell = match i {
            0 => cell,
            1 => cell.justify_center(),
            _ => cell.justify_end(),
        };
        strip = strip.child(match k {
            Some((label, intent)) => tap(
                cell.key(format!("soft-{}", label.to_lowercase().replace(' ', "-"))).role("button").label(label).child(text(label.to_uppercase()).font(label_style(18.0)).color(tones[i])),
                intent,
            ),
            None => cell,
        });
    }
    col().w_full().child(el().w_full().h(2.0).fill(Palette::LINE())).child(strip)
}

/// An in-phone text notification sliding down under the status bar.
fn banner(s: &State) -> Option<El> {
    let n = s.notice.as_ref()?;
    let face = row()
        .key("notice")
        .role("button")
        .label(format!("Text from {}: {}", n.from, n.body))
        .w_full()
        .items_start()
        .gap(12.0)
        .p(12.0)
        .radius(16.0)
        .fill(Palette::CARD())
        .border(2.0, Palette::TEAL())
        .shadow(8.0, 0.0, Palette::INK().alpha(0.6))
        .child(app_glyph(App::Texts, 34.0, &look(s.career.skin)))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(row().w_full().justify_between().child(kicker(format!("{} · {}", brand::TEXTS_APP, n.from), Palette::TEAL())).child(text("now").font(body(12.0)).color(Palette::FOG())))
                .child(text(n.body.clone()).font(body(14.0)).color(Palette::PAPER()).wrap()),
        );
    Some(el().absolute(0.0, 32.0).w_full().px(8.0).transition(Transition::offset(0.0, -48.0).combined(Transition::opacity())).child(tap(face, Intent::Open(App::Texts))))
}

/// The handset around an app: bezel, screen, status bar, the app, soft keys,
/// any banner. `wallpaper` paints the skin's wallpaper behind the app (the
/// home screen); apps sit on the plain screen.
pub fn shell(s: &State, safe: [f32; 4], key: &str, wallpaper: bool, app: El, keys: SoftKeys) -> El {
    let lk = look(s.career.skin);
    let [top, right, bottom, left] = safe;
    let mut screen = col().key("screen").w_full().grow(1.0).min_h(0.0).radius(30.0).clip_rounded(30.0).border(2.0, lk.rim);
    screen = if wallpaper { screen.linear_gradient(std::f32::consts::PI, lk.wallpaper) } else { screen.fill(lk.screen) };
    // Each app mounts under its own key, so opening one slides it up into the screen.
    let content = app
        .key(format!("app-{key}"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .px(16.0)
        .pt(8.0)
        .pb(10.0)
        .gap(12.0)
        .transition(Transition::offset(0.0, 40.0).combined(Transition::opacity()));
    screen = screen.child(status_bar(s)).child(content).child(soft_keys(keys));
    if let Some(b) = banner(s) {
        screen = screen.child(b);
    }
    let earpiece = row()
        .h(top.max(18.0))
        .w_full()
        .center()
        .gap(10.0)
        .child(el().size(56.0, 6.0).radius(3.0).fill(Palette::INK()))
        .child(el().size(10.0, 10.0).radius(5.0).fill(Palette::INK()).border(2.0, lk.rim.alpha(0.5)));
    let maker = row().h(bottom.max(22.0)).w_full().center().child(text(brand::HANDSET).font(label_style(12.0)).color(lk.rim));
    col().key(key).w_full().h_full().pl(left + 6.0).pr(right + 6.0).fill(lk.shell).child(earpiece).child(screen).child(maker)
}

pub fn app_name(app: App) -> &'static str {
    match app {
        App::Gym => brand::GYM_APP,
        App::Texts => brand::TEXTS_APP,
        App::Record => brand::RECORD_APP,
        App::Health => brand::HEALTH_APP,
        App::Skins => brand::SKINS_APP,
    }
}

fn app_tint(app: App) -> rune::Color {
    match app {
        App::Gym => Palette::GOLD(),
        App::Texts => Palette::TEAL(),
        App::Record => Palette::AMBER(),
        App::Health => Palette::CORAL(),
        App::Skins => Palette::MAGENTA(),
    }
}

/// An app's icon face in the current skin.
pub fn app_glyph(app: App, size: f32, lk: &Look) -> El {
    let glyph = match app {
        App::Gym => "▮━▮",
        App::Texts => "✉",
        App::Record => "☰",
        App::Health => "♥",
        App::Skins => "◐",
    };
    let tint = app_tint(app);
    let tint = if lk.wash { tint.mix(Palette::PAPER(), 0.35) } else { tint };
    let ink = if app == App::Gym || lk.wash { Palette::INK() } else { Palette::PAPER() };
    let radius = lk.icon_radius * size / 64.0;
    let mut face = el()
        .size(size, size)
        .radius(radius)
        .center()
        .fill(tint)
        .border(2.0, Palette::INK())
        .child(text(glyph).font(TextStyle::new(size * 0.42, 800.0)).color(ink));
    if lk.gloss {
        face = face.child(
            el().absolute(0.0, 0.0)
                .size(size, size * 0.48)
                .radius(radius)
                .linear_gradient(std::f32::consts::PI, [(0.0, Palette::PAPER().alpha(0.45)), (1.0, Palette::PAPER().alpha(0.05))]),
        );
    }
    face
}

fn app_icon(s: &State, app: App, lk: &Look) -> El {
    let badge = if app == App::Texts { s.career.unread } else { 0 };
    let mut icon = el().size(68.0, 68.0).center().child(app_glyph(app, 60.0, lk));
    if s.focus == app {
        icon = icon.radius(lk.icon_radius + 4.0).border(3.5, Palette::GOLD()).scale(1.06);
    }
    if badge > 0 {
        icon = icon.child(
            el().key("unread-dot")
                .absolute(50.0, -6.0)
                .size(22.0, 22.0)
                .radius(11.0)
                .center()
                .fill(Palette::MAGENTA())
                .border(2.0, Palette::INK())
                .child(text(badge.min(99).to_string()).font(label_style(13.0)).color(Palette::PAPER())),
        );
    }
    let name = app_name(app);
    let label = if badge > 0 { format!("{name}, {badge} unread") } else { name.to_string() };
    let face = col()
        .key(format!("icon-{}", name.to_lowercase()))
        .role("button")
        .label(label)
        .items_center()
        .gap(6.0)
        .grow(1.0)
        .basis0()
        .child(icon)
        .child(text(name).font(label_style(14.0)).color(Palette::PAPER()).truncate());
    tap(face, Intent::Open(app))
}

/// The Today card: next session, sets left, sessions this week.
fn today_card(s: &State) -> El {
    let (d, progress) = match &s.session {
        Some(w) if !w.log.is_empty() => (w.plan(), format!("{} of {} sets done", w.sets_done(), w.plan().total_sets())),
        Some(w) => (w.plan(), format!("{} sets · about {} min", w.plan().total_sets(), w.plan().eta_minutes())),
        None => (day(s.career.next_day), "Up next".to_string()),
    };
    let lifts = d.exercises.iter().map(|e| e.lift).collect::<Vec<_>>().join(" · ");
    let week = s.career.sessions_this_week(s.now);
    let face = col()
        .key("today")
        .role("button")
        .label(format!("Today: {}", d.title()))
        .w_full()
        .p(16.0)
        .gap(6.0)
        .radius(18.0)
        .fill(Palette::NIGHT().alpha(0.72))
        .border(2.0, Palette::PAPER().alpha(0.14))
        .child(row().w_full().justify_between().child(kicker("Today", Palette::GOLD())).child(kicker(format!("This week: {week}"), Palette::FOG())))
        .child(shout(d.title().to_uppercase(), 30.0, Palette::PAPER()))
        .child(text(lifts).font(body(14.0)).color(Palette::PAPER()).wrap())
        .child(text(progress).font(body(13.0)).color(Palette::FOG()));
    tap(face, Intent::Open(App::Gym))
}

pub fn home(s: &State, safe: [f32; 4]) -> El {
    let lk = look(s.career.skin);
    let mut grid = col().key("apps").w_full().gap(18.0);
    for chunk in App::ALL.chunks(4) {
        let mut r = row().w_full().gap(8.0);
        for app in chunk {
            r = r.child(app_icon(s, *app, &lk));
        }
        for _ in chunk.len()..4 {
            r = r.child(el().grow(1.0).basis0());
        }
        grid = grid.child(r);
    }
    let chip = row().w_full().center().child(
        text(app_name(s.focus).to_uppercase()).key("focus-chip").font(label_style(15.0)).color(Palette::PAPER()).px(14.0).py(5.0).radius(14.0).fill(Palette::INK().alpha(0.8)),
    );
    let app = col()
        .child(col().w_full().items_center().gap(2.0).pt(6.0).child(shout(brand::APP_NAME.to_uppercase(), 34.0, Palette::GOLD())).child(text(brand::TAGLINE).font(body(14.0)).color(Palette::PAPER())))
        .child(today_card(s))
        .child(el().grow(1.0))
        .child(grid)
        .child(chip)
        .child(text(brand::DISCLAIMER).font(body(11.0)).color(Palette::PAPER().alpha(0.7)).wrap());
    shell(s, safe, "home", true, app, [None, Some(("Open", Intent::Open(s.focus))), None])
}
