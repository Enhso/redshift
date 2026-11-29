# Redshift architecture

One crate, one fixed 1280×720 arena, Bevy 0.20.1. This file is the shape every milestone builds on. Change it only when the change is agreed, and say so in the commit message.

## Data flow

```
keyboard/mouse ──► Intent (Res) ──► sim, FixedUpdate 64 Hz ──► Pos, Vel, Perceived, Hp, ... (components)
autoplay bot   ─┘   (levels only)                         └──► SimEvent (Message)
                                                                     │
view, Update ◄───────────────────────────────────────────────────────┘
  sprites, tint, interpolation, audio sinks, UI
```

- **sim** owns every rule and every number the player can observe. It never touches `Transform`, `Sprite`, audio or UI.
- **view** reads sim components and `SimEvent`s. It holds no game rules. Perception values reach view only through `Perceived`, and view turns them into colour, alpha and audio with the pure functions in `doppler.rs`.
- Headless tests run `sim` alone under `MinimalPlugins` and assert on what a player would observe.

## Modules

| File                   | Owns                                                                                                        |
| ---------------------- | ----------------------------------------------------------------------------------------------------------- |
| `src/main.rs`          | `App` setup, window, plugin list                                                                            |
| `src/state.rs`         | `AppState`, `Pause`                                                                                         |
| `src/tuning.rs`        | every tunable constant                                                                                      |
| `src/doppler.rs`       | pure perception math on glam types, plus its property tests                                                 |
| `src/synth.rs`         | pure sample generation and WAV encoding, plus its property tests                                            |
| `src/sim/`             | `SimPlugin`: components, `Intent`, `SimEvent`, FixedUpdate systems, headless tests                          |
| `src/view/`            | `ViewPlugin`: camera, generated textures, sprite attachment, interpolation, tint, input → `Intent`, audio, UI |

Split a file only when it passes about 400 lines.

## States

```rust
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AppState { #[default] Title, Playing, GameOver }

#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(AppState = AppState::Playing)]
pub enum Pause { #[default] Running, Paused }
```

`Pause` is a sub-state, not a fourth `AppState` variant, so pausing never fires `OnExit(AppState::Playing)`.

- `OnEnter(AppState::Playing)` spawns a fresh run. Every run entity carries `DespawnOnExit(AppState::Playing)`.
- Sim systems run with `run_if(in_state(Pause::Running))`.
- The title and game-over clicks are state transitions, handled in view in `Update`.

## Sim types

```rust
#[derive(Component, Clone, Copy, Default)] pub struct Pos(pub Vec2);
#[derive(Component, Clone, Copy, Default)] pub struct PrevPos(pub Vec2); // Pos at the start of the last fixed step
#[derive(Component, Clone, Copy, Default)] pub struct Vel(pub Vec2);
#[derive(Component, Clone, Copy)]          pub struct Radius(pub f32);
#[derive(Component, Clone, Copy, Default)] pub struct Perceived { pub beta: f32, pub alpha: f32 }

#[derive(Component, Clone, Copy)]          pub struct Facing(pub Vec2);   // unit vector, player only
#[derive(Component, Clone, Copy)]          pub struct Hp(pub u8);         // player and enemies
#[derive(Component, Clone, Copy, Default)] pub struct Invuln(pub f32);    // seconds left, player only
#[derive(Component, Clone, Copy)]          pub struct Life(pub f32);      // seconds left, bullets and debris
#[derive(Component, Clone, Copy, Default)] pub struct Warmup(pub f32);    // seconds an enemy stays still after spawning

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind { Drifter /* Diver, Gunner, Ghost arrive in M4 */ }

#[derive(Resource, Default)]
pub struct Intent { pub mv: Vec2, pub aim: Vec2 /* world point */, pub fire: bool, pub shift: bool }

#[derive(Resource)]
pub struct Rng(u64); // hand-written xorshift, seeded; the only randomness in sim
```

- Marker components (`Player`, `Enemy`, `PlayerBullet`, later `EnemyBullet`, `Debris`, `Star`) use `#[require(Pos, PrevPos, Vel, ...)]` so a spawn site can't forget one.
- Per-kind numbers (speed, radius, HP, cost, first wave) live in one table in `tuning.rs`, looked up by `EnemyKind`. Behaviour is one exhaustive `match` on the kind, never scattered `if kind == ...` checks.
- Collisions are brute-force circle overlaps on `Radius`. An enemy in `Warmup` neither moves nor deals contact damage, but can be shot.
- `Intent` holds **levels only**: held booleans and current vectors, never `just_pressed` edges. Input runs in `Update` and sim runs in `FixedUpdate`, so an edge can be seen zero times or twice. Sim keeps any previous-step state it needs (for example, last step's `shift`, to detect the dash release) and measures charge time in fixed steps.
- Exactly one writer fills `Intent`: the input system, or the autoplay bot when that is on. Tests set it directly.
- `SimEvent` is one `Message` enum for discrete happenings (shot fired, hit, kill with `unseen`, dash, player hurt, wave start). View uses it for one-shot sounds and effects only.

## View rules

- `On<Add<Player>>`, `On<Add<Enemy>>` and similar observers insert `Sprite` and `Transform` on sim entities. Sim never inserts them.
- One sync system writes `Transform` from `PrevPos.lerp(Pos, Time<Fixed>::overstep_fraction())`, so motion stays smooth at any display rate. It is the only writer of translation. Juice such as shake goes on the camera, not on entity transforms.
- Textures (soft circle, ship triangle) are `Image`s generated at `Startup` into a `Textures` resource.
- Camera: `Camera2d`, `Projection::from(OrthographicProjection { scaling_mode: ScalingMode::AutoMin { min_width: 1280.0, min_height: 720.0 }, ..OrthographicProjection::default_2d() })`, black clear colour, `Bloom` (which requires `Hdr`).
- Audio: no `AudioPlayer` exists before the title click.

## Bevy 0.20.1 API facts (checked against the v0.20.1 source)

| Need                    | 0.20.1 name                                                                                          |
| ----------------------- | ---------------------------------------------------------------------------------------------------- |
| bloom                   | `bevy::post_process::bloom::Bloom`; it has `#[require(Hdr)]`. Example: `examples/2d/bloom_2d.rs`      |
| HDR marker              | `bevy::camera::Hdr`                                                                                  |
| camera scaling          | `bevy::camera::ScalingMode::AutoMin { min_width, min_height }` inside `OrthographicProjection`        |
| audio from bytes        | `AudioSource { bytes: Arc<[u8]> }` (WAV needs the `wav` feature)                                     |
| sink control            | trait `AudioSinkPlayback`: `set_speed(&self, f32)`, `set_volume(&mut self, Volume::Linear(f32))`       |
| window on web           | `Window { canvas: Some("#bevy".into()), fit_canvas_to_parent: true, prevent_default_event_handling: true, .. }` |
| focus                   | message `bevy::window::WindowFocused { window, focused }`                                            |
| screenshot              | `commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path))` from `bevy::render::view::screenshot` |
| states                  | `init_state::<S>()`, `add_sub_state::<S>()`, `#[source(Parent = Parent::Variant)]`, `DespawnOnExit(S)` |
| observers               | `app.add_observer(fn)`, `fn f(add: On<Add<T>>, ..)`, entity in `add.entity`                          |
| buffered events         | `#[derive(Message)]`, `app.add_message::<M>()`, `MessageWriter<M>::write`, `MessageReader<M>`         |
| headless time stepping  | `TimeUpdateStrategy::ManualDuration(Duration::from_micros(15625))`: one fixed step per `app.update()`  |
| cursor to world         | `Camera::viewport_to_world_2d(&GlobalTransform, Vec2)`                                               |

The 2D feature group already includes `webgl2` and `default_font`. Wasm adds only `web`.

## Autoplay harness (native, `dev` feature only)

Setting `REDSHIFT_AUTOPLAY=<dir>` turns `cargo run --features dev` into a scripted run:

- The bot is the only writer of `Intent` (the input system stands down). It orbits the arena centre, aims at the nearest enemy, holds fire, and restarts from Title and GameOver on its own.
- It saves `<dir>/frame-<n>.png` at each frame in `REDSHIFT_SHOTS` (comma list, default `60,180,360`) and exits after the last screenshot is on disk.
- `REDSHIFT_SEED` sets the sim seed; the default is fixed, so two runs match.

Agents read the PNGs to check visual work. The repo `verify` skill drives this harness.

## Web

- `web/index.html` holds the canvas `#bevy` and a "loading…" line. It also has a small inline script, run before the wasm loads, that wraps the `AudioContext` constructor to record each instance in `window.__redshiftAudio` and resume all of them on the first pointer or key event. Browsers create an `AudioContext` made before any user gesture in the `suspended` state, and Bevy opens audio output at startup. The recorded list also lets a test read each context's `state`.
- `scripts/build-web.sh` builds with `--profile wasm-release`, runs `wasm-bindgen --target web`, runs `wasm-opt -Oz` when it is installed, copies `index.html` into `dist/`, and zips `dist/` (with `index.html` at the zip root) into `redshift-web.zip`.
