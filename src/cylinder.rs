use crate::state::GameState;
use bevy::prelude::ops::*;
use bevy::prelude::*;

#[derive(Debug, Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Component, Reflect)]
pub struct MyMoveComponent;

pub fn cylinder_plugin(app: &mut App) {
    app.add_systems(Startup, setup_cylinder)
        .add_systems(Update, move_cylinder.run_if(in_state(GameState::Playing)));
}

fn setup_cylinder(
    mut cmd: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // holds both scene & initialization code :/

    cmd.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.5f32, 2f32))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::default(),
        MyMoveComponent,
    ));
}

fn move_cylinder(mut query: Query<&mut Transform, With<MyMoveComponent>>, time: Res<Time>) {
    for mut transform in &mut query {
        transform.translation.y = sin(time.elapsed_secs_wrapped());
    }
}
