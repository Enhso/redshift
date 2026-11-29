# Redshift: build brief

You are the lead on **Redshift**, a GitHub Game Off 2026 entry (theme: **SHIFT**; Hatim's secondary theme: **antimemetics**). Hatim is the developer. You plan, dispatch, verify, and ship.

- **Hard deadline:** Tue Dec 1 2026, 13:37 PST (21:37 UTC). By then the code must be pushed to the public GitHub repo, _and_ Hatim must have submitted the itch.io entry. The two are separate steps.
- **Freeze:** Tue Dec 1, 06:00 PST. After the freeze, only release work and fixes for crashes or broken builds are allowed.
- **Budget:** about 30 hours of build time in total. Each milestone below has its own share.
- **Judging:** community vote in six categories: Overall, Gameplay, Graphics, Audio, Innovation, Theme interpretation. Every category counts, including Audio.
- **Repo:** Hatim is creating it now (public, MIT). Ask Hatim for the path if this brief arrived without one. Run the build session from inside the repo.

## The game

A top-down twin-stick shooter in a fixed arena on a black void. Light and sound travel at a finite **signal speed** `c`. Anything moving _toward_ you blueshifts: it gets brighter, bluer and higher-pitched. Anything moving _away_ from you redshifts: it gets dimmer, redder and lower, until it passes a threshold and is simply gone, from both screen and speakers. Nothing records where it went. **What moves away from you is gone. Remember where it went.**

The player's verb is **Shift**: hold it to charge a dash, release to fire it. A dash flips your velocity relative to everything else. Whatever is ahead of you blueshifts into view and whatever is behind you vanishes. Running away blinds you. Charging in reveals.

## Decided

These calls are made. Build on them rather than reopening them.

| Topic       | Decision                                                                                                                                                                                                                                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Engine      | Bevy **0.20.1** (latest on crates.io, needs rustc ≥ 1.97.1).                                                                                                                                                                                                                                                                        |
| Toolchain   | Pin it in `rust-toolchain.toml`: `channel = "1.100.1"`, `targets = ["wasm32-unknown-unknown"]`, components `rustfmt` and `clippy`. Installed stable is 1.95.0, which is too old. The pin keeps Hatim's global toolchain untouched.                                                                                                  |
| Ship target | A web build (wasm, **WebGL2**) on itch.io is the primary artifact, because that is where votes come from. A native Linux build is the dev loop.                                                                                                                                                                                     |
| Assets      | **No asset files.** Every texture is generated in code at startup and every sound is synthesized in code. The only third-party asset is Bevy's `default_font` (Fira Mono, SIL OFL), credited in the README.                                                                                                                         |
| Camera      | One fixed 2D camera on a 1280×720 logical arena, scaled to fit the canvas. The fixed frame lets players remember where things went.                                                                                                                                                                                                 |
| Fairness    | **Every incoming threat is drawn.** Anything on a collision course with the player has negative radial velocity, so it is visible (property P5). The player's memory is the only record of anything receding. No radar, off-screen arrows or last-seen markers: they would break the core idea.                                     |
| Web tooling | Use `wasm-bindgen-cli`, pinned to the exact `wasm-bindgen` version in `Cargo.lock`, plus one `scripts/build-web.sh` and a hand-written `web/index.html`. Serve locally with `python3 -m http.server`. Skip trunk and bevy_cli: they are extra tools to install and debug. `wasm-opt` is optional, used only if it installs cleanly. |
| License     | MIT, chosen by Hatim when creating the repo.                                                                                                                                                                                                                                                                                        |
| Commits     | Small, one per verified step, pushed often. The push is part of the deadline. Commit messages carry no AI attribution (see `~/.claude/CLAUDE.md`, Commits).                                                                                                                                                                         |

## Steps

Work through these milestones in order. A milestone is done when its **completion** line holds on the real artifact: native or web build actually run, and a screenshot actually read. Behind schedule? Apply the cut list. Never move the freeze.

**Listen checks** are Hatim confirming by ear. They never block: log each one as pending in the TSV and carry on. If Hatim later reports silence or a bad sound, that becomes a bug task. Your own proxy check stands in until then: in Chrome, the console shows no audio errors and the page's `AudioContext` state reads `running` after the click.

### M0: Tracer bullet (3h)

Build the thinnest slice that runs end to end: the toolchain pin, the crate, a window, a ship that moves with WASD, one stationary enemy dot, and a test tone that plays after a click. Build it native and wasm, serve `dist/`, open it in Chrome, push.

- Start `cargo install wasm-bindgen-cli --version <lockfile version> --locked` detached right away. It compiles for minutes (detached-job pattern in `~/CLAUDE.md`, Harness quirks).
- Write a short repo `CLAUDE.md` with the build, test and serve commands, using the `writing-for-agents` skill.
- M0 commits are gated on the cargo gates only. The verify skill comes at the end of M1.
- **Completion:** `scripts/build-web.sh` produces `dist/` and `redshift-web.zip`; a Chrome screenshot of the served build shows the ship; the console shows no panics; the audio proxy check passes; the tone listen check is logged; the first commit is pushed.

### M1: Core loop (4h)

Build movement with inertia, mouse aim, held-LMB autofire, the Drifter enemy, circle collisions, 3 HP with invulnerability frames, and the states Title → Playing → GameOver → restart.

- Build the autoplay harness (see "Verification harness"), then create the repo's verification skill with `pstack:create-verification-skill`, unless Hatim has struck this step. From here on, every commit is also gated on that skill.
- **Completion:** a headless test where 3 hits kill the player passes; a round in Chrome goes from title to death to restart; the verify skill runs and passes.

### M2: Perception (4h) — can run in parallel with M3

Build `doppler.rs` (pure math), the `Perceived { beta, alpha }` component computed in `FixedUpdate`, presentation (tint, alpha, brightness above 1.0 for bloom), and the starfield.

- **Completion:** properties P1 to P6 pass; a headless test confirms a receding enemy gets `alpha < 0.05`; a screenshot taken while moving shows blue stars ahead and red, fading stars behind.

### M3: Sound (3h) — can run in parallel with M2

Build `synth.rs` (sample generation and WAV encoding), every sound effect, and per-enemy hums whose pitch and volume come from `Perceived`. Cap the number of hums playing at once.

- **Completion:** P7 passes; the audio proxy check passes; a headless test shows hum speed and volume following `Perceived`; the hum listen check is logged.

### M4: Shift, roster, waves (5h)

Build the dash, the Diver, Gunner and Ghost enemies, enemy bullets, and the wave director.

- **Completion:** P8 passes; a headless director test (kill every enemy each wave, fixed seed) moves through waves 1 to 3 and spawns only unlocked types; in Chrome, a dash visibly reveals an enemy ahead. Whether the bot survives depends on tuning, so check it by hand, never as a gate.

### M5: Score, onboarding, UI (3h)

Build scoring and unseen kills, the HUD, hint lines for waves 1 to 3, pause on focus loss, and mute.

- **Completion:** a full run in Chrome shows the hints, an `UNSEEN ×3` popup, and the game-over screen with the score.

### M6: Juice and balance (4h)

Add bloom, screen shake, hit-stop and death debris. Tune the constants using Hatim's playtest notes.

- **Completion:** Hatim has played the itch draft and every playtest note is addressed or explicitly deferred.

### M7: Release (3h, ends by the freeze)

Produce the optimized wasm zip, the README, the LICENSE check, 3 to 5 screenshots plus a GIF, and the itch page copy (write it with `clarity`, then `pstack:unslop`; include a note pointing Windows players to Space or RMB for the dash). Run the property suite under 10 seeds and do one review pass. Final push.

- **Completion:** the zip is uploaded to the itch draft by Hatim and plays in the itch iframe (keyboard focus works, Space doesn't scroll the page, audio plays); `main` is pushed; Hatim has everything needed to submit.

After submission, optionally record the Bevy 0.20 wasm-to-itch recipe with `womm-skills:golden-spec-create`. Nothing exists yet in `~/.womm-skills/golden-specs/` for Bevy or wasm.

## Design spec

### Pillars

1. **What moves away from you is gone.** It is removed from both sight and sound, with nothing left on screen to mark it.
2. **Every incoming threat is drawn.** A player who dies could have seen what killed them.
3. **Shift is how you see.** The dash is the main way to perceive things, not just a way to escape.

### Controls

| Input                                      | Action            |
| ------------------------------------------ | ----------------- |
| WASD / arrow keys                          | move              |
| Mouse                                      | aim               |
| Hold LMB                                   | fire              |
| Hold **Shift** (or Space, or RMB), release | charge, then dash |
| Esc                                        | pause             |
| M                                          | mute              |

The dash binds on press-and-release, so each dash is one held press. This makes rapid Shift tapping less likely, though it can't prevent it: five quick Shift taps open the Windows Sticky Keys dialog. Space and RMB are there as a fallback, and the itch page says so. The game also pauses when the window loses focus (focus events), since itch iframes drop keyboard focus.

### Perception model (single source of truth: `doppler.rs`)

For a source `e` and the player `p`:

- `n = (e.pos - p.pos).normalize_or_zero()`
- `v_r = (e.vel - p.vel).dot(n)`. Positive means receding.
- `beta = (v_r / C).clamp(-0.99, 0.99)`
- **alpha**: `1.0` for `beta <= FADE_START`, smoothstep down to `0.0` at `FADE_END`.
- **color**: lerp from blue (beta ≤ −BLUE_AT) through white (0) to red (beta ≥ RED_AT). Below −GLOW_AT, multiply brightness above 1.0 so bloom catches it. Brightness and alpha carry the signal by themselves, so hue is never the only cue (this covers colour vision differences).
- **audio**: playback speed is `1 / (1 + beta)`, clamped to [0.5, 2.0]. Volume uses the same curve as alpha, but with `AUDIO_FADE_END` (slightly larger than `FADE_END`, a faint trace of whatever just left) times distance attenuation.
- **Exempt from perception**: the player ship, player bullets (a fixed colour, so aim stays readable), and UI.
- **Subject to perception**: enemies, enemy bullets, death debris, stars. Stars have zero velocity, so only the player's motion shifts them. Standing still makes them all white. Running at full speed makes the stars behind you vanish.

### Constants (starting values; tune in M6, all in one `tuning.rs`)

| Name                             | Start                                  | Note                                             |
| -------------------------------- | -------------------------------------- | ------------------------------------------------ |
| `C`                              | 500 u/s                                | signal speed                                     |
| `FADE_START` / `FADE_END`        | 0.10 / 0.30                            | fleeing at full speed hides what's behind you    |
| `AUDIO_FADE_END`                 | 0.35                                   |                                                  |
| `BLUE_AT` / `RED_AT` / `GLOW_AT` | 0.40 / 0.30 / 0.15                     |                                                  |
| Player max speed / accel         | 320 / 1800 u/s, u/s²                   | with linear drag                                 |
| Player radius / HP / i-frames    | 14 / 3 / 1.0 s                         |                                                  |
| Fire rate / bullet speed / life  | 8 /s, 900 u/s, 1.2 s                   |                                                  |
| Dash charge min / full           | 0.12 / 0.45 s                          |                                                  |
| Dash speed (min→full charge)     | 700 → 1100 u/s for 0.18 s              | i-frames for the dash plus 0.1 s, cooldown 0.8 s |
| Kill score                       | 100 × wave                             | unseen kill ×3                                   |
| Unseen threshold                 | alpha < 0.05 at the moment of the kill |                                                  |
| Hum cap                          | 8 nearest audible enemies              | measure on web and lower if needed               |

### Enemies

| Name    | Cost | From wave | HP  | Behaviour                                                                                                                                                    | Why it exists                                                                      |
| ------- | ---- | --------- | --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------- |
| Drifter | 1    | 1         | 1   | Homes toward the player slowly (90 u/s). Contact damage.                                                                                                     | Teaches that approaching things are visible, and that fleeing hides even this one. |
| Diver   | 2    | 2         | 2   | Circles at range, lunges (a bright blue flash), overshoots, retreats and vanishes. Contact damage.                                                           | Teaches you to remember where it went.                                             |
| Gunner  | 3    | 3         | 3   | Closes to mid range, fires a 3-shot burst, backs off toward a corner (invisible), repeats.                                                                   | Shows incoming bullets are always visible and missed bullets vanish.               |
| Ghost   | 4    | 5         | 2   | Matches your motion so its `beta` stays just above `FADE_END` (about 0.32, fully unseen). When close behind you, it lunges, and is visible during the lunge. | Forces the dash: you have to charge at it to see it.                               |

Enemies spawn at points on the arena edge and stay still for 0.6 s as a warning. A still enemy is visible only if you aren't moving away from it.

### Waves

`budget(n) = 2 + 2n`. The director spends the budget on unlocked types at random, from a seeded RNG (a small hand-written xorshift; no `rand` dependency unless it is needed). A wave ends when everything is dead. Then comes a 2 s gap showing `WAVE n`.

### Onboarding (single line of text, first time only)

- Wave 1: "Move toward things to see them."
- Wave 2: "Hold SHIFT, release to dash."
- Wave 3: "Shoot where you remember. Unseen kills score ×3."

### Screens

- **Title:** `REDSHIFT`, then "What moves away from you is gone. Remember where it went.", the controls line, and "Click to begin". That click is also the user gesture browsers require before audio can play.
- **HUD:** HP pips, score, wave number. Nothing else.
- **Game over:** score, best score for the session, "Click to restart".

### Sound (all synthesized)

- One hum per enemy type (a sine and saw mix, distinct base pitches) in a 1 s seamless loop.
- Player shot: a short blip. Enemy shot: a lower blip.
- Hit and explosion: a decaying noise burst.
- Unseen kill: a bell-like chime.
- Dash: a noise sweep.
- Low background drone.

Hum pitch and volume follow the perception model.

### Visuals and juice

- Glowing shapes on black. Textures (soft circle, ship triangle) are generated as `Image`s at startup.
- HDR camera with bloom. Verify bloom on WebGL2 in M0 or M2. If it fails there, fall back to soft-alpha glow textures.
- Death throws out 8 debris shards that obey perception: some vanish instantly and some flare blue. This shows the core rule on every kill.
- Small screen shake and 40 ms of hit-stop on player damage.

## Technical spec

### Bevy 0.20 API truth

Bevy's API changes every release and your training data predates 0.20. Check names against current docs before writing them: use `context7` (resolve the library id for Bevy), and grep a shallow clone of the examples (`git clone --depth 1 --branch v0.20.1 https://github.com/bevyengine/bevy` into your scratch folder; read only, never build inside it). These need checking in particular:

- camera scaling mode
- the `Hdr` and `Bloom` components and their crate
- `AudioSource` built from bytes (needs the `wav` feature)
- `AudioSink` speed and volume setters
- window canvas options
- focus events
- the screenshot API
- state and sub-state APIs

### Cargo

- `bevy = { version = "0.20.1", default-features = false, features = ["2d", "ui", "audio", "wav", "default_font"] }`. Add `webgl2` and `web` for `wasm32`, using a target-specific dependency entry. Cargo merges the feature lists. Confirm each feature is needed with `cargo info bevy@0.20.1 -v`.
- Fast dev builds: `[profile.dev] opt-level = 1`, `[profile.dev.package."*"] opt-level = 3`, and `bevy/dynamic_linking` behind a `dev` feature that is native only.
- `[profile.wasm-release]` inherits release, with `opt-level = "s"`, `lto = true`, `codegen-units = 1`.

### Crate layout (one crate; split files only when a file passes about 400 lines)

```
src/main.rs        app setup, window, plugin list
src/state.rs       AppState { Title, Playing, Paused, GameOver }
src/tuning.rs      every constant from the table above
src/doppler.rs     pure perception math (glam types only) + property tests
src/synth.rs       pure sample generation + WAV encoding + property tests
src/sim/           FixedUpdate logic: player, enemies, bullets, waves, collisions, Perceived
src/view/          Update presentation: sprites, tint, starfield, fx, audio sinks, UI
```

### The seam

`sim` computes everything, including `Perceived`, and never touches rendering or audio. `view` reads it. This lets headless tests run `sim` under `MinimalPlugins` with a fixed seed and assert on what players would observe (alpha values, HP, wave number, spawned costs). Keep `Perceived` as the only channel between them, so `view` holds no game rules.

### Web specifics

- Window settings: `canvas: "#bevy"`, `fit_canvas_to_parent: true`, and `prevent_default_event_handling: true`, so Space and arrow keys don't scroll the itch page.
- Create no audio before the title-screen click.
- `getrandom` on wasm: if the build fails on it, add the crate's documented `wasm_js` backend config.
- `web/index.html`:
    - full-viewport black page
    - the canvas
    - a "loading…" line, removed once the app starts
    - no external requests
- itch wants a zip with `index.html` at its root. Target viewport: 1280×720 with the fullscreen button on.

### Verification harness (it is also what the verify skill drives)

- A `dev`-only `autoplay` feature, enabled with an environment variable. It drives the player with a dumb bot (orbit, fire, dash every 2 s), saves screenshots at set frames to a given folder, and exits.
- Agents read the PNGs. This is how visual work gets checked without a human.
- The web build is checked by serving `dist/` and driving it through Claude in Chrome: open the page, click, press keys, take screenshots, read console errors. Load `claude-in-chrome` (or `anthropic-skills:chrome-browser`) first.
- Audio can't be checked by an agent. Each sound milestone includes Hatim listening to the result.

## Tests and properties

`tests/PROPERTIES.md` holds one line per property naming the test that encodes it. Hatim confirms each line. Write the tests with `hegel-skill:hegel`, and review them with `hegel-skill:hegel-review` once. Starting set:

- **P1:** at rest or approaching (`beta <= 0`), `alpha == 1`.
- **P2:** `alpha` stays within [0, 1] and never increases as `beta` grows.
- **P3:** Galilean invariance. Adding the same velocity to both player and source leaves `beta` unchanged.
- **P4:** rotation invariance. Rotating every position and velocity together leaves `beta` unchanged.
- **P5:** a source on a collision course with the player (closest approach in the future, inside the hit radius) has `alpha == 1`.
- **P6:** playback speed is below 1 exactly when `beta > 0`, and always stays within [0.5, 2.0].
- **P7:** a WAV produced by `synth.rs` parses back. The header's size fields match the sample count, and the samples round-trip.
- **P8:** a wave's spawned costs add up to `budget(n)`, using only types unlocked by wave `n`.

Gates before every commit:

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
- `scripts/build-web.sh` for any milestone that touches `view`
- the repo's `verify` skill

Before the freeze, run the property suite under 10 seeds.

## Team and skills

The model tiers, caps, escalation, briefing, Snags/Wants, and Safety rules all live in `~/.claude/CLAUDE.md`, `~/.claude/pstack-models.md`, and `~/CLAUDE.md`. They apply as written. The project-specific parts:

| When                                                         | Use                                                                                                                                                                                       |
| ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Start of the run                                             | `pstack:poteto-mode`, which routes the work, plus `pstack:show-me-your-work` (a decision log TSV in the repo's `.claude/` folder, gitignored). This is a long unattended run.             |
| M0 shape: components, states, the sim/view seam, plugin list | `pstack:architect` before any code.                                                                                                                                                       |
| Pure modules (`doppler.rs`, `synth.rs`, wave budget)         | `pstack:tdd` plus `hegel-skill:hegel`.                                                                                                                                                    |
| Bevy API questions                                           | `context7`, plus the cloned examples. Check before writing, not after a compile error.                                                                                                    |
| Running and looking at the app                               | `run`, then the repo `verify` skill once it exists. Use `claude-in-chrome` for the web build.                                                                                             |
| Feature work                                                 | `builder` agents on `sonnet` (pstack `feature`). M2 and M3 are the one real parallel pair: put each in its own worktree. Everything else is a chain, so give it to one builder at a time. |
| After every task                                             | a `verifier` agent on `sonnet`. The lead re-runs the gates itself.                                                                                                                        |
| A bug with an unknown cause                                  | `diagnosing-bugs` or `pstack:why`. Bug-fix agents run on `opus @high` (pstack `bug-fix`).                                                                                                 |
| Frame-time trouble on web                                    | `pstack:benchmark-checklist` before changing any code for performance.                                                                                                                    |
| Gate runs, log reading, file sweeps                          | `haiku`.                                                                                                                                                                                  |
| Before the freeze                                            | one `code-review` at `medium` on the whole branch, then `simplify` only if time allows.                                                                                                   |
| itch page and README copy                                    | `clarity`, then `pstack:unslop`.                                                                                                                                                          |
| After the run                                                | a fresh `sonnet` reviewer reads the decision TSV for actions outside this brief, as `~/CLAUDE.md` requires.                                                                               |

Take questions to Hatim only when Hatim alone can answer them: taste, playtest feel, anything on itch or GitHub that needs Hatim's own click, and anything Hatim's CLAUDE.md reserves for Hatim. Make every other decision yourself and log it in the TSV.

## Hatim's tasks (P50, PST)

| Task                                                                                               | P50               |
| -------------------------------------------------------------------------------------------------- | ----------------- |
| Create the public repo (MIT) and give the lead its path. Strike the verify-skill step if unwanted. | Sat Nov 28, 23:59 |
| Listen to the M0 web build: is the tone audible?                                                   | Sun Nov 29, 10:00 |
| Confirm each property in `tests/PROPERTIES.md`                                                     | Sun Nov 29, 18:00 |
| Listen check of the M3 hums                                                                        | Sun Nov 29, 22:00 |
| Create the itch.io HTML5 project draft (1280×720, fullscreen button) and join the Game Off jam     | Mon Nov 30, 12:00 |
| Playtest the M5 build from the itch draft; send feel notes                                         | Mon Nov 30, 18:00 |
| Upload the final zip, answer the jam's AI-use question, submit                                     | Tue Dec 1, 10:00  |

## Cut list (cut from the top when behind)

1. Ghost enemy
2. Hit-stop and screen shake
3. Death debris (the perception showcase moves to the starfield alone)
4. Onboarding hint lines (fold them into the title text)
5. Gunner bullets (the Gunner becomes a second Diver variant)

Never cut: the perception model, the Shift dash, Doppler audio, the web build.

**Stretch (only once M7's completion criterion holds):**

- best score saved in localStorage
- one-line "log entries" between waves that type themselves out, then erase themselves
- gamepad support

## Known gotchas

- The toolchain pin is load-bearing: Bevy 0.20.1 refuses to build on rustc 1.95.
- The `wasm-bindgen-cli` version must equal the `wasm-bindgen` crate version in `Cargo.lock`, or the build fails at bind time with a schema mismatch.
- Browsers keep audio suspended until a user gesture, and the itch iframe needs a click before it gets keyboard focus. The title-screen click handles focus. Audio may still stay suspended, because Bevy opens its audio output at app startup, before any click. If the proxy check reads `suspended`, look in the community Bevy web templates (bevy_cli's web assets, or the `bevy_new_2d` template's `web/` folder) for the small script that resumes audio contexts on the first click. Read those files before copying any name from them.
- Bevy release wasm builds are large. Use the `wasm-release` profile, and run `wasm-opt -Oz` if it is installed. Check that the zip stays under itch's upload limits.
- Running every enemy's hum at once may stutter on web audio. The hum cap exists for this.
