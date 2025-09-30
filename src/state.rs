use bevy::prelude::*;

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, States)]
pub enum GameState {
    #[default]
    Playing,
    Paused,
}

pub fn game_state_plugin(app: &mut App) {
    app.init_state::<GameState>();
}
