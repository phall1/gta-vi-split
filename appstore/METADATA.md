# App Store metadata (draft — nothing has been submitted)

Submission is Patrick's call. Everything here is a draft to paste into App Store Connect.

| Field | Value |
| --- | --- |
| Name (30) | GTA VI Split |
| Subtitle (30) | One-tap gym log. Parody phone. |
| Bundle ID | `com.nophux.gtavisplit` |
| SKU | gta-vi-split-ios |
| Primary category | Health & Fitness |
| Secondary category | Entertainment |
| Age rating | 4+ (no objectionable content) |
| Price | Free, no in-app purchases |
| Version | 1.0.0 (1) |
| Copyright | 2026 no-phux (MIT) |
| Support URL | https://github.com/no-phux/gta-vi-split/issues |
| Marketing URL | https://github.com/no-phux/gta-vi-split |
| Privacy policy URL | https://github.com/no-phux/gta-vi-split/blob/main/PRIVACY.md |

> **Name risk (Patrick's call, kept as is for now):** "GTA VI" uses a registered Take-Two mark as the app's own name, the highest-risk choice under App Review 5.2.1 and 4.1(c). Parody framing doesn't protect a name used as a source identifier (*Jack Daniel's v. VIP Products*, 2023). The name lives in one constant (`APP_NAME` in `crates/split-core/src/brand.rs`); an original name with no GTA reference (the in-phone workout app is already called "Splitster") is a one-line change. Keep GTA names, logos and fonts out of the icon, screenshots and keywords, which this draft does.

## Promotional text (170)

A gym app on a fake phone. Open it, tap LOG SET, the rest timer starts. Your coach texts you. Sessions go to Apple Health. No accounts, no ads, no tracking.

## Description

A gym app that lives on a phone from a game that doesn't exist.

The whole screen is an original in-game handset: bezel, status bar, wanted stars for the days you skipped, soft keys, an app grid. The workout app on it opens straight to today's lift with your weight and reps from last time. One tap on LOG SET logs the set and starts the rest timer. That's the app.

• Six lifts, six days: squat, bench press, deadlift, pull-up, kettlebell swing and barbell row. A barbell, a kettlebell and a pull-up bar. Nothing else.
• One tap per set. Weight and reps prefilled from last time, with +/- if today is different. Undo instead of "are you sure?".
• The rest timer starts on its own. Tap LOG SET early and it just logs the next set.
• Your coach texts you. Short. Dry. Pre-written replies he doesn't read.
• Wanted stars climb one per day you skip. They go away when you lift.
• Three phone skins: Chrome, Candy Shell, Tile.
• Apple Health: finished sessions are saved as strength training workouts with duration and active energy. Reads your workouts, heart rate, resting heart rate, active energy, steps and body mass to show on the phone.
• Works fully offline. No account. No servers. No analytics. Your data stays on your iPhone.

An unaffiliated parody. Not made, endorsed or noticed by any game studio. All art, copy, fonts and characters are original or open-licensed.

Open source (MIT): built with the Rune UI framework and a pure Rust state → intent → effect core.

## Keywords (100)

workout,lifting,gym log,strength,parody,phone,rest timer,barbell,kettlebell,pull up,health,six day

## What's new (1.0.0)

First release. Six lifts, one tap per set.

## App Review notes

No login. HealthKit is optional: deny it and the app keeps working ("Not in Apple Health"). To see HealthKit writing: Back (soft key) → Health → CONNECT HEALTH → allow, then Back → Splitster → LOG SET → Finish (soft key).

## App Privacy ("nutrition label")

**Data Not Collected.** The app has no server, no account, no analytics and no third-party SDKs. HealthKit data is read and written on device only and never leaves the iPhone; the save (weights, sessions, coach texts, skin) is a local JSON file in the app's Documents folder.

- Tracking: No
- Privacy manifest: `ios/App/PrivacyInfo.xcprivacy` (no tracking, no collected data; required-reason APIs declared: system boot time 35F9.1, file timestamp C617.1)
- Export compliance: `ITSAppUsesNonExemptEncryption = NO`

## Assets

- Icon: `ios/App/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png` (original, drawn by `crates/split-app/examples/art.rs`)
- Launch screen: `UILaunchScreen` with `LaunchBackground` colour and `LaunchMark` image
- Screenshots 6.9" (1320×2868): `appstore/screenshots/6.9-inch/`
- Screenshots 6.3" simulator captures (1206×2622): `appstore/screenshots/6.3-inch-simulator/`
