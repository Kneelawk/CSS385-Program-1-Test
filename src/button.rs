use bevy::prelude::*;

// based on https://bevy.org/examples/ui-user-interface/button/

#[derive(Debug, Default, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Event, Reflect)]
pub struct ButtonEvent {
    pub name: String,
}

#[derive(Debug, Default, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
struct ButtonData {
    pub name: String,
}

pub struct ButtonOptions {
    width: Val,
    height: Val,
}

impl Default for ButtonOptions {
    fn default() -> Self {
        Self {
            width: Val::Px(150.0),
            height: Val::Px(50.0),
        }
    }
}

pub fn button_plugin(app: &mut App) {
    app.add_event::<ButtonEvent>()
        .add_systems(PreUpdate, button_send_events);
}

pub fn button<T: ToString>(
    asset_server: &AssetServer,
    text: Text,
    name: T,
    opts: ButtonOptions,
) -> impl Bundle + use<T> {
    let ButtonOptions { width, height } = opts;

    (
        Button,
        ButtonData {
            name: name.to_string(),
        },
        Node {
            width,
            height,
            border: UiRect::all(Val::Px(1.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            margin: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.05, 0.05, 0.05)),
        BorderRadius::all(Val::Px(5.0)),
        BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
        children![(
            text,
            TextFont {
                font: asset_server.load("fonts/FiraSans-Regular.ttf"),
                font_size: 24.0,
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )],
    )
}

fn button_send_events(
    query: Query<(&Interaction, &ButtonData), (Changed<Interaction>, With<Button>)>,
    mut event: EventWriter<ButtonEvent>,
) {
    for (interaction, button_data) in &query {
        if let Interaction::Pressed = interaction {
            event.write(ButtonEvent {
                name: button_data.name.clone(),
            });
        }
    }
}
