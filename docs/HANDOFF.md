# Redshift handoff

Shelved on 2026-11-29, before the Game Off 2026 deadline. The reason was the concept, not the code: Hatim wasn't convinced the core idea was fun enough to win. Read this first if you pick it up again.

## The idea in one paragraph

Top-down twin-stick shooter. Light and sound travel at a finite speed `c`. Things moving toward you blueshift (brighter, bluer, higher pitch). Things moving away redshift and then vanish from screen and speakers, with nothing left to mark where they went. The verb is a charged dash that flips your velocity relative to everything else: charging in reveals, running away blinds you. Full design, constants, enemy roster and milestone plan (M0 to M7): `docs/BRIEF.md`.

## Where the code stands

| Ref                     | What it is                                                                                                                                                                                                                           | Verified                                                                                                                       |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------ |
| `main`                  | M0 tracer bullet. Title click starts play and plays a synthesized tone. WASD ship, one glowing enemy dot. Native and web builds.                                                                                                      | Gates pass. Played in Chrome: ship moves, bloom glows on WebGL2, `AudioContext` reads `running` after the click, no console errors. |
| branch `m1-wip` (`184ec5c`) | M1 core loop. Inertia, mouse aim, held-LMB autofire, Drifter enemies, circle collisions, 3 HP with invulnerability, Title → Playing → GameOver → restart, and the autoplay screenshot harness. 8 headless tests. | fmt, clippy and tests pass, and the autoplay screenshots show ship, bullets and Drifters. The lead's code review and a Chrome round from title to death to restart were never done. |

Nothing from M2 (perception, the actual concept) onward exists.

## If you resume

1. **Test the concept before building anything else.** The shelving doubt is whether "receding things vanish" is fun. The cheapest test is M2 alone on top of `m1-wip`: `doppler.rs`, the `Perceived` component, and tinting and fading sprites and stars by it. That's about 4 hours. Play it for ten minutes before doing sound, the dash or waves.
2. Finish M1: review `m1-wip`, play one round in Chrome, merge it.
3. Then follow `docs/BRIEF.md` from the M1 verify-skill step onward. `docs/ARCHITECTURE.md` (on `m1-wip`, the newer copy) is the agreed shape.

## Setting up the machine

- **Toolchain:** `rust-toolchain.toml` pins 1.100.1, and rustup installs it on first use. Bevy 0.20.1 needs rustc ≥ 1.97.1.
- **System packages:** native builds need `sudo apt install libasound2-dev libudev-dev libwayland-dev`. They weren't installed on Hatim's machine during this run, and a temporary workaround linked against the runtime libraries instead.
- **Web tooling:** `cargo install wasm-bindgen-cli --version <the wasm-bindgen version in Cargo.lock> --locked` (it was 0.2.130). `cargo install wasm-opt --locked` is optional; it shrinks the wasm from 75 MB to 24.7 MB, and the zip is 7.6 MB.
- **Memory:** fat LTO for the wasm build was killed for running out of memory at 8.8 GB on a 14 GB machine, so `wasm-release` uses thin LTO.
- **Commands:** `CLAUDE.md` has them (run, gates, web build, serve).

## Facts learned the hard way (Bevy 0.20.1)

These cost time to find and hold beyond this project:

- Observers are `fn f(add: On<Add<T>>, ..)`, with the entity in `add.entity`. Write that form, not the `Trigger<OnAdd, T>` or `On<Add, T>` spellings older docs use.
- `Bloom` (`bevy::post_process::bloom`) requires `Hdr` itself. Bloom works on WebGL2.
- `Tonemapping::TonyMcMapface` needs the `tonemapping_luts` feature and logs an error without it. The Reinhard and ACES variants don't need it.
- The `2d` feature group already includes `webgl2` and `default_font`, so wasm needs only `web` on top. `audio` adds a vorbis decoder; use `bevy_audio` + `wav` for synthesized sound.
- Browsers create an `AudioContext` made before a user gesture in the `suspended` state, and Bevy opens its audio at startup. The wrapper script in `web/index.html` records each context and resumes it on the first click, and that fix is confirmed working.
- Headless sim tests: `MinimalPlugins` + `StatesPlugin` + `TimeUpdateStrategy::ManualDuration(Duration::from_micros(15625))` gives exactly one 64 Hz fixed step per `app.update()`.
- A generated soft-circle texture needs `(1 - r).max(0)` before squaring, or the corners turn visible.

## Decision log

`.claude/decisions.tsv` (gitignored, local to Hatim's machine) has every decision from the run with its evidence.
