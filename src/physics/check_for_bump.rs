use bevy::prelude::*;
use std::range::Range;

pub fn check_for_bump(feet: Vec2, grid_position: IVec2, tile_edge: f32, body_edge: f32) -> bool {
    false
}

#[derive(Default)]
struct CollisionBox {
    horizontal: Range<f32>,
    vertical: Range<f32>,
}

fn body_box(feet: Vec2, body_edge: f32) -> CollisionBox {
    CollisionBox::default()
}

fn column_solid(grid_position: Vec2, tile_edge: f32, body_edge: f32) -> CollisionBox {
    CollisionBox::default()
}

#[cfg(test)]
mod test_physics {
    use rstest::rstest;

    use super::*;

    const BODY_EDGE: f32 = 32.;
    const TILE_EDGE: f32 = 32.;

    #[rstest]
    #[case::standing(vec2(16., 0.), false)]
    #[case::overlap(vec2(16., -16.), true)]
    #[case::column_edge(vec2(48., -16.), false)]
    #[case::below_solid(vec2(16., -64.), false)]
    fn check_at_col_0_row_0(#[case] input: Vec2, #[case] expected: bool) {
        let grid_position = ivec2(0, 0);
        assert_eq!(
            check_for_bump(input, grid_position, TILE_EDGE, BODY_EDGE),
            expected
        );
    }
}
