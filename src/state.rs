use bevy::prelude::*;
use std::ops::Not;

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, States, Reflect)]
pub enum GameState {
    #[default]
    Playing,
    Paused,
}

impl Not for GameState {
    type Output = GameState;

    fn not(self) -> Self::Output {
        match self {
            GameState::Playing => GameState::Paused,
            GameState::Paused => GameState::Playing,
        }
    }
}

pub fn game_state_plugin(app: &mut App) {
    app.init_state::<GameState>();
}
