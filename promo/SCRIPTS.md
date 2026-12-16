# Promo clips: shot by shot

All three clips are in `promo/clips/`: vertical 720×1566, H.264, no audio. They're cut by `promo/build.sh` from screen recordings of the real app on the iPhone 17 Pro simulator, made while the XCUITest suite drove it (`promo/raw/*.mp4`; `promo/record.sh` re-records the same flows from `ios/UITests/PromoUITests.swift`). The captions and end cards are drawn by Rune (`cargo run -p split-app --example art -- cards promo/cards`).

## 01 · ONE TAP (11 s): `promo/clips/01-one-tap.mp4`

| Time | Shot | Caption |
| --- | --- | --- |
| 0.0–2.9 | Cold launch: the phone is already in Splitster on Day 1, bench press 135 × 5. The coach's first text slides in and out. | the whole gym app is one button |
| 2.9–6.4 | One tap on LOG SET. 1/12 sets, the rest card appears and counts down 2:30, 2:29… | it starts the rest timer. that's the feature. |
| 6.4–9.0 | Session logged, with Gainzline: "675 lb moved. I'm not going to make a big deal of it." | your coach texts you. briefly. |
| 9.0–11.2 | Black end card: GTA VI SPLIT · "a gym app for the phone in the game." · repo URL | |

## 02 · THE PHONE (12 s): `promo/clips/02-the-phone.mp4`

| Time | Shot | Caption |
| --- | --- | --- |
| 0.0–1.6 | The phone's home screen: Today card, app grid, Health selected. | |
| 1.6–3.2 | 2× speed: the launch mark, Health, CONNECT HEALTH. | it goes into apple health |
| 4.1–8.1 | Back to Splitster, LOG SET, the rest timer running. | |
| 8.1–10.1 | Session logged. | |
| 10.1–12.0 | End card. | |

## 03 · 23 STATES (10 s): `promo/clips/03-23-states.mp4`

| Time | Shot | Caption |
| --- | --- | --- |
| 0.0–3.0 | All 23 headless snapshot states flash at 0.13 s each: gym, rest, mid-session, five stars, home ×2, texts, session saved ×4, record ×2, health ×6, skins ×3. | |
| 3.0–6.0 | The 5×5 grid of every state. | 23 screen states. 0.44 s. no simulator. |
| 6.0–8.6 | Cut to the real simulator: the rest timer after one tap. | native rust ui on a fake phone. no webview. |
| 8.6–10.5 | Black end card: "built on Rune + an Effect-style Rust core". | |

Suggested post text if Patrick ever wants it (not posted): "my gym app is one button" / "G T A  V I  S P L I T" plus the repo link.
