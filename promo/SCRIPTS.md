# Promo clips: shot by shot

All three clips are in `promo/clips/`: vertical 720×1566, H.264, no audio. They're cut by `promo/build.sh` from simulator recordings that `promo/record.sh` makes with `xcrun simctl io booted recordVideo`. Those recordings are driven by `ios/UITests/PromoUITests.swift`, so a re-record is the same flow every time. The captions and end cards are drawn by Rune (`cargo run -p split-app --example art -- cards promo/cards`).

## 01 · WASTED (16 s): `promo/clips/01-wasted.mp4`

| Time | Shot | Caption |
| --- | --- | --- |
| 0.0–2.4 | Cold open mid-mission on Highway Pursuit, "Ducking the Chopper". The thumb bumps the load to 165 lb. | POV: you skip leg day in Vibe City |
| 2.4–4.0 | Rest timer overlay: "LAY LOW 2:13 · Breathe. The helicopter can't see you under the bench." | |
| 4.0–5.8 | Back on the set. Heat star lit, $990 loot. | |
| 5.8–8.2 | "BAIL ON THE JOB?" dialog. Kevin the gator will tell everyone. | the bar was heavier than my commitment |
| 8.2–11.8 | Hard cut to **WASTED**. Hospital bill: your pride. $0 paid out. Held. | |
| 11.8–14.0 | Black end card: GTA VI SPLIT · "the release can wait. your gains can't." · repo URL | |

## 02 · MISSION PASSED (23 s): `promo/clips/02-mission-passed.mp4`

| Time | Shot | Caption |
| --- | --- | --- |
| 0.0–2.2 | Health screen, "GET CLEARANCE". | my gym app has a wanted level |
| 2.2–5.0 | 2× speed: CONNECT HEALTH, the real iOS Health sheet, Turn On All, Allow. | it files the paperwork with Apple Health |
| 5.0–6.4 | "CLEARED · READING APPLE HEALTH", with earlier workouts read back. | |
| 6.4–8.2 | 2× speed: the phone flips radio stations (REP CITY RADIO, then TALK PROTEIN: "Ad: Gator Jerky, now 40% less gator"). | |
| 8.2–9.8 | Mission briefing for The Bank Job. | |
| 9.8–13.3 | 4× speed: three sets of "Pressing Charges", rest timers flickering. | |
| 13.3–17.9 | **MISSION PASSED**, RESPECT +13, +$3,315, "Logged to Apple Health ✓". | every set pays $1 per pound |
| 17.9–20.1 | Back on the phone: wanted level 0/5, "Clean record." | |
| 20.1–22.5 | End card. | |

## 03 · 23 STATES (14 s): `promo/clips/03-23-states.mp4`

| Time | Shot | Caption |
| --- | --- | --- |
| 0.0–3.0 | All 23 headless snapshot states flash at 0.13 s each: boot, phone, missions, workout, rest, bail, passed ×4, wasted, rap sheet ×2, health ×6. | |
| 3.0–6.0 | The 5×5 grid of every state. | 23 screen states. 0.45 s. no simulator. |
| 6.0–8.6 | Cut to the real simulator: MISSION PASSED. | native Rust UI. no WebView. |
| 8.6–11.0 | Black end card: "built on Rune + an Effect-style Rust core". | |

Suggested post text if Patrick ever wants it (not posted): "my gym app has a wanted level" / "G T A  V I  S P L I T" plus the repo link.
