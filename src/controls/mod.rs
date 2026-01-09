use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
        mouse::MouseMotion,
    },
    prelude::*,
};

#[derive(Component)]
#[require(Camera3d, Transform)]
pub struct ControlledCamera;

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update_rotation, update_position));
    }
}

// #[derive(Component, Default)]
// struct LocalCameraVelocity(Vec3);
//
// fn update_velocity(
//     mut camera: Single<&mut LocalCameraVelocity, With<ControlledCamera>>,
//     mut keyboard_events: MessageReader<KeyboardInput>,
// ) {
//     for k in keyboard_events.read() {
//         if k.repeat {
//             continue;
//         }
//         let mut t = match k.logical_key {
//             Key::ArrowUp => Vec3::X,
//             Key::ArrowDown => Vec3::NEG_X,
//             Key::ArrowLeft => Vec3::NEG_Z,
//             Key::ArrowRight => Vec3::Z,
//             _ => continue,
//         };
//         t += match k.state {
//             ButtonState::Pressed => 1.0,
//             ButtonState::Released => -1.0,
//         };
//         camera.0 += t;
//         camera.0 = camera.0.round();
//     }
// }

fn update_rotation(
    mut camera: Single<&mut Transform, With<ControlledCamera>>,
    mut mouse_moves: MessageReader<MouseMotion>,
) {
    const ROT_FACTOR: f32 = -0.0003;
    for motion in mouse_moves.read() {
        camera.rotate_local(Quat::from_axis_angle(Vec3::Y, motion.delta.x * ROT_FACTOR));
        camera.rotation = camera.rotation.normalize();
        let local_x = camera.local_x();
        camera.rotate_local(Quat::from_axis_angle(
            local_x.into(),
            motion.delta.y * ROT_FACTOR,
        ));
        camera.rotation = camera.rotation.normalize();
    }
}

fn update_position(
    mut camera: Single<&mut Transform, With<ControlledCamera>>,
    time: Res<Time>,
    keyboard_state: Res<ButtonInput<KeyCode>>,
) {
    const FACTOR: f32 = 1.0;
    let factor = FACTOR * time.delta_secs_f64() as f32;

    let mut v = Vec3::ZERO;
    if keyboard_state.pressed(KeyCode::Space) {
        v.y += 1.0;
    }
    if keyboard_state.pressed(KeyCode::ArrowUp) || keyboard_state.pressed(KeyCode::KeyW) {
        v.z -= 1.0;
    }
    if keyboard_state.pressed(KeyCode::ArrowDown) || keyboard_state.pressed(KeyCode::KeyS) {
        v.z += 1.0;
    }
    if keyboard_state.pressed(KeyCode::ArrowRight) || keyboard_state.pressed(KeyCode::KeyD) {
        v.x += 1.0;
    }
    if keyboard_state.pressed(KeyCode::ArrowLeft) || keyboard_state.pressed(KeyCode::KeyA) {
        v.x -= 1.0;
    }
    v = camera.rotation.mul_vec3(v);

    camera.translation += v * factor;
    println!("camera transform after position update: {:?}", *camera);
}
