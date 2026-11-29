//! Every tunable constant.

use crate::sim::EnemyKind;

pub const ARENA_W: f32 = 1280.0;
pub const ARENA_H: f32 = 720.0;

pub const PLAYER_MAX_SPEED: f32 = 320.0;
pub const PLAYER_ACCEL: f32 = 1800.0;
/// Linear drag, so terminal speed under full thrust is `PLAYER_MAX_SPEED`.
pub const PLAYER_DRAG: f32 = PLAYER_ACCEL / PLAYER_MAX_SPEED;
pub const PLAYER_RADIUS: f32 = 14.0;
pub const PLAYER_HP: u8 = 3;
pub const PLAYER_INVULN_SECS: f32 = 1.0;

pub const FIRE_RATE: f32 = 8.0;
pub const BULLET_SPEED: f32 = 900.0;
pub const BULLET_LIFE: f32 = 1.2;
pub const BULLET_RADIUS: f32 = 4.0;

pub const SPAWN_WARNING_SECS: f32 = 0.6;
/// Until the wave director exists: this many enemies whenever none are alive.
pub const REFILL_COUNT: u32 = 4;

pub const GAME_OVER_CLICK_DELAY_SECS: f32 = 0.6;

pub const DEFAULT_SEED: u64 = 0x5EED_5EED;

pub struct EnemyStats {
    pub speed: f32,
    pub hp: u8,
    pub radius: f32,
}

pub fn enemy_stats(kind: EnemyKind) -> EnemyStats {
    match kind {
        EnemyKind::Drifter => EnemyStats {
            speed: 90.0,
            hp: 1,
            radius: 12.0,
        },
    }
}
