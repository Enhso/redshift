//! Presentation: camera, textures, sprites, interpolation, input, audio, UI.

use bevy::{
    asset::RenderAssetUsages,
    camera::{OrthographicProjection, ScalingMode},
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};

use crate::sim::{Enemy, Facing, Intent, Invuln, Player, PlayerBullet, Pos, PrevPos, Radius};
use crate::state::AppState;
use crate::tuning::*;

#[derive(Resource)]
struct Textures {
    circle: Handle<Image>,
    ship: Handle<Image>,
}

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_camera, make_textures))
            .add_systems(OnEnter(AppState::Title), spawn_title)
            .add_systems(OnEnter(AppState::GameOver), spawn_game_over)
            .add_systems(
                Update,
                (
                    read_input.run_if(human_input),
                    title_click.run_if(in_state(AppState::Title)),
                    game_over_click.run_if(in_state(AppState::GameOver)),
                    sync_transforms,
                    orient_player,
                ),
            )
            .add_observer(attach_player)
            .add_observer(attach_enemy)
            .add_observer(attach_bullet);
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: ARENA_W,
                min_height: ARENA_H,
            },
            ..OrthographicProjection::default_2d()
        }),
        Bloom::default(),
    ));
}

fn pixels(size: u32, alpha: impl Fn(Vec2) -> f32) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            // Centre-relative coordinates in [-1, 1], y up.
            let p = Vec2::new(
                (x as f32 + 0.5) / size as f32 * 2.0 - 1.0,
                1.0 - (y as f32 + 0.5) / size as f32 * 2.0,
            );
            let a = (alpha(p).clamp(0.0, 1.0) * 255.0) as u8;
            data.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn make_textures(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let circle = pixels(64, |p| (1.0 - p.length()).max(0.0).powi(2));
    // Upward-pointing triangle: apex at (0, 1), base at y = -1.
    let ship = pixels(64, |p| {
        let half_width = (1.0 - p.y) / 4.0;
        if p.x.abs() <= half_width { 1.0 } else { 0.0 }
    });
    commands.insert_resource(Textures {
        circle: images.add(circle),
        ship: images.add(ship),
    });
}

fn attach_player(add: On<Add<Player>>, tex: Res<Textures>, mut commands: Commands) {
    commands.entity(add.entity).insert((
        Sprite {
            image: tex.ship.clone(),
            color: Color::srgb(0.7, 0.9, 1.0),
            custom_size: Some(Vec2::splat(PLAYER_RADIUS * 2.5)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
}

fn attach_enemy(
    add: On<Add<Enemy>>,
    tex: Res<Textures>,
    radii: Query<&Radius>,
    mut commands: Commands,
) {
    let radius = radii.get(add.entity).map_or(0.0, |r| r.0);
    commands.entity(add.entity).insert((
        Sprite {
            image: tex.circle.clone(),
            // Above 1.0 so a screenshot shows whether bloom works.
            color: Color::srgb(6.0, 1.2, 1.0),
            custom_size: Some(Vec2::splat(radius * 3.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
}

fn attach_bullet(add: On<Add<PlayerBullet>>, tex: Res<Textures>, mut commands: Commands) {
    commands.entity(add.entity).insert((
        Sprite {
            image: tex.circle.clone(),
            color: Color::srgb(2.0, 1.8, 0.6),
            custom_size: Some(Vec2::splat(BULLET_RADIUS * 3.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.5),
    ));
}

/// The only writer of translation.
fn sync_transforms(time: Res<Time<Fixed>>, mut q: Query<(&PrevPos, &Pos, &mut Transform)>) {
    let t = time.overstep_fraction();
    for (prev, pos, mut tf) in &mut q {
        let p = prev.0.lerp(pos.0, t);
        tf.translation.x = p.x;
        tf.translation.y = p.y;
    }
}

/// Autoplay's bot is the only `Intent` writer when it runs.
#[cfg(feature = "dev")]
fn human_input(bot: Option<Res<crate::autoplay::Bot>>) -> bool {
    bot.is_none()
}
#[cfg(not(feature = "dev"))]
fn human_input() -> bool {
    true
}

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut intent: ResMut<Intent>,
) {
    let axis = |neg: [KeyCode; 2], pos: [KeyCode; 2]| {
        keys.any_pressed(pos) as i8 as f32 - keys.any_pressed(neg) as i8 as f32
    };
    intent.mv = Vec2::new(
        axis(
            [KeyCode::KeyA, KeyCode::ArrowLeft],
            [KeyCode::KeyD, KeyCode::ArrowRight],
        ),
        axis(
            [KeyCode::KeyS, KeyCode::ArrowDown],
            [KeyCode::KeyW, KeyCode::ArrowUp],
        ),
    );
    intent.fire = mouse.pressed(MouseButton::Left);
    let (camera, camera_tf) = *camera;
    if let Some(world) = window
        .cursor_position()
        .and_then(|c| camera.viewport_to_world_2d(camera_tf, c).ok())
    {
        intent.aim = world;
    }
}

/// Rotate the ship to its facing, and blink it while invulnerable.
fn orient_player(mut q: Query<(&Facing, &Invuln, &mut Transform, &mut Visibility), With<Player>>) {
    for (facing, invuln, mut tf, mut vis) in &mut q {
        tf.rotation = Quat::from_rotation_z(Vec2::Y.angle_to(facing.0));
        let off = invuln.0 > 0.0 && ((invuln.0 * 12.0) as u32).is_multiple_of(2);
        *vis = if off {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

/// A full-screen column of centred text lines (text, font size).
fn menu(commands: &mut Commands, state: AppState, lines: &[(&str, f32)]) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(16),
                ..default()
            },
            DespawnOnExit(state),
        ))
        .with_children(|root| {
            for (text, size) in lines {
                root.spawn((Text::new(*text), TextFont::from_font_size(*size)));
            }
        })
        .id()
}

fn spawn_title(mut commands: Commands) {
    menu(
        &mut commands,
        AppState::Title,
        &[
            ("REDSHIFT", 96.0),
            (
                "What moves away from you is gone. Remember where it went.",
                24.0,
            ),
            ("WASD move    mouse aim    hold click to fire", 20.0),
            ("Click to begin", 32.0),
        ],
    );
}

/// Seconds of `Time` at which the game-over screen appeared.
#[derive(Component)]
struct GameOverAt(f32);

fn spawn_game_over(mut commands: Commands, time: Res<Time>) {
    let root = menu(
        &mut commands,
        AppState::GameOver,
        &[("GAME OVER", 72.0), ("Click to restart", 32.0)],
    );
    commands
        .entity(root)
        .insert(GameOverAt(time.elapsed_secs()));
}

fn title_click(mouse: Res<ButtonInput<MouseButton>>, mut next: ResMut<NextState<AppState>>) {
    if mouse.just_pressed(MouseButton::Left) {
        next.set(AppState::Playing);
    }
}

/// Clicks inside the first moments are ignored, so one held at death doesn't restart.
fn game_over_click(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    screen: Single<&GameOverAt>,
    mut next: ResMut<NextState<AppState>>,
) {
    if mouse.just_pressed(MouseButton::Left)
        && time.elapsed_secs() - screen.0 >= GAME_OVER_CLICK_DELAY_SECS
    {
        next.set(AppState::Playing);
    }
}
