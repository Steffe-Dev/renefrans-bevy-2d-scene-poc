#[derive(PartialEq, Debug, Default)]
pub(in crate::physics) struct GroundContact {
    pub position_y: f32,
    pub velocity_y: f32,
    pub grounded: bool,
}
