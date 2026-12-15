# GTA VI Split

**Grand Theft Abs. Six missions. Zero chill.**

A real six-day lifting split dressed up as a crime spree, for iPhone. Every training day is a mission, every lift has a crew name ("Pressing Charges", "Lifting the Evidence"), skipping days raises your wanted level, finishing a workout is **MISSION PASSED** and bailing is **WASTED**. Passed missions are saved to Apple Health as strength workouts.

It's a meme app with a second job: showing what [phux](https://github.com/no-phux/phux)'s stack, the [Rune](https://github.com/anomalyco/rune) native UI framework behind a thin Effect-style adapter, can do. No accounts, no backend, no analytics, no third-party SaaS.

> **Unaffiliated parody.** Not made, endorsed or noticed by any game studio. All art, copy, place names and characters are original. No third-party game logos, fonts, screenshots, music or footage are used. The name and tagline live in one file, [`crates/split-core/src/brand.rs`](crates/split-core/src/brand.rs), so they can be swapped in one line.

<p align="center">
  <img src="docs/screenshots/01-boot.png" width="24%" alt="Boot screen: GRAND THEFT ABS, VI SPLIT, press start">
  <img src="docs/screenshots/02-phone.png" width="24%" alt="The in-game phone: cash, wanted stars, next mission, radio">
  <img src="docs/screenshots/03-rest.png" width="24%" alt="Rest timer: lay low">
  <img src="docs/screenshots/04-passed.png" width="24%" alt="MISSION PASSED, logged to Apple Health">
</p>
<p align="center">
  <img src="docs/screenshots/05-health-sheet.png" width="24%" alt="The system Health permission sheet">
  <img src="docs/screenshots/06-health.png" width="24%" alt="Health screen reading the saved workout back">
  <img src="docs/screenshots/07-denied.png" width="24%" alt="Health access denied: the game keeps running">
  <img src="docs/screenshots/08-wasted.png" width="24%" alt="WASTED">
</p>

<sub>All eight are real iPhone 17 Pro simulator (iOS 26.2) captures taken while the XCUITest suite drove the app.</sub>

## The split

| Mission | Day | Lifts (crew names) |
| --- | --- | --- |
| I · The Bank Job | Push | Pressing Charges (bench), Hands Up (Voluntarily) (OHP), Uphill Getaway, Dipping From the Scene, Pushing Your Luck |
| II · Rooftop Getaway | Pull | Lifting the Evidence (deadlift), Scaling the Fence (pull-up), Rowing to the Getaway Boat, Checking the Mirrors, Curling the Briefcase |
| III · Highway Pursuit | Legs | Ducking the Chopper (squat), Flooring It, Walking It Off, Kicking the Door In, Tiptoeing Past the Guards |
| IV · Yacht Party Pump | Upper | Raising the Anchor, Spreading Your Wings (Illegally), Hugging the Getaway Driver, Hammering Out the Deal, Interrogation Technique |
| V · Swamp Run | Posterior chain | Picking the Lock (Low) (RDL), Hip-Checking the Bouncer, Kicking Off the Swamp Mud, Carrying the Loot, Looking Over Your Shoulder |
| VI · Beach Patrol | Core + conditioning | Swinging the Bag, Hanging Off the Chopper, Diving for Cover, Hiding Under the Pier, Shaking the Tail |

Also: loads that carry over between sessions, a rest timer that tells you to lay low, cash ($1 per pound moved), respect and ranks from *Couch Suspect* to *Vibe City Legend*, a wanted level that rises one star per skipped day, five fake radio stations, loading-screen tips, a rap sheet, and haptics on every tap, set and outcome. Sound-free on purpose. Works offline; the only storage is one JSON file on the phone.

## Run it

Requirements: macOS with Xcode 27 (iOS 26.2 simulator runtime, iPhone 17 Pro), Rust via rustup (the pinned toolchain and iOS targets install from `rust-toolchain.toml`). From a clean clone:

```sh
git clone https://github.com/no-phux/gta-vi-split && cd gta-vi-split
cargo test --workspace                      # logic + every screen state, ~1 s after the build
xcodebuild -project ios/GTAVISplit.xcodeproj -scheme GTAVISplit \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro,OS=26.2' \
  -derivedDataPath build/DerivedData build
xcrun simctl boot 'iPhone 17 Pro' || true
xcrun simctl install booted build/DerivedData/Build/Products/Debug-iphonesimulator/GTAVISplit.app
xcrun simctl launch booted com.nophux.gtavisplit
open -a Simulator
```

The Xcode build runs `scripts/build-rust.sh`, which builds the Rust app as a static library for the simulator (or device) slice. The first build compiles Rune and takes a while; after that it's incremental. Opening `ios/GTAVISplit.xcodeproj` in Xcode and pressing Run works too.

HealthKit end-to-end (fresh install per scenario, taps the real Health sheet, writes a workout, reads it back, then checks the denied path):

```sh
scripts/sim-e2e.sh                          # iPhone 17 Pro, iOS 26.2
```

## Snapshot tests: every screen state in under a second

```sh
cargo test -p split-app --test snapshots -- --nocapture
# 23 screen states rendered and checked in 443.54ms
```

Every screen state (boot, empty phone, veteran phone, five-star wanted, mission list, briefing, first set, mid-mission, rest timer, bail dialog, mission passed with Health saved / saving / off / failed, wasted, empty and full rap sheet, Health connect / waiting / denied / unavailable / empty / full) is a named scene in [`split-core/src/scenes.rs`](crates/split-core/src/scenes.rs). Scenes are built by **replaying intents** through the real `update`, never by poking fields, so a scene can only show a state the app can actually reach.

The test renders each scene with Rune's real renderer at iPhone 17 Pro size with the Dynamic Island safe area, no window, no simulator, and compares it with `crates/split-app/tests/snapshots/<scene>.snap`:

1. the element/accessibility tree (role, label, text, rounded rect) must match exactly, and
2. a 12×26 colour fingerprint of the pixels must match within a small tolerance (so anti-aliasing doesn't flake, but a colour or layout change fails).

Full PNGs land in `target/scene-snapshots/` for review. Accept a change with `UPDATE_SNAPSHOTS=1 cargo test -p split-app --test snapshots` and review the diff like code. The core's own logic tests run in microseconds. Render any scene by hand:

```sh
cargo run -p split-app -- --list-scenes
cargo run -p split-app -- --scene wasted --snap wasted.png --scale 3
```

## How this uses Rune + Effect UI (and where it doesn't)

The design follows the approach [@makisuo described](https://x.com/makisuo/status/2132451063848689931): put the UI behind a thin Effect adapter, make every app state a named value, and render all of them headlessly in seconds. The phux swarm's decision was native Rust: **state → intent → effects**, fake-host snapshots, no WebView, and no simulator needed for logic tests.

```
 tap (Rune) ─┐                                    ┌─► Haptic ──► Rune Tx::haptic ──► UIKit feedback generators
             ├─► Intent ─► split_core::update ─► Effect ─► Persist ──► JSON file (Rust std::fs)
 HostEvent ──┘   (pure)      (&mut State)          └─► RequestHealthAccess / ReadHealth / SaveWorkout / OpenSettings
 (Swift)                          │                         └──► host queue ──► Swift HealthKit shim ──► HostEvent
                                  ▼
                     view(&State) -> El  (Rune, pure)
```

- **`crates/split-core`**: everything the app *is*. `State`, `Intent`, `Effect`, `update()`, the program, the copy, the scenes. No clock (time arrives as `Intent::Tick`), no I/O, no UI, no platform. 14 unit tests.
- **`crates/split-app`**: the adapter and the view. `view(&AppState, &mut Cx) -> El` is a pure Rune function; every handler sends an `Intent` through `AppState::send`, which runs `update` and interprets the effects. With `Host::Fake` (tests, `--scene`, art) effects are recorded and the clock is frozen; with `Host::Native` (iOS) haptics go to Rune, the career goes to disk and HealthKit work goes to Swift. Built as a `staticlib` for iOS and a binary for headless macOS rendering.
- **`ios/`**: the native host shim. `AppDelegate.swift` hosts the `RuneView` (`rune::ios::view_app`: a `CAMetalLayer` view paced by `CADisplayLink`). `RustBridge.swift` drains effects when Rust rings a doorbell and posts `HostEvent` JSON back, waking Rune with `rune_ios_view_wake`. `HealthBridge.swift` is the only HealthKit code. The ABI is four functions in [`ios/Config/Bridge.h`](ios/Config/Bridge.h).
- **Artwork** (icon, launch mark, App Store screenshots, promo captions) is drawn by Rune too: `cargo run -p split-app --example art`.
- **UI tests**: Rune exposes its AccessKit tree to UIKit accessibility, so XCUITest finds and taps Rune-drawn buttons by label, the same way VoiceOver does.

### Gaps we hit, plainly

- **HealthKit:** Rune has no HealthKit (it's a UI framework), so a thin Swift shim performs those effects. That's the whole reason Swift is here.
- **Opening Settings:** Rune's `Tx::open_url` only allows `http`, `https` and `mailto`, so `app-settings:` goes through the Swift host as an `OpenSettings` effect.
- **App lifecycle:** Rune's embed API gives us a view, not a scene delegate, so the 40-line `AppDelegate.swift` owns the `UIWindowScene` and pause/resume.
- **Bundle name:** the iOS display name can't read a Rust constant, so a build phase (`scripts/brand-plist.sh`) copies `APP_NAME` from `brand.rs` into the built Info.plist.
- **Fonts:** display type is the system's Avenir Next Condensed (on every iPhone and Mac) with Rune's text stroke and shadow; Rune falls back to its embedded Inter where it's missing.
- **Pixel baselines:** headless renders use the Mac's text stack, so the colour fingerprint tolerates anti-aliasing differences; the element tree is the exact contract. Simulator screenshots in this README are real UIKit captures.
- **Mid-workout restore:** loads and finished missions are saved after every set, but a half-finished session itself isn't restored if iOS kills the app in the background. You start that mission again.
- **Not Rune's fault:** HealthKit read authorization is invisible by design, so "denied" is inferred from workout *write* permission.

## Promo clips

Three vertical clips in [`promo/clips/`](promo/clips), cut from real simulator recordings in the style of Anomaly's launch videos: they open mid-action, the app's own copy carries the jokes, cuts are hard, and they end on a plain black card. See [`promo/STYLE-NOTES.md`](promo/STYLE-NOTES.md) for the research and [`promo/SCRIPTS.md`](promo/SCRIPTS.md) for shot lists. Rebuild them with `promo/record.sh && promo/build.sh`. None of them has been posted anywhere.

## Layout

```
crates/split-core/   state, intents, effects, program, copy, scenes (pure)
crates/split-app/    Rune view, Effect adapter, host queues, storage, snapshot tests, art tool
ios/                 Xcode project, Swift host shim (App/), XCUITests (UITests/), Info.plist + entitlements (Config/)
appstore/            metadata draft and screenshots (nothing submitted)
promo/               promo clips, shot scripts, style notes
scripts/             build-rust.sh, brand-plist.sh, sim-e2e.sh
```

## Privacy

No data collected. See [PRIVACY.md](PRIVACY.md).

## License

[MIT](LICENSE). Contributions welcome: [CONTRIBUTING.md](CONTRIBUTING.md).
