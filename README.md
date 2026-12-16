# GTA VI Split

A gym app for iPhone that lives on a character's in-game phone. The screen is an original handset: bezel, status bar with a clock and wanted stars, soft keys, an app grid. Its workout app, **Splitster**, opens on today's lift; one tap on LOG SET logs a set with weight and reps prefilled from last time and starts the rest timer. Your coach texts you in **Gainzline**. Finished sessions are saved to Apple Health as strength workouts.

The default split is six lifts on three pieces of gear: squat, bench press, deadlift, pull-up, kettlebell swing and barbell row, with a barbell, a kettlebell and a pull-up bar. Lifts and equipment are data ([`program.rs`](crates/split-core/src/program.rs)), so more can be added without touching anything else.

The app doubles as a demo of [phux](https://github.com/no-phux/phux)'s stack: the [Rune](https://github.com/anomalyco/rune) native UI framework behind a thin Effect-style adapter. There are no accounts, backend, analytics or third-party SaaS.

> **Unaffiliated parody.** Not made, endorsed or noticed by any game studio. All art, copy, place names and characters are original. No third-party game logos, fonts, screenshots, music or footage are used. The name and tagline live in one file, [`crates/split-core/src/brand.rs`](crates/split-core/src/brand.rs), so they can be swapped in one line.

<p align="center">
  <img src="docs/screenshots/01-gym.png" width="19%" alt="Cold launch: Splitster open on Day 1, bench press 135 × 5, LOG SET">
  <img src="docs/screenshots/02-rest.png" width="19%" alt="One tap later: set logged, rest timer running">
  <img src="docs/screenshots/03-denied.png" width="19%" alt="Health not connected: the gym app keeps working">
  <img src="docs/screenshots/04-logged.png" width="19%" alt="Session logged, with a Gainzline text from the coach">
  <img src="docs/screenshots/05-health-sheet.png" width="19%" alt="The system Health permission sheet: write workouts and active energy">
</p>
<sub>All five are real iPhone 17 Pro simulator (iOS 26.2) captures, taken while the XCUITest suite drove the app. Every other screen (home grid, Gainzline thread, skins, Health read-back) is in the App Store set in <a href="appstore/screenshots/6.9-inch">appstore/screenshots/6.9-inch</a>, rendered by Rune headlessly.</sub>

## The split

| Day | Lifts (sets × reps) |
| --- | --- |
| 1 · Bench | Bench press 5×5, barbell row 4×8, kettlebell swing 3×15 |
| 2 · Pull | Pull-up 5×6, deadlift 3×5, barbell row 3×10 |
| 3 · Squat | Back squat 5×5, pull-up 3×8, kettlebell swing 3×15 |
| 4 · Volume | Bench press 4×10, pull-up 4×8, barbell row 4×12 |
| 5 · Hinge | Deadlift 5×3, kettlebell swing 5×15, barbell row 3×8 |
| 6 · Conditioning | Kettlebell swing 10×10, back squat 3×10, pull-up 3×8 |

Equipment: a barbell, a kettlebell and a pull-up bar.

## Logging a set: 1 tap

Measured: **1 tap from cold launch to a logged set, with the rest timer running.** The phone opens on today's lift with weight and reps prefilled from last time (per day and lift), so the first tap is LOG SET. Tapping LOG SET during a rest ends the rest and logs the next set. There are no onboarding screens and no confirmation dialogs; Undo and Finish are soft keys, and the day picker is on the same screen. Three tests check it:

- `cold_launch_to_a_logged_set_is_one_tap` (core, intent replay),
- `cold_launch_to_a_logged_set_takes_one_tap` (the real Rune view, headless, taps the LOG SET button by its key),
- `testColdLaunchToALoggedSetIsOneTap` (XCUITest on the simulator from a fresh install; prints `TAPS FROM COLD LAUNCH TO A LOGGED SET: 1`).

## The phone

- **Home:** a Today card (next session, sets, sessions this week) over a 4-column grid of rounded-square icons: Splitster, Gainzline, Record, Health, Skins. The selected app gets a thick yellow ring and its name in a chip; Gainzline shows an unread dot.
- **Status bar and HUD:** carrier (VIBE CELL), signal, the phone's clock as day and time, battery, and five wanted stars, one per day since your last session.
- **Soft keys:** every app has a feature-phone strip at the bottom (Undo · Finish · Back in Splitster, Back everywhere else).
- **Gainzline:** coaching arrives as short, deadpan texts, with in-phone notification banners and a double-pulse haptic. Replies are pre-written chips; the coach doesn't read them.
- **Skins:** Chrome (graphite, glossy icons), Candy Shell (coral plastic, washed icons) and Tile (flat blocks on black). Skins change the shell, wallpaper and icons, never the features.
- **Type:** Rubik, Barlow Condensed and Lilita One, bundled under the SIL Open Font License ([`crates/split-app/fonts/`](crates/split-app/fonts)).

Haptics: a light tick for steppers, a medium tap when an app opens, a heavy thump for a logged set, and a double pulse for a text. The app makes no sound. It works offline, and the only storage is one JSON file on the phone.

## Run it

Requirements: macOS with Xcode 27 (iOS 26.2 simulator runtime, iPhone 17 Pro), and Rust via rustup; the pinned toolchain and iOS targets install from `rust-toolchain.toml`. From a clean clone:

```sh
git clone https://github.com/phall1/gta-vi-split && cd gta-vi-split
cargo test --workspace                      # logic + every screen state, ~1 s after the build
xcodebuild -project ios/GTAVISplit.xcodeproj -scheme GTAVISplit \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro,OS=26.2' \
  -derivedDataPath build/DerivedData build
xcrun simctl boot 'iPhone 17 Pro' || true
xcrun simctl install booted build/DerivedData/Build/Products/Debug-iphonesimulator/GTAVISplit.app
xcrun simctl launch booted com.nophux.gtavisplit
open -a Simulator
```

The Xcode build runs `scripts/build-rust.sh`, which builds the Rust app as a static library for the simulator or device slice. The first build compiles Rune and takes a while; after that it's incremental. Opening `ios/GTAVISplit.xcodeproj` in Xcode and pressing Run works too.

End to end on the simulator (fresh install per scenario: the one-tap check, then the real Health sheet with a workout written and read back, then the denied path, then all five Shortcuts actions run inside the app against a fresh log; it prints `SHORTCUTS ACTIONS OK: 6/6`):

```sh
scripts/sim-e2e.sh                          # iPhone 17 Pro, iOS 26.2
```

## Snapshot tests: every screen state in under a second

```sh
cargo test -p split-app --test snapshots -- --nocapture
# 23 screen states rendered and checked in 438.86ms
```

Every screen state (first launch with the coach's first text, today's lift, rest timer, mid-session, five-star HUD with a nag text, home, home with an unread dot, the coach thread, session saved with Health saved / saving / off / failed, empty and full record, Health connect / waiting / denied / unavailable / empty / full, the Candy Shell and Tile skins, the Skins app) is a named scene in [`split-core/src/scenes.rs`](crates/split-core/src/scenes.rs). Scenes are built by replaying intents through the real `update`, not by poking fields, so every scene is a state the app can reach.

The test renders each scene with Rune's real renderer at iPhone 17 Pro size with the Dynamic Island safe area, without a window or a simulator, and compares it with `crates/split-app/tests/snapshots/<scene>.snap`:

1. the element/accessibility tree (role, label, text, rounded rect) must match exactly, and
2. a 12×26 colour fingerprint of the pixels must match within a small tolerance (so anti-aliasing doesn't flake, but a colour or layout change fails).

Full PNGs land in `target/scene-snapshots/` for review. Accept a change with `UPDATE_SNAPSHOTS=1 cargo test -p split-app --test snapshots` and review the diff like code. The core's logic tests run in microseconds. Render any scene by hand:

```sh
cargo run -p split-app -- --list-scenes
cargo run -p split-app -- --scene gym-rest --snap gym-rest.png --scale 3
```

## Agent access: the training log

The phone UI is one client of a typed, versioned training log in pure Rust ([`crates/split-core/src/log.rs`](crates/split-core/src/log.rs)). One API serves every client: the phone on each tap, the `split` CLI on a Mac, and iOS Shortcuts on the phone. There is no backend, no account and no network.

**The file.** `split.json` is plain JSON with `"version": 2`. Its JSON Schema is published at [`schema/split.schema.json`](schema/split.schema.json); a test regenerates it from the Rust types and fails if they drift. It holds:

- `next_day`: the day number (1-6) the split expects next.
- `open`: the session in progress, or null.
- `sessions`: finished sessions, oldest first. Each has `day`, `started_at`, `ended_at`, `energy_kcal`, `health` (`off`, `pending`, `saved` or `failed`: where it stands with Apple Health), and `sets`.
- Each set is `{at, lift, load, reps}`. Lift ids come from the program: `squat`, `bench`, `deadlift`, `pullup`, `swing`, `row`. Loads are pounds; 0 is bodyweight.
- `texts`, `unread`, `skin`: the phone's own state.

Times are unix seconds. Everything else is derived, not stored: the program (`program.rs`), the prefill (last time on that day and lift), the rest (the set's time plus the lift's prescribed rest) and PRs (best estimated 1RM per lift). Version 1 saves (`career.json`) are migrated on load: last weights and reps, texts and session dates carry over. v1 kept no per-set records, so old sessions come over without their sets. A file from a newer version is refused, never rewritten.

**On a Mac, or any agent with a shell: the `split` CLI.**

```sh
cargo install --path crates/split-core     # or: cargo run -q -p split-core --bin split -- today
split today                                # today's plan and the next set, prefilled
split log-set                              # log the next set as prefilled; starts the rest
split log-set --load 140 --reps 4          # or with today's numbers
split undo | split finish | split pick-day 3
split history --limit 5                    # sessions (newest first), open session, PRs, totals
split export > split.json                  # the whole log
split import split.json                    # replace it (validated, migrated; the old file is kept as .bak)
split schema                               # the JSON Schema
```

Every command prints JSON. Errors print `{"error": "day_locked", "message": "…"}` and exit 1. The file is `--file PATH`, else `$GVS_DATA_DIR/split.json`, else `~/.gta-vi-split/split.json`.

**On the phone: Shortcuts.** Five App Intents: Get Today's Lift, Log a Set (optional weight and reps), Get Training History, Export Training Log (a `split.json` file) and Import Training Log. Siri phrases are registered for the first three. They send the same requests, as JSON, through one C function (`gvs_agent`) into the same `TrainingLog::handle`. If the app is open, it reloads on its next frame. Export on the phone and import on the Mac (or the other way round) to move the log between them.

**Tested.** `crates/split-core/tests/agent_cli.rs` runs the real `split` binary against a fresh file:

1. It reads today (Day 1 · Bench, 135 × 5) and logs a set (the rest ends 150 s later).
2. It logs another set at 140 × 4 and sees the next set prefilled at 140.
3. It's refused a day switch mid-session (`day_locked`), finishes, and reads history (2 sets, a bench PR).
4. It checks the file parses as a v2 log, and round-trips it through export and import.

The UI isn't involved at all. `the_log_api_runs_a_session_without_the_ui` checks the same flow against the library, and `the_phone_opens_on_a_session_an_agent_started` checks that the phone picks up an agent's open session, rest timer included. `the_agent_door_logs_a_set_in_the_apps_file` covers the Shortcuts path in Rust, and `scripts/sim-e2e.sh` runs each Shortcuts action's code on the simulator (a Debug-only `-GVSIntentSmoke` launch flag; the Shortcuts app's own launcher isn't driven).

## How this uses Rune + Effect UI (and where it doesn't)

The design follows the approach [@makisuo described](https://x.com/makisuo/status/2132451063848689931): put the UI behind a thin Effect adapter, make every app state a named value, and render all of them headlessly in seconds. The phux swarm chose native Rust: **state → intent → effects**, fake-host snapshots, no WebView, and no simulator for logic tests.

```
 tap (Rune) ─┐                                    ┌─► Haptic ──► Rune Tx::haptic ──► UIKit feedback generators
             ├─► Intent ─► split_core::update ─► Effect ─► Persist ──► split.json (split_core::store)
 HostEvent ──┘   (pure)      (&mut State)          └─► RequestHealthAccess / ReadHealth / SaveWorkout / OpenSettings
 (Swift)                          │                         └──► host queue ──► Swift HealthKit shim ──► HostEvent
                                  ▼
                     view(&State) -> El  (Rune, pure)

 split CLI / Shortcuts ─► Request ─► TrainingLog::handle ─► split.json   (update() calls the same TrainingLog methods)
```

- **`crates/split-core`**: the app's core. The training log and its API (`log.rs`), the program, then the phone's `State`, `Intent`, `Effect` and `update()`, the copy and the scenes. `update()` changes training data only through the log's API. There is no clock (time arrives as `Intent::Tick`), no UI and no platform; the only I/O is the 40-line file adapter `store.rs` and the `split` CLI binary. 20 unit tests plus the CLI test.
- **`crates/split-app`**: the adapter and the view. `view(&AppState, &mut Cx) -> El` is a pure Rune function; every handler sends an `Intent` through `AppState::send`, which runs `update` and interprets the effects. With `Host::Fake` (tests, `--scene`, art) effects are recorded and the clock is frozen; with `Host::Native` (iOS) haptics go to Rune, the training log goes to disk and HealthKit work goes to Swift. It builds as a `staticlib` for iOS and a binary for headless macOS rendering.
- **`ios/`**: the native host shim. `AppDelegate.swift` hosts the `RuneView` (`rune::ios::view_app`: a `CAMetalLayer` view paced by `CADisplayLink`). `RustBridge.swift` drains effects when Rust rings a doorbell and posts `HostEvent` JSON back, waking Rune with `rune_ios_view_wake`. `HealthBridge.swift` is the only HealthKit code, and `AgentIntents.swift` holds the Shortcuts actions. The ABI is five functions in [`ios/Config/Bridge.h`](ios/Config/Bridge.h).
- **Artwork** (icon, launch mark, App Store screenshots, promo captions) is drawn by Rune too: `cargo run -p split-app --example art`.
- **UI tests**: Rune exposes its AccessKit tree to UIKit accessibility, so XCUITest finds and taps Rune-drawn buttons by label, the same way VoiceOver does.

### Gaps we hit, plainly

- **HealthKit:** Rune has no HealthKit (it's a UI framework), so a thin Swift shim performs those effects. That's the whole reason Swift is here.
- **Opening Settings:** Rune's `Tx::open_url` only allows `http`, `https` and `mailto`, so `app-settings:` goes through the Swift host as an `OpenSettings` effect.
- **App lifecycle:** Rune's embed API gives us a view, not a scene delegate, so the 40-line `AppDelegate.swift` owns the `UIWindowScene` and pause/resume.
- **Bundle name:** the iOS display name can't read a Rust constant, so a build phase (`scripts/brand-plist.sh`) copies `APP_NAME` from `brand.rs` into the built Info.plist.
- **Fonts:** the three OFL faces are compiled into the binary and registered with `rune::text::add_font` before the first frame.
- **Clock:** the core has no clock and Rust std has no time zones, so the Swift host posts the UTC offset as a `Clock` host event for the in-phone status bar.
- **Pixel baselines:** headless renders use the Mac's text stack, so the colour fingerprint tolerates anti-aliasing differences; the element tree is the exact contract. Simulator screenshots in this README are real UIKit captures.
- **Health from Shortcuts:** a session finished by a Shortcut or the CLI isn't written to Apple Health (its `health` stays `off`); HealthKit writes happen in the app's UI flow.
- **Not Rune's fault:** HealthKit read authorization is invisible by design, so "denied" is inferred from workout *write* permission.

## Promo clips

Three vertical clips in [`promo/clips/`](promo/clips), cut from real simulator recordings in the style of Anomaly's launch videos: they open mid-action, the app's own copy carries the jokes, the cuts are abrupt, and each ends on a plain black card. See [`promo/STYLE-NOTES.md`](promo/STYLE-NOTES.md) for the research and [`promo/SCRIPTS.md`](promo/SCRIPTS.md) for shot lists. Rebuild them with `promo/record.sh && promo/build.sh`. None of them has been posted anywhere.

## Layout

```
crates/split-core/   training log + API (log.rs), file store, `split` CLI, program, state/intents/effects, copy, scenes
schema/              split.schema.json, the save file's published JSON Schema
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
