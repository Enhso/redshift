#[cfg(feature = "dev")]
mod autoplay;
mod sim;
mod state;
mod synth;
mod tuning;
mod view;

use bevy::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Redshift".into(),
            resolution: (tuning::ARENA_W as u32, tuning::ARENA_H as u32).into(),
            canvas: Some("#bevy".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    }))
    .add_plugins((sim::SimPlugin, view::ViewPlugin));
    #[cfg(feature = "dev")]
    if let Some(autoplay) = autoplay::AutoplayPlugin::from_env() {
        app.add_plugins(autoplay);
    }
    app.run();
}
