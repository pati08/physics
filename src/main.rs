use bevy::{prelude::*, window::CursorOptions};

mod physics;
use physics::PhysicsPlugin;

mod controls;
use controls::ControlsPlugin;

mod display;
use display::DisplayPlugin;

use crate::{controls::ControlledCamera, display::DisplayedMesh};

fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, ControlsPlugin, DisplayPlugin, PhysicsPlugin))
        .add_systems(Startup, setup)
        .run()
}

fn setup(mut commands: Commands, mut cursor_options: Single<&mut CursorOptions>) {
    commands.spawn((ControlledCamera, Transform::from_xyz(0.0, 0.0, 5.0)));
    commands.spawn(DisplayedMesh::Sphere);
    commands.spawn((
        DisplayedMesh::Plane,
        Transform {
            translation: Vec3::new(0.0, -1.0, 0.0),
            scale: Vec3::ONE * 3.0,
            ..default()
        },
    ));
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));

    cursor_options.visible = false;
    cursor_options.grab_mode = bevy::window::CursorGrabMode::Locked;
}
