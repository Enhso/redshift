use bevy::prelude::*;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AppState {
    #[default]
    Title,
    Playing,
    #[allow(dead_code)] // used from M1
    GameOver,
}

#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(AppState = AppState::Playing)]
pub enum Pause {
    #[default]
    Running,
    #[allow(dead_code)] // used from M5
    Paused,
}
