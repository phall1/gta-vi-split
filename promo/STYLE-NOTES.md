# What makes Anomaly's promo videos work

Research notes, December 2026, from posts on X by the Anomaly / opencode team. These were read through the fxtwitter API, and the videos were inspected frame by frame with ffmpeg. The audio was not heard, so music isn't covered here.

Posts studied:
- [thdxr: Rune showreel](https://x.com/thdxr/status/2118582237738234338): 33.6 s, 16:9, about 227K views.
- [thdxr: opencode on Rune starting up](https://x.com/thdxr/status/2120247436627071209): 5 s, one shot, about 185K views.
- [opencode: video generation](https://x.com/opencode/status/2125737965871681587): 104 s, 16:9, about 174K views.
- [opencode: "A U T O M A T I O N"](https://x.com/opencode/status/2127112496519528559): 106 s, 4K, about 404K views.
- [opencode: iOS and Android](https://x.com/opencode/status/2127483593572139374): 71 s, **vertical 9:16**, about 265K views.
- [@makisuo: Rune with an Effect UI adapter](https://x.com/makisuo/status/2132451063848689931): 8.2 s. A counter goes from "0 / 46 states" to "46 / 46" in 1.3 s, labelled "real time, not sped up".

## The patterns

1. **Open on the product already running.** There's no logo, title card or intro. The first frame is the app in the middle of being used: a toggle flipping, or a chat already underway.
2. **The real UI carries the joke.** There are hardly any added captions. The punchlines are in-app text, like tool output ("Deployed. Only broke staging."), chat bubbles and dialog titles.
3. **Deadpan stories that keep escalating.** A small lie grows into something absurd, with no narration. The tone is tech satire played straight.
4. **Pacing depends on the format.** Showreels cut faster and faster, from every 1.3–2.7 s at the start to every 0.33–0.67 s near the end. Story clips are long, unbroken screen recordings. A brag clip is a single shot.
5. **A plain black end card.** Just the wordmark and one or two words ("opencode / automations"), sometimes followed by one more joke. The link goes in the post text, not in the video.
6. **Three lengths:** 5–8 s brag clips, roughly 30 s reels, and 70–105 s stories. All are 16:9 except the mobile product video, which is vertical.
7. **Show the number, and say it's real time.** makisuo's clip works because a counter fills up live and the claim ("46 states in 1.3 s") can be checked on screen.

## What we took for GTA VI Split

- All three clips are vertical 9:16, because this is a phone app, like the opencode mobile video. Each opens mid-action on a real simulator recording, never on a logo.
- The jokes come from the app's own copy: WASTED, "BAIL ON THE JOB?", "Lay low. The helicopter can't see you under the bench." Each clip has at most two lowercase-energy caption pills.
- Hard cuts only. Boring stretches like rest timers and set taps are sped up 2–4× rather than cut with transitions.
- The end card is plain black with "GTA VI SPLIT", one line, and the repo URL.
- Clip 3 is our version of makisuo's brag: every screen state flashes past, then the grid, then "23 SCREEN STATES. 0.45 S. NO SIMULATOR.". The number comes from the real snapshot test run.
- There is no audio. The app has no sound either, which suits clips that autoplay muted.
- Nothing has been posted anywhere.
