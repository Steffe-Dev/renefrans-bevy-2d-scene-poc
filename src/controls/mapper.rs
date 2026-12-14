use bevy::prelude::*;

const GAMEPAD_JITTER: f32 = 0.01;

#[derive(Resource, Debug, Default)]
pub struct Controls {
    move_up: bool,
    move_down: bool,
    move_left: bool,
    move_right: bool,
    attack: bool,
    jump: bool,
}

impl Controls {
    pub fn move_up(&self) -> bool {
        self.move_up
    }

    pub fn move_down(&self) -> bool {
        self.move_down
    }

    pub fn move_left(&self) -> bool {
        self.move_left
    }

    pub fn move_right(&self) -> bool {
        self.move_right
    }

    pub fn attack(&self) -> bool {
        self.attack
    }

    pub fn jump(&self) -> bool {
        self.jump
    }
}

pub fn capture_input(
    mut controls: ResMut<Controls>,
    gamepads: Query<&Gamepad>,
    input: Res<ButtonInput<KeyCode>>,
) {
    if let Some(p1_ready) = gamepads.iter().next() {
        if let Some(left_stick_x) = p1_ready.get(GamepadAxis::LeftStickX) {
            controls.move_right = left_stick_x > GAMEPAD_JITTER;
            controls.move_left = left_stick_x < -GAMEPAD_JITTER;
        }
        if let Some(left_stick_y) = p1_ready.get(GamepadAxis::LeftStickY) {
            controls.move_up = left_stick_y > GAMEPAD_JITTER;
            controls.move_down = left_stick_y < -GAMEPAD_JITTER;
        }

        controls.jump = p1_ready.just_pressed(GamepadButton::South);

        controls.attack = p1_ready.just_pressed(GamepadButton::West);
    }
    // } else {
    controls.move_right = input.pressed(KeyCode::ArrowRight);
    controls.move_left = input.pressed(KeyCode::ArrowLeft);
    controls.move_up = input.pressed(KeyCode::ArrowUp);
    controls.move_down = input.pressed(KeyCode::ArrowDown);
    controls.jump = input.just_pressed(KeyCode::Space);
    controls.attack = input.just_pressed(KeyCode::KeyA);
    // }

    // println!("{controls:?}");
}
