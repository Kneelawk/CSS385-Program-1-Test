use crate::button::{ButtonEvent, button};
use crate::state::GameState;
use bevy::prelude::*;

const CONTINUE_NAME: &str = "continue";
const QUIT_NAME: &str = "quit";

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
struct PauseMenu;

pub fn pause_menu_plugin(app: &mut App) {
    app.add_systems(Update, (escape_pause, continue_clicked, quit_clicked))
        .add_systems(OnEnter(GameState::Paused), spawn_menu)
        .add_systems(OnExit(GameState::Paused), despawn::<PauseMenu>);
}

fn spawn_menu(mut cmd: Commands, asset_server: Res<AssetServer>) {
    cmd.spawn((
        PauseMenu,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(100.0), Val::Px(50.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.75)),
            children![
                (
                    Text::new("Paused"),
                    Node::default(),
                    TextFont {
                        font: asset_server.load("fonts/FiraSans-Regular.ttf"),
                        font_size: 36.0,
                        ..default()
                    }
                ),
                button(
                    &asset_server,
                    Text::new("Continue"),
                    CONTINUE_NAME,
                    default()
                ),
                button(&asset_server, Text::new("Quit"), QUIT_NAME, default()),
            ]
        )],
    ));
}

fn despawn<T: Component>(query: Query<Entity, With<T>>, mut cmd: Commands) {
    for e in query {
        cmd.entity(e).despawn();
    }
}

fn escape_pause(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(!**state);
    }
}

fn continue_clicked(
    mut event: EventReader<ButtonEvent>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if let Some(button_event) = event.read().next()
        && button_event.name == CONTINUE_NAME
    {
        next_state.set(GameState::Playing);
    }
    event.clear();
}

fn quit_clicked(mut event: EventReader<ButtonEvent>, mut quit: EventWriter<AppExit>) {
    if let Some(button_event) = event.read().next()
        && button_event.name == QUIT_NAME
    {
        quit.write(AppExit::Success);
    }
    event.clear();
}
