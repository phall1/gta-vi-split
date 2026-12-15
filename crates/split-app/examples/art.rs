//! Draws the app's artwork with Rune itself: the App Store icon, the launch
//! mark, and App Store screenshots of every key scene. Everything is original.
//!
//! ```sh
//! cargo run -p split-app --example art -- ios/App/Assets.xcassets appstore/screenshots
//! ```

use std::path::Path;
use std::sync::Arc;

use rune::{Cx, El, Env, FramePixels, Runtime, col, el, text};
use split_app::view::kit::{Palette, c, display, shout};
use split_app::{AppState, view::view};

fn save<S: 'static>(rt: &mut Runtime<S>, key: &str, path: &Path) {
    let px = rt.capture_subtree_pixels(key).expect("renders");
    let (w, h, rgba) = px.to_rgba().expect("rgba");
    let png = FramePixels { width: w, height: h, scale: 1.0, rgba: Arc::from(rgba) }.to_png().expect("png");
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, png).expect("write");
    println!("{} ({w}x{h})", path.display());
}

/// The icon: a sunset disc, a fat outlined "VI", a dumbbell bar and one wanted star.
fn icon(_: &(), _: &mut Cx<()>) -> El {
    let sun = el().absolute(112.0, 150.0).size(800.0, 800.0).radius(400.0).linear_gradient(
        std::f32::consts::PI,
        [(0.0, Palette::GOLD()), (0.55, Palette::SUNSET()), (1.0, Palette::MAGENTA())],
    );
    let stripes = (0..6).fold(col().absolute(0.0, 640.0).w_full().gap(26.0), |acc, i| {
        acc.child(el().w_full().h(10.0 + i as f32 * 5.0).fill(c("#2a0f45")))
    });
    let bar = el().absolute(150.0, 742.0).size(724.0, 34.0).radius(17.0).fill(Palette::INK());
    let plate = |x: f32| el().absolute(x, 662.0).size(58.0, 194.0).radius(18.0).fill(Palette::INK()).border(8.0, Palette::PAPER());
    let six = el().absolute(0.0, 190.0).w_full().center().child(
        text("VI")
            .font(display(560.0))
            .color(Palette::PAPER())
            .text_stroke(26.0, Palette::INK())
            .text_shadow(0.0, 30.0, 0.0, Palette::INK()),
    );
    let star = el().absolute(760.0, 70.0).child(text("★").font(rune::TextStyle::new(190.0, 900.0)).color(Palette::GOLD()).text_stroke(12.0, Palette::INK()));
    el().key("icon")
        .size(1024.0, 1024.0)
        .linear_gradient(std::f32::consts::PI, [(0.0, c("#140626")), (0.6, c("#4b1060")), (1.0, c("#b8336a"))])
        .clip_rounded(0.0)
        .child(sun)
        .child(stripes)
        .child(bar)
        .child(plate(170.0))
        .child(plate(796.0))
        .child(six)
        .child(star)
}

/// The launch mark: the same "VI" with transparent surroundings, over the launch colour.
fn launch(_: &(), _: &mut Cx<()>) -> El {
    el().key("launch").size(300.0, 300.0).center().child(shout("VI", 230.0, Palette::GOLD()))
}

fn render_art(assets: &Path) {
    let mut rt = Runtime::new((), icon, (1024.0, 1024.0), Env::new(true, 1.0));
    rt.frame(0.0);
    save(&mut rt, "icon", &assets.join("AppIcon.appiconset/AppIcon-1024.png"));
    let mut rt = Runtime::new((), launch, (300.0, 300.0), Env::new(true, 3.0));
    rt.frame(0.0);
    save(&mut rt, "launch", &assets.join("LaunchMark.imageset/LaunchMark@3x.png"));
}

/// 6.9" iPhone screenshots: 440×956 pt at 3× is exactly 1320×2868 px.
fn render_store(out: &Path) {
    let scenes = ["boot", "phone", "workout", "rest", "passed", "wasted", "health", "missions"];
    for (i, scene) in scenes.iter().enumerate() {
        let mut rt = Runtime::new(AppState::scene(scene), view, (440.0, 956.0), Env::new(true, 3.0));
        rt.set_safe_area([62.0, 0.0, 34.0, 0.0]);
        rt.frame(0.0);
        rt.frame(1.0);
        save(&mut rt, "root", &out.join(format!("6.9-inch/{:02}-{scene}.png", i + 1)));
    }
}

/// Promo captions (transparent, 402 pt wide at 3x = 1206 px, the iPhone 17 Pro
/// screenshot width) and end cards (full screen, opaque).
const CAPTIONS: &[(&str, &str)] = &[
    ("cap-hook-wasted", "POV: you skip leg day in Vibe City"),
    ("cap-bail", "the bar was heavier than my commitment"),
    ("cap-hook-passed", "my gym app has a wanted level"),
    ("cap-health", "it files the paperwork with Apple Health"),
    ("cap-passed", "every set pays $1 per pound"),
    ("cap-states", "23 screen states. 0.45 s. no simulator."),
    ("cap-native", "native Rust UI. no WebView."),
];

fn caption_text() -> &'static str {
    Box::leak(std::env::var("GVS_CAPTION").unwrap_or_default().into_boxed_str())
}

fn caption(_: &(), _: &mut Cx<()>) -> El {
    el().key("cap").w(402.0).px(16.0).py(14.0).center().child(
        col().w_full().items_center().px(14.0).py(8.0).radius(12.0).fill(Palette::INK().alpha(0.88)).child(
            text(caption_text().to_uppercase()).font(display(25.0)).color(Palette::PAPER()).wrap(),
        ),
    )
}

fn end_card(_: &(), _: &mut Cx<()>) -> El {
    let sub = caption_text();
    col()
        .key("card")
        .size(402.0, 874.0)
        .center()
        .gap(14.0)
        .fill(Palette::INK())
        .child(shout("GTA VI SPLIT", 58.0, Palette::GOLD()))
        .child(text(sub).font(display(22.0)).color(Palette::PAPER()))
        .child(text("github.com/no-phux/gta-vi-split").font(rune::TextStyle::new(15.0, 600.0).mono()).color(Palette::FOG()))
        .child(text("unaffiliated parody · open source · MIT").font(rune::TextStyle::new(12.0, 500.0)).color(Palette::FOG()))
}

fn render_cards(out: &Path) {
    for (name, words) in CAPTIONS {
        // SAFETY: single-threaded example; the env var only feeds the caption view.
        unsafe { std::env::set_var("GVS_CAPTION", words) };
        let mut rt = Runtime::new((), caption, (402.0, 200.0), Env::new(true, 3.0));
        rt.frame(0.0);
        save(&mut rt, "cap", &out.join(format!("{name}.png")));
    }
    for (name, words) in [("end-rune", "built on Rune + an Effect-style Rust core"), ("end-gains", "the release can wait. your gains can't.")] {
        unsafe { std::env::set_var("GVS_CAPTION", words) };
        let mut rt = Runtime::new((), end_card, (402.0, 874.0), Env::new(true, 3.0));
        rt.frame(0.0);
        save(&mut rt, "card", &out.join(format!("{name}.png")));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("cards") {
        render_cards(Path::new(args.get(1).map_or("promo/cards", String::as_str)));
        return;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let assets = args.first().map_or("ios/App/Assets.xcassets", String::as_str);
    render_art(Path::new(assets));
    if let Some(out) = args.get(1) {
        render_store(Path::new(out));
    }
}
