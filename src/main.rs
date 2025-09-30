mod cylinder;
mod simple_setup;
mod state;

use crate::cylinder::cylinder_plugin;
use crate::simple_setup::simple_setup_plugin;
use crate::state::game_state_plugin;
use bevy::prelude::*;

fn main() -> AppExit {
    App::new()
        .add_plugins((
            DefaultPlugins,
            game_state_plugin,
            simple_setup_plugin,
            cylinder_plugin,
        ))
        .run()
}
