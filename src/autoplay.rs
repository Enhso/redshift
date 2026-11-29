//! Scripted run for agents: `REDSHIFT_AUTOPLAY=<dir> cargo run --features dev`.
//! A bot writes `Intent`, screenshots land in `<dir>`, and the app exits when they are saved.

use std::path::PathBuf;
use std::time::Duration;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;

use crate::sim::{Enemy, Intent, Player, Pos, Rng};
use crate::state::AppState;

const ORBIT_RADIUS: f32 = 220.0;

#[derive(Resource)]
pub struct Bot {
    dir: PathBuf,
    shots: Vec<u32>,
    frame: u32,
}

impl Bot {
    fn path(&self, frame: u32) -> PathBuf {
        self.dir.join(format!("frame-{frame}.png"))
    }
}

pub struct AutoplayPlugin {
    dir: PathBuf,
    shots: Vec<u32>,
    seed: Option<u64>,
}

impl AutoplayPlugin {
    /// `None` unless `REDSHIFT_AUTOPLAY` is set.
    pub fn from_env() -> Option<Self> {
        let dir = PathBuf::from(std::env::var_os("REDSHIFT_AUTOPLAY")?);
        let shots = std::env::var("REDSHIFT_SHOTS")
            .unwrap_or_else(|_| "60,180,360".into())
            .split(',')
            .map(|n| {
                n.trim()
                    .parse()
                    .expect("REDSHIFT_SHOTS: comma list of frames")
            })
            .collect();
        let seed = std::env::var("REDSHIFT_SEED")
            .ok()
            .map(|s| s.parse().expect("REDSHIFT_SEED: an integer"));
        Some(Self { dir, shots, seed })
    }
}

impl Plugin for AutoplayPlugin {
    fn build(&self, app: &mut App) {
        std::fs::create_dir_all(&self.dir).expect("create autoplay dir");
        if let Some(seed) = self.seed {
            app.insert_resource(Rng::new(seed));
        }
        app.insert_resource(Bot {
            dir: self.dir.clone(),
            shots: self.shots.clone(),
            frame: 0,
        })
        // Fixed 60 fps of game time per frame, so frame N is the same moment on every run.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
            16_667,
        )))
        .add_systems(Update, run_bot);
    }
}

fn run_bot(
    mut bot: ResMut<Bot>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut intent: ResMut<Intent>,
    player: Query<&Pos, With<Player>>,
    enemies: Query<&Pos, With<Enemy>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    bot.frame += 1;
    if *state.get() != AppState::Playing {
        next.set(AppState::Playing);
    } else if let Ok(me) = player.single() {
        // Orbit the centre, drifting back toward the orbit radius.
        let radial = me.0.normalize_or_zero();
        let tangent = radial.perp();
        let pull = (ORBIT_RADIUS - me.0.length()) / ORBIT_RADIUS;
        intent.mv = tangent + radial * pull;
        intent.aim = enemies
            .iter()
            .min_by(|a, b| {
                a.0.distance_squared(me.0)
                    .total_cmp(&b.0.distance_squared(me.0))
            })
            .map_or(me.0 + tangent, |e| e.0);
        intent.fire = true;
    }

    if bot.shots.contains(&bot.frame) {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(bot.path(bot.frame)));
    }
    let last = bot.shots.iter().max().copied().unwrap_or(0);
    if bot.frame > last && bot.shots.iter().all(|&n| bot.path(n).exists()) {
        exit.write(AppExit::Success);
    }
}
