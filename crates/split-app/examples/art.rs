//! Draws the app's artwork with Rune itself: the App Store icon, the launch
//! mark, and App Store screenshots of every key scene. Everything is original.
//!
//! ```sh
//! cargo run -p split-app --example art -- ios/App/Assets.xcassets appstore/screenshots
//! ```

use std::path::Path;
use std::sync::Arc;

use rune::{Cx, El, Env, FramePixels, Runtime, col, el, row, text};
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

/// A loaded barbell drawn with plain shapes, `w` wide.
fn barbell(w: f32, color: rune::Color) -> El {
    let k = w / 600.0;
    let plate = |h: f32| el().size(46.0 * k, h * k).radius(10.0 * k).fill(color);
    row()
        .items_center()
        .child(el().size(40.0 * k, 22.0 * k).radius(6.0 * k).fill(color))
        .child(plate(190.0))
        .child(el().size(8.0 * k, 1.0))
        .child(plate(150.0))
        .child(el().size(260.0 * k, 26.0 * k).fill(color))
        .child(plate(150.0))
        .child(el().size(8.0 * k, 1.0))
        .child(plate(190.0))
        .child(el().size(40.0 * k, 22.0 * k).radius(6.0 * k).fill(color))
}

/// The icon: an original handset on a coral-to-teal backdrop, its screen
/// showing a barbell and one HUD star. No game logos, emblems or lettering.
fn icon(_: &(), _: &mut Cx<()>) -> El {
    let screen = col()
        .w_full()
        .grow(1.0)
        .radius(44.0)
        .center()
        .gap(40.0)
        .linear_gradient(std::f32::consts::PI, [(0.0, c("#10202a")), (0.6, c("#1d3b45")), (1.0, Palette::CORAL())])
        .child(text("★").font(rune::TextStyle::new(150.0, 900.0)).color(Palette::GOLD()).text_stroke(10.0, Palette::INK()))
        .child(barbell(420.0, Palette::PAPER()));
    let handset = col()
        .absolute(262.0, 120.0)
        .size(500.0, 830.0)
        .radius(80.0)
        .fill(Palette::BEZEL())
        .border(14.0, Palette::RIM())
        .px(30.0)
        .pt(70.0)
        .pb(60.0)
        .rotate(-0.05)
        .child(screen);
    el().key("icon")
        .size(1024.0, 1024.0)
        .linear_gradient(std::f32::consts::FRAC_PI_4, [(0.0, Palette::CORAL()), (0.5, Palette::MAGENTA()), (1.0, Palette::TEAL())])
        .clip_rounded(0.0)
        .child(handset)
}

/// The launch mark: the barbell and star, over the launch colour.
fn launch(_: &(), _: &mut Cx<()>) -> El {
    el().key("launch").size(300.0, 300.0).center().child(
        col().items_center().gap(18.0).child(text("★").font(rune::TextStyle::new(70.0, 900.0)).color(Palette::GOLD())).child(barbell(240.0, Palette::PAPER())),
    )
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
    let scenes = ["gym-first-launch", "gym-rest", "home", "texts", "summary", "home-candy-shell", "health", "skins"];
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
    ("cap-hook-tap", "the whole gym app is one button"),
    ("cap-rest", "it starts the rest timer. that's the feature."),
    ("cap-coach", "your coach texts you. briefly."),
    ("cap-health", "it goes into Apple Health"),
    ("cap-states", "23 screen states. 0.44 s. no simulator."),
    ("cap-native", "native Rust UI on a fake phone. no WebView."),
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
    for (name, words) in [("end-rune", "built on Rune + an Effect-style Rust core"), ("end-phone", "a gym app for the phone in the game.")] {
        unsafe { std::env::set_var("GVS_CAPTION", words) };
        let mut rt = Runtime::new((), end_card, (402.0, 874.0), Env::new(true, 3.0));
        rt.frame(0.0);
        save(&mut rt, "card", &out.join(format!("{name}.png")));
    }
}

fn main() {
    split_app::fonts::register();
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
