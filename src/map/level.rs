use std::ops::RangeInclusive;

use bevy::prelude::*;

const TILE_SIZE: f32 = 32.;
const BODY_EDGE: f32 = TILE_SIZE;
const HALF_TILE: f32 = TILE_SIZE / 2.;

const X_TILES: u32 = 25;
const Y_TILES: u32 = 18;

const LANDING_WIDTH_CAP: u32 = X_TILES / 2;

#[derive(PartialEq, Debug)]
struct Level {
    spawn: IVec2,
    goal: IVec2,
    spans: Vec<Span>,
}

impl Level {
    fn new(spans: Vec<Span>) -> Self {
        let last_span = spans.last().expect("Spans should be a non-empty list");
        let goal_y = last_span.y;
        let goal_x = *last_span.range.end();

        Self {
            spawn: IVec2::new(0, 0),
            goal: IVec2::new(goal_x, goal_y),
            spans,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct Span {
    range: RangeInclusive<i32>,
    y: i32,
}

impl Span {
    fn new(range: RangeInclusive<i32>, y: i32) -> Self {
        Self { range, y }
    }
}

#[cfg(test)]
mod test_level {

    use super::*;

    #[test]
    fn level_from_spans() {
        let spans = vec![Span::new(0..=2, 0), Span::new(5..=6, 1)];

        assert_eq!(
            Level::new(spans.clone()),
            Level {
                spans,
                spawn: ivec2(0, 0),
                goal: ivec2(6, 1)
            }
        )
    }
}
