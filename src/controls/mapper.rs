use bevy::{
    input::gamepad::GamepadButton::{DPadDown, DPadLeft, DPadRight, DPadUp},
    prelude::*,
};

const GAMEPAD_JITTER: f32 = 0.01;

#[derive(Resource, Debug, Default)]
pub struct Controls {
    move_up: bool,
    move_down: bool,
    move_left: bool,
    move_right: bool,
    jump: bool,
    is_controller: bool,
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

    pub fn jump(&self) -> bool {
        self.jump
    }
}

#[cfg(test)]
impl Controls {
    pub fn pressing_right() -> Self {
        Self {
            move_right: true,
            ..Default::default()
        }
    }

    pub fn pressing_left() -> Self {
        Self {
            move_left: true,
            ..Default::default()
        }
    }

    pub fn holding_jump() -> Self {
        Self {
            jump: true,
            ..Default::default()
        }
    }

    pub fn pressing_both_directions() -> Self {
        Self {
            move_left: true,
            move_right: true,
            ..Default::default()
        }
    }
}

pub(crate) fn capture_input(
    mut controls: ResMut<Controls>,
    gamepads: Query<&Gamepad>,
    input: Res<ButtonInput<KeyCode>>,
) {
    if input.just_pressed(KeyCode::Tab) {
        controls.is_controller = !controls.is_controller;
    }

    if let Some(p1_ready) = gamepads.iter().next()
        && controls.is_controller
    {
        {
            register_gamepad_input(&mut controls, p1_ready);
            return;
        }
    }

    register_keyboard_input(controls, input);
}

fn register_gamepad_input(controls: &mut ResMut<Controls>, p1_ready: &Gamepad) {
    if let Some(left_stick_x) = p1_ready.get(GamepadAxis::LeftStickX) {
        controls.move_right = left_stick_x > GAMEPAD_JITTER || p1_ready.pressed(DPadRight);
        controls.move_left = left_stick_x < -GAMEPAD_JITTER || p1_ready.pressed(DPadLeft);
    }

    if let Some(left_stick_y) = p1_ready.get(GamepadAxis::LeftStickY) {
        controls.move_up = left_stick_y > GAMEPAD_JITTER || p1_ready.pressed(DPadUp);
        controls.move_down = left_stick_y < -GAMEPAD_JITTER || p1_ready.pressed(DPadDown);
    }

    controls.jump = p1_ready.pressed(GamepadButton::South);
}

fn register_keyboard_input(mut controls: ResMut<Controls>, input: Res<ButtonInput<KeyCode>>) {
    controls.move_right = input.pressed(KeyCode::ArrowRight);
    controls.move_left = input.pressed(KeyCode::ArrowLeft);
    controls.move_up = input.pressed(KeyCode::ArrowUp);
    controls.move_down = input.pressed(KeyCode::ArrowDown);
    controls.jump = input.pressed(KeyCode::Space);
}
