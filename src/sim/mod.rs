//! Game rules. Never touches Transform, Sprite, audio or UI.

use bevy::prelude::*;

use crate::state::{AppState, Pause};
use crate::tuning::*;

#[derive(Component, Clone, Copy, Default)]
pub struct Pos(pub Vec2);
/// Pos at the start of the last fixed step.
#[derive(Component, Clone, Copy, Default)]
pub struct PrevPos(pub Vec2);
#[derive(Component, Clone, Copy, Default)]
pub struct Vel(pub Vec2);
#[derive(Component, Clone, Copy)]
pub struct Radius(pub f32);

#[derive(Component)]
#[require(Pos, PrevPos, Vel)]
pub struct Player;
#[derive(Component)]
#[require(Pos, PrevPos, Vel)]
pub struct Enemy;

/// Levels only: held vectors and booleans, never edges.
#[derive(Resource, Default)]
pub struct Intent {
    pub mv: Vec2,
}

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .add_sub_state::<Pause>()
            .init_resource::<Intent>()
            .add_systems(OnEnter(AppState::Playing), spawn_run)
            .add_systems(
                FixedUpdate,
                (store_prev, steer_player, integrate, clamp_player)
                    .chain()
                    .run_if(in_state(Pause::Running)),
            );
    }
}

fn spawn_run(mut commands: Commands) {
    commands.spawn((
        Player,
        Radius(PLAYER_RADIUS),
        DespawnOnExit(AppState::Playing),
    ));
    let at = Vec2::new(300.0, 120.0);
    commands.spawn((
        Enemy,
        Pos(at),
        PrevPos(at),
        Radius(ENEMY_RADIUS),
        DespawnOnExit(AppState::Playing),
    ));
}

fn store_prev(mut q: Query<(&Pos, &mut PrevPos)>) {
    for (pos, mut prev) in &mut q {
        prev.0 = pos.0;
    }
}

fn steer_player(intent: Res<Intent>, mut q: Query<&mut Vel, With<Player>>) {
    for mut vel in &mut q {
        vel.0 = intent.mv.normalize_or_zero() * PLAYER_MAX_SPEED;
    }
}

fn integrate(time: Res<Time>, mut q: Query<(&mut Pos, &Vel)>) {
    for (mut pos, vel) in &mut q {
        pos.0 += vel.0 * time.delta_secs();
    }
}

fn clamp_player(mut q: Query<(&mut Pos, &Radius), With<Player>>) {
    let half = Vec2::new(ARENA_W, ARENA_H) / 2.0;
    for (mut pos, r) in &mut q {
        pos.0 = pos
            .0
            .clamp(-half + Vec2::splat(r.0), half - Vec2::splat(r.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    const DT: f32 = 1.0 / 64.0;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, SimPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
                15625,
            )));
        app
    }

    fn pos_of<T: Component>(app: &mut App) -> Vec2 {
        app.world_mut()
            .query_filtered::<&Pos, With<T>>()
            .single(app.world())
            .unwrap()
            .0
    }

    #[test]
    fn player_moves_right_and_enemy_stays() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update(); // state transition + spawn
        app.update();
        let (p0, e0) = (pos_of::<Player>(&mut app), pos_of::<Enemy>(&mut app));
        app.world_mut().resource_mut::<Intent>().mv = Vec2::X;
        const N: u32 = 32;
        for _ in 0..N {
            app.update();
        }
        let dx = pos_of::<Player>(&mut app).x - p0.x;
        let expect = N as f32 * PLAYER_MAX_SPEED * DT;
        assert!(
            (dx - expect).abs() < PLAYER_MAX_SPEED * DT * 1.5,
            "dx={dx} expect={expect}"
        );
        assert_eq!(pos_of::<Enemy>(&mut app), e0);
    }
}
