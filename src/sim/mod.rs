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

/// Unit vector, player only.
#[derive(Component, Clone, Copy)]
pub struct Facing(pub Vec2);
impl Default for Facing {
    fn default() -> Self {
        Self(Vec2::Y)
    }
}
#[derive(Component, Clone, Copy)]
pub struct Hp(pub u8);
/// Seconds left, player only.
#[derive(Component, Clone, Copy, Default)]
pub struct Invuln(pub f32);
/// Seconds left, bullets and debris.
#[derive(Component, Clone, Copy)]
pub struct Life(pub f32);
/// Seconds an enemy stays still after spawning.
#[derive(Component, Clone, Copy, Default)]
pub struct Warmup(pub f32);
/// Seconds until the player may fire again.
#[derive(Component, Clone, Copy, Default)]
struct Gun(f32);

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Drifter, // Diver, Gunner, Ghost arrive in M4
}

#[derive(Component)]
#[require(Pos, PrevPos, Vel, Facing, Invuln, Gun)]
pub struct Player;
#[derive(Component)]
#[require(Pos, PrevPos, Vel, Warmup)]
pub struct Enemy;
#[derive(Component)]
#[require(Pos, PrevPos, Vel)]
pub struct PlayerBullet;

/// Levels only: held vectors and booleans, never edges.
#[derive(Resource, Default)]
pub struct Intent {
    pub mv: Vec2,
    /// World point.
    pub aim: Vec2,
    pub fire: bool,
}

/// The only randomness in sim: a seeded xorshift64.
#[derive(Resource)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    /// Uniform in [0, 1).
    pub fn f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u32 << 24) as f32
    }
}

/// Discrete happenings, for view's one-shot sounds and effects.
#[derive(Message, Clone, Copy, Debug)]
#[allow(dead_code)] // read from M3
pub enum SimEvent {
    Fired,
    Killed { pos: Vec2 },
    PlayerHurt { hp: u8 },
}

/// Present: the refill spawner stands down (tests place their own enemies).
#[derive(Resource)]
pub(crate) struct NoRefill;

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .add_sub_state::<Pause>()
            .init_resource::<Intent>()
            .insert_resource(Rng::new(DEFAULT_SEED))
            .add_message::<SimEvent>()
            .add_systems(OnEnter(AppState::Playing), spawn_run)
            .add_systems(
                FixedUpdate,
                (
                    store_prev,
                    steer_player,
                    face_player,
                    fire,
                    steer_enemies,
                    tick_invuln,
                    integrate,
                    clamp_player,
                    expire_bullets,
                    refill.run_if(not(resource_exists::<NoRefill>)),
                    shoot_enemies,
                    hurt_player,
                    check_death,
                )
                    .chain()
                    .run_if(in_state(Pause::Running)),
            );
    }
}

fn spawn_run(mut commands: Commands) {
    commands.spawn((
        Player,
        Radius(PLAYER_RADIUS),
        Hp(PLAYER_HP),
        DespawnOnExit(AppState::Playing),
    ));
}

pub(crate) fn spawn_enemy(commands: &mut Commands, kind: EnemyKind, at: Vec2, warmup: f32) {
    let stats = enemy_stats(kind);
    commands.spawn((
        Enemy,
        kind,
        Pos(at),
        PrevPos(at),
        Radius(stats.radius),
        Hp(stats.hp),
        Warmup(warmup),
        DespawnOnExit(AppState::Playing),
    ));
}

fn store_prev(mut q: Query<(&Pos, &mut PrevPos)>) {
    for (pos, mut prev) in &mut q {
        prev.0 = pos.0;
    }
}

fn steer_player(time: Res<Time>, intent: Res<Intent>, mut q: Query<&mut Vel, With<Player>>) {
    let dt = time.delta_secs();
    for mut vel in &mut q {
        vel.0 += intent.mv.normalize_or_zero() * PLAYER_ACCEL * dt;
        let drag = vel.0 * PLAYER_DRAG * dt;
        vel.0 -= drag;
    }
}

fn face_player(intent: Res<Intent>, mut q: Query<(&Pos, &mut Facing), With<Player>>) {
    for (pos, mut facing) in &mut q {
        let to_aim = intent.aim - pos.0;
        if to_aim != Vec2::ZERO {
            facing.0 = to_aim.normalize();
        }
    }
}

fn fire(
    time: Res<Time>,
    intent: Res<Intent>,
    mut players: Query<(&Pos, &Facing, &mut Gun), With<Player>>,
    mut commands: Commands,
    mut events: MessageWriter<SimEvent>,
) {
    for (pos, facing, mut gun) in &mut players {
        gun.0 = (gun.0 - time.delta_secs()).max(0.0);
        if intent.fire && gun.0 == 0.0 {
            gun.0 = 1.0 / FIRE_RATE;
            let at = pos.0 + facing.0 * PLAYER_RADIUS;
            commands.spawn((
                PlayerBullet,
                Pos(at),
                PrevPos(at),
                Vel(facing.0 * BULLET_SPEED),
                Radius(BULLET_RADIUS),
                Life(BULLET_LIFE),
                DespawnOnExit(AppState::Playing),
            ));
            events.write(SimEvent::Fired);
        }
    }
}

fn steer_enemies(
    time: Res<Time>,
    player: Single<&Pos, With<Player>>,
    mut enemies: Query<(&Pos, &mut Vel, &EnemyKind, &mut Warmup), With<Enemy>>,
) {
    for (pos, mut vel, kind, mut warmup) in &mut enemies {
        if warmup.0 > 0.0 {
            warmup.0 = (warmup.0 - time.delta_secs()).max(0.0);
            vel.0 = Vec2::ZERO;
            continue;
        }
        let to_player = player.0 - pos.0;
        vel.0 = match kind {
            EnemyKind::Drifter => to_player.normalize_or_zero() * enemy_stats(*kind).speed,
        };
    }
}

fn tick_invuln(time: Res<Time>, mut q: Query<&mut Invuln>) {
    for mut invuln in &mut q {
        invuln.0 = (invuln.0 - time.delta_secs()).max(0.0);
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

fn expire_bullets(
    time: Res<Time>,
    mut q: Query<(Entity, &Pos, &mut Life), With<PlayerBullet>>,
    mut commands: Commands,
) {
    let half = Vec2::new(ARENA_W, ARENA_H) / 2.0;
    for (e, pos, mut life) in &mut q {
        life.0 -= time.delta_secs();
        if life.0 <= 0.0 || pos.0.abs().cmpgt(half).any() {
            commands.entity(e).despawn();
        }
    }
}

/// A random point on the arena edge, inset so the enemy is fully inside.
fn edge_point(rng: &mut Rng, radius: f32) -> Vec2 {
    let half = Vec2::new(ARENA_W, ARENA_H) / 2.0;
    let along = rng.f32() * 2.0 - 1.0;
    let side = if rng.f32() < 0.5 { -1.0 } else { 1.0 };
    let p = if rng.f32() < ARENA_W / (ARENA_W + ARENA_H) {
        Vec2::new(along, side) * half
    } else {
        Vec2::new(side, along) * half
    };
    p.clamp(-half + Vec2::splat(radius), half - Vec2::splat(radius))
}

/// Stand-in for the M4 wave director.
fn refill(enemies: Query<(), With<Enemy>>, mut rng: ResMut<Rng>, mut commands: Commands) {
    if !enemies.is_empty() {
        return;
    }
    for _ in 0..REFILL_COUNT {
        let kind = EnemyKind::Drifter;
        let at = edge_point(&mut rng, enemy_stats(kind).radius);
        spawn_enemy(&mut commands, kind, at, SPAWN_WARNING_SECS);
    }
}

fn overlaps(a: (&Pos, &Radius), b: (&Pos, &Radius)) -> bool {
    a.0.0.distance_squared(b.0.0) <= (a.1.0 + b.1.0).powi(2)
}

fn shoot_enemies(
    bullets: Query<(Entity, &Pos, &Radius), With<PlayerBullet>>,
    mut enemies: Query<(Entity, &Pos, &Radius, &mut Hp), With<Enemy>>,
    mut commands: Commands,
    mut events: MessageWriter<SimEvent>,
) {
    for (bullet, bpos, brad) in &bullets {
        for (enemy, epos, erad, mut hp) in &mut enemies {
            if hp.0 == 0 || !overlaps((bpos, brad), (epos, erad)) {
                continue;
            }
            hp.0 -= 1;
            commands.entity(bullet).despawn();
            if hp.0 == 0 {
                commands.entity(enemy).despawn();
                events.write(SimEvent::Killed { pos: epos.0 });
            }
            break;
        }
    }
}

fn hurt_player(
    mut player: Single<(&Pos, &Radius, &mut Hp, &mut Invuln), With<Player>>,
    enemies: Query<(&Pos, &Radius, &Warmup), With<Enemy>>,
    mut events: MessageWriter<SimEvent>,
) {
    let (pos, radius, hp, invuln) = &mut *player;
    if invuln.0 > 0.0 {
        return;
    }
    let touched = enemies
        .iter()
        .any(|(p, r, warmup)| warmup.0 == 0.0 && overlaps((pos, radius), (p, r)));
    if touched {
        hp.0 = hp.0.saturating_sub(1);
        invuln.0 = PLAYER_INVULN_SECS;
        events.write(SimEvent::PlayerHurt { hp: hp.0 });
    }
}

fn check_death(player: Single<&Hp, With<Player>>, mut next: ResMut<NextState<AppState>>) {
    if player.0 == 0 {
        next.set(AppState::GameOver);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    const DT: f32 = 1.0 / 64.0;

    /// A run in progress with no refill spawner and no enemies.
    fn new_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin, SimPlugin))
            .insert_resource(NoRefill)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
                15625,
            )));
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Playing);
        app.update(); // state transition + spawn
        app.update();
        app
    }

    fn steps(app: &mut App, n: u32) {
        for _ in 0..n {
            app.update();
        }
    }

    fn enemy_at(app: &mut App, at: Vec2, warmup: f32) {
        let mut commands = app.world_mut().commands();
        spawn_enemy(&mut commands, EnemyKind::Drifter, at, warmup);
        app.world_mut().flush();
    }

    fn player<T: Component + Copy>(app: &mut App) -> T {
        *app.world_mut()
            .query_filtered::<&T, With<Player>>()
            .single(app.world())
            .unwrap()
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<(), With<T>>()
            .iter(app.world())
            .count()
    }

    fn state(app: &App) -> AppState {
        *app.world().resource::<State<AppState>>().get()
    }

    #[test]
    fn player_glides_with_inertia_and_enemy_in_warmup_stays() {
        let mut app = new_app();
        enemy_at(&mut app, Vec2::new(300.0, 120.0), 99.0);
        let p0 = player::<Pos>(&mut app).0;
        app.world_mut().resource_mut::<Intent>().mv = Vec2::X;
        const N: u32 = 32;
        steps(&mut app, N);
        let dx = player::<Pos>(&mut app).0.x - p0.x;
        assert!(dx > 0.0 && dx < N as f32 * PLAYER_MAX_SPEED * DT, "dx={dx}");
        let speed = player::<Vel>(&mut app).0.x;
        assert!(speed > 0.5 * PLAYER_MAX_SPEED && speed < PLAYER_MAX_SPEED);

        app.world_mut().resource_mut::<Intent>().mv = Vec2::ZERO;
        steps(&mut app, 4);
        assert!(player::<Vel>(&mut app).0.x > 0.0, "keeps gliding");
        steps(&mut app, 300);
        assert!(player::<Vel>(&mut app).0.length() < 1.0, "comes to rest");

        let e = app
            .world_mut()
            .query_filtered::<&Pos, With<Enemy>>()
            .single(app.world())
            .unwrap()
            .0;
        assert_eq!(e, Vec2::new(300.0, 120.0));
    }

    #[test]
    fn holding_right_stays_inside_arena() {
        let mut app = new_app();
        app.world_mut().resource_mut::<Intent>().mv = Vec2::X;
        steps(&mut app, 400);
        let x = player::<Pos>(&mut app).0.x;
        let limit = ARENA_W / 2.0 - PLAYER_RADIUS;
        assert!(x <= limit && x > limit - 1.0, "x={x}");
    }

    #[test]
    fn third_contact_ends_the_run_but_two_do_not() {
        let mut app = new_app();
        enemy_at(&mut app, Vec2::ZERO, 0.0);
        let hp = |app: &mut App| player::<Hp>(app).0;
        let mut seen = vec![];
        for _ in 0..400 {
            app.update();
            if state(&app) == AppState::GameOver {
                break;
            }
            if seen.last() != Some(&hp(&mut app)) {
                seen.push(hp(&mut app));
            }
        }
        assert_eq!(seen, [2, 1, 0], "one hp lost per contact");
        assert_eq!(state(&app), AppState::GameOver);

        // Two contacts leave the player alive.
        let mut app = new_app();
        enemy_at(&mut app, Vec2::ZERO, 0.0);
        steps(&mut app, 64 + 30);
        assert_eq!(hp(&mut app), 1);
        assert_eq!(state(&app), AppState::Playing);
    }

    #[test]
    fn warming_enemy_does_not_hurt() {
        let mut app = new_app();
        enemy_at(&mut app, Vec2::ZERO, SPAWN_WARNING_SECS);
        steps(&mut app, 30);
        assert_eq!(player::<Hp>(&mut app).0, PLAYER_HP);
    }

    #[test]
    fn bullet_kills_drifter() {
        let mut app = new_app();
        enemy_at(&mut app, Vec2::new(150.0, 0.0), 99.0);
        {
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.aim = Vec2::new(1000.0, 0.0);
            intent.fire = true;
        }
        steps(&mut app, 30);
        assert_eq!(count::<Enemy>(&mut app), 0);
        assert_eq!(player::<Hp>(&mut app).0, PLAYER_HP);
    }

    #[test]
    fn bullets_despawn_when_they_leave() {
        let mut app = new_app();
        {
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.aim = Vec2::new(1000.0, 0.0);
            intent.fire = true;
        }
        steps(&mut app, 20);
        assert!(count::<PlayerBullet>(&mut app) > 0);
        app.world_mut().resource_mut::<Intent>().fire = false;
        steps(&mut app, 80);
        assert_eq!(count::<PlayerBullet>(&mut app), 0);
    }

    #[test]
    fn refill_spawns_four_seeded_edge_drifters() {
        let mut app = new_app();
        app.world_mut().remove_resource::<NoRefill>();
        steps(&mut app, 2);
        assert_eq!(count::<Enemy>(&mut app), REFILL_COUNT as usize);
        let half = Vec2::new(ARENA_W, ARENA_H) / 2.0;
        for pos in app
            .world_mut()
            .query_filtered::<&Pos, With<Enemy>>()
            .iter(app.world())
        {
            let r = enemy_stats(EnemyKind::Drifter).radius;
            assert!(pos.0.abs().cmple(half).all());
            assert!(
                pos.0.abs().cmpge(half - Vec2::splat(r)).any(),
                "on the edge"
            );
        }
    }
}
