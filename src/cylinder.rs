use crate::state::GameState;
use bevy::prelude::ops::*;
use bevy::prelude::*;

#[derive(Debug, Default, Copy, Clone, PartialOrd, PartialEq, Component, Reflect)]
pub struct MyMoveComponent {
    time: f32,
}

pub fn cylinder_plugin(app: &mut App) {
    app.add_systems(Startup, setup_cylinder).add_systems(
        FixedUpdate,
        move_cylinder.run_if(in_state(GameState::Playing)),
    );
}

fn setup_cylinder(
    mut cmd: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // holds both scene & initialization code :/

    cmd.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.5, 2.0))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::default(),
        MyMoveComponent::default(),
    ));
}

fn move_cylinder(mut query: Query<(&mut Transform, &mut MyMoveComponent)>, time: Res<Time>) {
    for (mut transform, mut mov) in &mut query {
        mov.time += time.delta_secs();
        transform.translation.y = sin(mov.time);
    }
}
