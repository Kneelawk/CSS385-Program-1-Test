use bevy::prelude::*;
use std::f32::consts::PI;

pub fn simple_setup_plugin(app: &mut App) {
    app.add_systems(Startup, setup);
}

fn setup(mut cmd: Commands) {
    // setup simple scene stuff

    cmd.spawn((
        DirectionalLight::default(),
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            PI * 2.0 / 3.0,
            PI / 8.0,
            0.0,
        )),
    ));

    cmd.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, -8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
