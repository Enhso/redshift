//! Presentation: camera, textures, sprites, interpolation, input, audio, UI.

use bevy::{
    asset::RenderAssetUsages,
    audio::AudioSource,
    camera::{OrthographicProjection, ScalingMode},
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::sim::{Enemy, Intent, Player, Pos, PrevPos};
use crate::state::AppState;
use crate::synth;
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
            .add_systems(
                Update,
                (
                    read_input,
                    title_click.run_if(in_state(AppState::Title)),
                    sync_transforms,
                ),
            )
            .add_observer(attach_player)
            .add_observer(attach_enemy);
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

fn attach_enemy(add: On<Add<Enemy>>, tex: Res<Textures>, mut commands: Commands) {
    commands.entity(add.entity).insert((
        Sprite {
            image: tex.circle.clone(),
            // Above 1.0 so a screenshot shows whether bloom works.
            color: Color::srgb(6.0, 1.2, 1.0),
            custom_size: Some(Vec2::splat(ENEMY_RADIUS * 3.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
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

fn read_input(keys: Res<ButtonInput<KeyCode>>, mut intent: ResMut<Intent>) {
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
}

fn spawn_title(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            DespawnOnExit(AppState::Title),
        ))
        .with_child(Text::new("Click to begin"));
}

fn title_click(
    mouse: Res<ButtonInput<MouseButton>>,
    mut next: ResMut<NextState<AppState>>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut commands: Commands,
) {
    if mouse.just_pressed(MouseButton::Left) {
        next.set(AppState::Playing);
        let tone = sources.add(AudioSource {
            bytes: synth::test_tone().into(),
        });
        commands.spawn((AudioPlayer::new(tone), PlaybackSettings::DESPAWN));
    }
}
