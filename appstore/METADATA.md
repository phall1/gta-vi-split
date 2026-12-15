# App Store metadata (draft — nothing has been submitted)

Submission is Patrick's call. Everything here is a draft to paste into App Store Connect.

| Field | Value |
| --- | --- |
| Name (30) | GTA VI Split |
| Subtitle (30) | Six-day lifting split. Parody. |
| Bundle ID | `com.nophux.gtavisplit` |
| SKU | gta-vi-split-ios |
| Primary category | Health & Fitness |
| Secondary category | Entertainment |
| Age rating | 12+ (Infrequent/Mild Cartoon or Fantasy Violence — jokes about heists; no actual violence) |
| Price | Free, no in-app purchases |
| Version | 1.0.0 (1) |
| Copyright | 2026 no-phux (MIT) |
| Support URL | https://github.com/no-phux/gta-vi-split/issues |
| Marketing URL | https://github.com/no-phux/gta-vi-split |
| Privacy policy URL | https://github.com/no-phux/gta-vi-split/blob/main/PRIVACY.md |

> **Name risk:** "GTA" and "VI" evoke a trademarked game title. App Review (guideline 5.2.1) and the trademark owner may reject or object to the name. The name lives in one constant (`crates/split-core/src/brand.rs`); a safer store name such as "Grand Theft Abs: VI Split" or "Vibe City Split" is a one-line change.

## Promotional text (170)

Six missions. One six-day split. Wanted stars when you skip, MISSION PASSED when you don't. Logs every job to Apple Health. No accounts, no ads, no tracking.

## Description

Your gym is a crime spree and your split is the heist.

GTA VI Split is a real six-day lifting program wearing a very loud Hawaiian shirt. Every day is a mission: The Bank Job (push), Rooftop Getaway (pull), Highway Pursuit (legs), Yacht Party Pump (upper), Swamp Run (posterior chain) and Beach Patrol (core + conditioning). Every lift has a crew name. Bench press is "Pressing Charges". Deadlifts are "Lifting the Evidence". Plank is "Hiding Under the Pier".

• Log sets, reps and load with fat thumb-sized controls. Your loads carry over to next time.
• Rest timer that tells you to lay low while the helicopter circles.
• MISSION PASSED with cash ($1 per pound moved) and respect. Bail and you're WASTED.
• Wanted level climbs one star for every day you skip. Five stars means the fitness SWAT team is rappelling in.
• Fake radio stations, loading-screen tips, a rap sheet, rank titles from Couch Suspect to Vibe City Legend.
• Apple Health: passed missions are saved as strength training workouts with duration and active energy. Reads your workouts, heart rate, resting heart rate, active energy, steps and body mass to show on the in-game phone.
• Works fully offline. No account. No servers. No analytics. Your data stays on your iPhone.

An unaffiliated parody. Not made, endorsed or noticed by any game studio. All art, copy and characters are original.

Open source (MIT): built with the Rune UI framework and a pure Rust state → intent → effect core.

## Keywords (100)

workout,lifting,split,gym,strength,parody,heist,ppl,six day,weightlifting,rest timer,health,meme

## What's new (1.0.0)

The heist begins. Six missions, wanted stars, Apple Health logging, zero chill.

## App Review notes

No login. HealthKit is optional: deny it and the app keeps working ("Off the books"). To see HealthKit writing, tap HEALTH → CONNECT HEALTH → allow, then MISSIONS → any mission → START MISSION → SET DONE → Skip rest → Finish early.

## App Privacy ("nutrition label")

**Data Not Collected.** The app has no server, no account, no analytics and no third-party SDKs. HealthKit data is read and written on device only and never leaves the iPhone; the career save is a local JSON file in the app's Documents folder.

- Tracking: No
- Privacy manifest: `ios/App/PrivacyInfo.xcprivacy` (no tracking, no collected data; required-reason APIs declared: system boot time 35F9.1, file timestamp C617.1)
- Export compliance: `ITSAppUsesNonExemptEncryption = NO`

## Assets

- Icon: `ios/App/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png` (original, drawn by `crates/split-app/examples/art.rs`)
- Launch screen: `UILaunchScreen` with `LaunchBackground` colour and `LaunchMark` image
- Screenshots 6.9" (1320×2868): `appstore/screenshots/6.9-inch/`
- Screenshots 6.3" simulator captures (1206×2622): `appstore/screenshots/6.3-inch-simulator/`
