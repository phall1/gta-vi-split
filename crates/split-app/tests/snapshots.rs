//! Every screen state, rendered by Rune's real renderer with no window, no
//! simulator and no clicking, checked against committed baselines.
//!
//! For each scene in `split_core::scenes::SCENES` this writes
//! `tests/snapshots/<scene>.snap` holding
//!   1. the accessibility/element tree (role, label, text, rounded rect), and
//!   2. a 12×26 colour fingerprint of the rendered pixels,
//! and a full PNG to `target/scene-snapshots/<scene>.png` for eyeballing.
//!
//! The tree must match exactly; each fingerprint cell may drift by a few
//! levels (anti-aliasing), so a real visual change fails but font hinting
//! doesn't. Run `UPDATE_SNAPSHOTS=1 cargo test -p split-app --test snapshots`
//! to accept changes, then review the diff like code.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use rune::{Env, FramePixels, Runtime};
use split_app::{AppState, PHONE, view::view};

/// iPhone 17 Pro portrait insets: Dynamic Island and home indicator.
const SAFE: [f32; 4] = [62.0, 0.0, 34.0, 0.0];
const GRID: (u32, u32) = (12, 26);
const TOLERANCE: i32 = 24;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tree(rt: &Runtime<AppState>) -> String {
    let mut out = String::new();
    for e in rt.elements() {
        let visible = e.text.is_some() || e.label.is_some() || e.key.is_some();
        if !visible || e.exiting {
            continue;
        }
        let [x, y, w, h] = e.rect.map(|v| v.round() as i32);
        let _ = write!(out, "{:<8} {x:>4},{y:>4} {w:>4}x{h:<4}", e.role);
        if let Some(k) = &e.key {
            let _ = write!(out, " #{k}");
        }
        if let Some(l) = &e.label {
            let _ = write!(out, " [{l}]");
        }
        if let Some(t) = &e.text {
            let _ = write!(out, " \"{}\"", t.replace('\n', "⏎"));
        }
        out.push('\n');
    }
    out
}

fn fingerprint(w: u32, h: u32, rgba: &[u8]) -> Vec<[u8; 3]> {
    let (gw, gh) = GRID;
    let mut cells = Vec::with_capacity((gw * gh) as usize);
    for cy in 0..gh {
        for cx in 0..gw {
            let (x0, x1) = (cx * w / gw, (cx + 1) * w / gw);
            let (y0, y1) = (cy * h / gh, (cy + 1) * h / gh);
            let mut sum = [0u64; 3];
            let mut n = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = ((y * w + x) * 4) as usize;
                    for c in 0..3 {
                        sum[c] += u64::from(rgba[i + c]);
                    }
                    n += 1;
                }
            }
            let n = n.max(1);
            cells.push([(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8]);
        }
    }
    cells
}

fn encode(cells: &[[u8; 3]]) -> String {
    let mut out = String::new();
    for row in cells.chunks(GRID.0 as usize) {
        let line: Vec<String> = row.iter().map(|[r, g, b]| format!("{r:02x}{g:02x}{b:02x}")).collect();
        out.push_str(&line.join(" "));
        out.push('\n');
    }
    out
}

fn decode(text: &str) -> Vec<[u8; 3]> {
    text.split_whitespace()
        .filter_map(|hex| {
            let v = u32::from_str_radix(hex, 16).ok()?;
            Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
        })
        .collect()
}

struct Shot {
    tree: String,
    cells: Vec<[u8; 3]>,
    png: Option<Vec<u8>>,
}

fn render(scene: &str) -> Shot {
    let mut rt = Runtime::new(AppState::scene(scene), view, PHONE, Env::new(true, 1.0));
    rt.set_safe_area(SAFE);
    rt.frame(0.0);
    rt.frame(1.0);
    let pixels = rt.capture_subtree_pixels("root").expect("root renders");
    let (w, h, rgba) = pixels.to_rgba().expect("pixels");
    let png = FramePixels { width: w, height: h, scale: 1.0, rgba: Arc::from(rgba.clone()) }.to_png();
    Shot { tree: tree(&rt), cells: fingerprint(w, h, &rgba), png }
}

fn compare(scene: &str, shot: &Shot, baseline: &str) -> Result<(), String> {
    let (want_tree, want_px) = baseline.split_once("--- pixels\n").ok_or("baseline has no pixel section")?;
    let want_tree = want_tree.strip_prefix("--- tree\n").unwrap_or(want_tree);
    if want_tree != shot.tree {
        let first = want_tree.lines().zip(shot.tree.lines()).position(|(a, b)| a != b);
        return Err(format!("{scene}: element tree changed (first differing line {first:?})\n--- got\n{}", shot.tree));
    }
    let want = decode(want_px);
    if want.len() != shot.cells.len() {
        return Err(format!("{scene}: fingerprint size changed"));
    }
    let worst = want
        .iter()
        .zip(&shot.cells)
        .enumerate()
        .map(|(i, (a, b))| (i, (0..3).map(|c| (i32::from(a[c]) - i32::from(b[c])).abs()).max().unwrap_or(0)))
        .max_by_key(|(_, d)| *d)
        .unwrap_or((0, 0));
    if worst.1 > TOLERANCE {
        let (gw, _) = GRID;
        return Err(format!("{scene}: pixels changed by {} at cell ({}, {})", worst.1, worst.0 as u32 % gw, worst.0 as u32 / gw));
    }
    Ok(())
}

#[test]
fn every_screen_state_matches_its_snapshot() {
    let update = std::env::var_os("UPDATE_SNAPSHOTS").is_some();
    let dir = root().join("tests/snapshots");
    let pngs = root().join("../../target/scene-snapshots");
    let _ = std::fs::create_dir_all(&pngs);
    let _ = std::fs::create_dir_all(&dir);
    let started = Instant::now();
    let mut failures = Vec::new();
    for (scene, _) in split_core::scenes::SCENES {
        let shot = render(scene);
        if let Some(png) = &shot.png {
            let _ = std::fs::write(pngs.join(format!("{scene}.png")), png);
        }
        let path = dir.join(format!("{scene}.snap"));
        let text = format!("--- tree\n{}--- pixels\n{}", shot.tree, encode(&shot.cells));
        match std::fs::read_to_string(&path) {
            Ok(baseline) if !update => {
                if let Err(e) = compare(scene, &shot, &baseline) {
                    failures.push(e);
                }
            }
            _ => std::fs::write(&path, text).expect("write snapshot"),
        }
    }
    let n = split_core::scenes::SCENES.len();
    eprintln!("{n} screen states rendered and checked in {:.2?}", started.elapsed());
    assert!(failures.is_empty(), "{} of {n} snapshots changed:\n{}", failures.len(), failures.join("\n\n"));
}

#[test]
fn tapping_through_a_session_saves_it() {
    let mut rt = Runtime::new(AppState::scene("gym-first-launch"), view, PHONE, Env::new(true, 1.0));
    rt.set_safe_area(SAFE);
    rt.frame(0.0);
    let mut t = 0.0;
    let mut tap = |rt: &mut Runtime<AppState>, key: &str| {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} on screen"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        t += 1.0 / 60.0;
        rt.frame(t);
    };
    tap(&mut rt, "log-set");
    assert!(rt.find("rest").is_some(), "rest timer shows after a set");
    tap(&mut rt, "log-set");
    tap(&mut rt, "soft-undo");
    assert_eq!(rt.state.core.sets_done(), 1);
    tap(&mut rt, "soft-finish");
    assert!(rt.find("summary-title").is_some());
    tap(&mut rt, "soft-back");
    tap(&mut rt, "icon-gainzline");
    assert!(rt.find("thread").is_some());
    tap(&mut rt, "reply-0");
    assert!(rt.state.core.log.texts.last().is_some_and(|t| t.mine));
    let fx: Vec<_> = rt.state.recorded.iter().map(|e| format!("{e:?}")).collect();
    assert!(fx.iter().any(|e| e.starts_with("Persist")), "{fx:?}");
}

/// Done criterion 9 through the real view: a cold launch renders today's lift,
/// and ONE tap on the LOG SET button logs a prefilled set and starts the rest timer.
#[test]
fn cold_launch_to_a_logged_set_takes_one_tap() {
    let mut rt = Runtime::new(AppState::scene("gym-first-launch"), view, PHONE, Env::new(true, 1.0));
    rt.set_safe_area(SAFE);
    rt.frame(0.0);
    assert!(rt.find("lift-name").is_some(), "launch lands on today's lift");
    let mut taps = 0;
    let (x, y) = rt.find("log-set").expect("LOG SET on the launch screen");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    taps += 1;
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.core.sets_done(), 1);
    assert_eq!(rt.state.core.log.open.as_ref().unwrap().sets.len(), 1, "logged through the training log's API");
    assert!(rt.state.core.gym.as_ref().unwrap().rest.is_some() && rt.find("rest-clock").is_some(), "rest timer running and on screen");
    assert!(taps <= 2);
    println!("cold launch to a logged set: {taps} tap(s)");
}
