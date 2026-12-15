# Contributing

PRs welcome, jokes especially.

1. `cargo test --workspace` must pass (the whole suite, 23 screen states included, runs in about a second).
2. UI changes: run `UPDATE_SNAPSHOTS=1 cargo test -p split-app --test snapshots`, then review `crates/split-app/tests/snapshots/*.snap` and the PNGs in `target/scene-snapshots/` like code.
3. New screen state? Add it to `split-core/src/scenes.rs` (built by replaying intents, never by poking fields) and to `SCENE_TABLE` in `split-app/src/lib.rs`.
4. State changes only happen in `split_core::update`. Views send `Intent`s; platform work is an `Effect`.
5. Original parody only: no game studio logos, fonts, screenshots, music, characters or place names. Evoke, never copy.
