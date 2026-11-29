# Redshift

Bevy 0.20.1 twin-stick shooter for Game Off 2026. Web build (wasm, WebGL2) on itch.io is what ships; the native Linux build is the dev loop.

- Shape (modules, states, the sim/view seam, checked Bevy 0.20 API names): `docs/ARCHITECTURE.md`. Read it before adding a system or component.
- Scope, constants, milestones, properties: `docs/BRIEF.md`.

## Commands

| Task          | Command                                                              |
| ------------- | -------------------------------------------------------------------- |
| run native    | `cargo run --features dev`                                           |
| gates         | `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` |
| web build     | `scripts/build-web.sh` → `dist/` and `redshift-web.zip`              |
| serve web     | `python3 -m http.server -d dist 8000`, then open `http://localhost:8000` |

Run every gate before each commit, plus `scripts/build-web.sh` when the change touches `src/view/` or `web/`.

## Gotchas

- The `rust-toolchain.toml` pin is load-bearing: Bevy 0.20.1 needs rustc ≥ 1.97.1.
- `wasm-bindgen-cli` must be the exact `wasm-bindgen` version in `Cargo.lock`, or binding fails with a schema mismatch. After a lockfile bump: `cargo install wasm-bindgen-cli --version <that version> --locked`.
- Bevy renames APIs every release and model training predates 0.20. Confirm a name in the v0.20.1 source or docs before writing it.
- No asset files: textures are generated as `Image`s at startup and sounds are synthesized in `src/synth.rs`.
- `dev` (dynamic linking) is native only; never pass it to the wasm build.
