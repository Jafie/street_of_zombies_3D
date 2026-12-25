//! What stands on the ground and cannot be walked through: walls, cars, lamp posts, trees...
//!
//! Like hitboxes, obstacles are only footprints. The low ones, such as a bench, stop the characters
//! but not the projectiles, which fly over them.

use bevy::prelude::*;

use crate::game::{clamp_to_arena, ARENA_HALF_SIZE};

/// Size of the squares in which the obstacles are sorted, to only check those around a position
const CELL_SIZE: f32 = 100.0;
/// The largest radius of a character, with some margin
const MAXIMUM_REACH: f32 = 45.0;
/// Distance between two checks along the path of a projectile: less than the thickness of a wall
const PROJECTILE_STEP: f32 = 6.0;
/// Shortest distance between two checks along the path of a character: a corner it touches by less
/// than that does not stop it
const SMALLEST_WALK_STEP: f32 = 2.5;
/// Getting out of an obstacle can lead into its neighbour: how many times to start again
const PUSH_OUT_PASSES: usize = 3;
/// How much a character may overlap what it touches. More than that, it is squeezed between two
/// obstacles, or against the border of the arena.
const OVERLAP_TOLERANCE: f32 = 1.5;

/// The footprint of something solid: a rectangle turned in any direction, or a disc
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obstacle {
    center: Vec2,
    /// Where its width goes, of length 1
    axis: Vec2,
    /// Half its width and its depth. Zero for a disc.
    half_size: Vec2,
    /// Radius of a disc. Zero for a rectangle.
    radius: f32,
    stops_projectiles: bool,
}

impl Obstacle {
    /// A rectangle, whose width goes along `axis`
    pub fn block(center: Vec2, size: Vec2, axis: Vec2) -> Self {
        Obstacle {
            center,
            axis,
            half_size: size / 2.0,
            radius: 0.0,
            stops_projectiles: true,
        }
    }

    pub fn disc(center: Vec2, radius: f32) -> Self {
        Obstacle {
            center,
            axis: Vec2::X,
            half_size: Vec2::ZERO,
            radius,
            stops_projectiles: true,
        }
    }

    /// The same obstacle, low or thin enough for the projectiles to pass
    pub fn low(self) -> Self {
        Obstacle {
            stops_projectiles: false,
            ..self
        }
    }

    /// Distance from the edge of the obstacle, negative inside, and the shortest way out of it
    fn distance(&self, position: Vec2) -> (f32, Vec2) {
        let offset = position - self.center;
        let local = Vec2::new(offset.dot(self.axis), offset.dot(self.axis.perp()));
        let beyond = local.abs() - self.half_size;

        let (distance, way_out) = if beyond.max_element() > 0.0 {
            let outside = beyond.max(Vec2::ZERO);
            (outside.length(), outside.normalize())
        } else if beyond.x > beyond.y {
            (beyond.x, Vec2::X)
        } else {
            (beyond.y, Vec2::Y)
        };
        let way_out = way_out * Vec2::new(1f32.copysign(local.x), 1f32.copysign(local.y));

        (
            distance - self.radius,
            self.axis * way_out.x + self.axis.perp() * way_out.y,
        )
    }

    /// Half the size of the smallest square around it, whatever its direction
    fn reach(&self) -> f32 {
        self.half_size.length() + self.radius
    }
}

/// Every obstacle of the map
#[derive(Resource, Default)]
pub struct Obstacles {
    /// The obstacles close to each square of the map, row by row. Empty when there is none at all.
    cells: Vec<Vec<Obstacle>>,
}

impl Obstacles {
    pub fn new(obstacles: &[Obstacle]) -> Self {
        let mut cells = vec![Vec::new(); Self::columns() * Self::rows()];

        for obstacle in obstacles {
            let reach = Vec2::splat(obstacle.reach() + MAXIMUM_REACH);
            let (first_column, first_row) = Self::cell_at(obstacle.center - reach);
            let (last_column, last_row) = Self::cell_at(obstacle.center + reach);
            for row in first_row..=last_row {
                for column in first_column..=last_column {
                    cells[row * Self::columns() + column].push(*obstacle);
                }
            }
        }

        Obstacles { cells }
    }

    fn columns() -> usize {
        (2.0 * ARENA_HALF_SIZE.x / CELL_SIZE).ceil() as usize
    }

    fn rows() -> usize {
        (2.0 * ARENA_HALF_SIZE.y / CELL_SIZE).ceil() as usize
    }

    /// Column and row of the square of a position. The nearest one, outside the arena.
    fn cell_at(position: Vec2) -> (usize, usize) {
        let cell = ((position + ARENA_HALF_SIZE) / CELL_SIZE).max(Vec2::ZERO);

        (
            (cell.x as usize).min(Self::columns() - 1),
            (cell.y as usize).min(Self::rows() - 1),
        )
    }

    /// The obstacles a character at this position could touch
    fn around(&self, position: Vec2) -> &[Obstacle] {
        let (column, row) = Self::cell_at(position);

        self.cells
            .get(row * Self::columns() + column)
            .map_or(&[], Vec::as_slice)
    }

    /// True when a character of this radius fits there
    pub fn is_free(&self, position: Vec2, radius: f32) -> bool {
        self.around(position)
            .iter()
            .all(|obstacle| obstacle.distance(position).0 >= radius)
    }

    /// True when a character of this radius can walk straight from a position to another
    pub fn is_way_free(&self, from: Vec2, to: Vec2, radius: f32) -> bool {
        let distance = from.distance(to);
        let direction = (to - from).normalize_or_zero();
        let mut walked = 0.0;

        loop {
            // Nothing can be hit before the nearest obstacle: no need to check in between
            let space = self.space_around(from + direction * walked) - radius;
            if space < 0.0 {
                return false;
            }
            if walked == distance {
                return true;
            }
            walked = (walked + space.max(SMALLEST_WALK_STEP)).min(distance);
        }
    }

    /// Distance to the nearest obstacle, as far as it matters to a character
    fn space_around(&self, position: Vec2) -> f32 {
        self.around(position)
            .iter()
            .map(|obstacle| obstacle.distance(position).0)
            .fold(MAXIMUM_REACH, f32::min)
    }

    /// The nearest position, inside the arena, where a character of this radius does not overlap an
    /// obstacle. Walking against a wall ends up sliding along it.
    pub fn push_out(&self, mut position: Vec2, radius: f32) -> Vec2 {
        for _ in 0..PUSH_OUT_PASSES {
            let mut is_pushed = false;
            for obstacle in self.around(position) {
                let (distance, way_out) = obstacle.distance(position);
                if distance < radius {
                    position += way_out * (radius - distance);
                    is_pushed = true;
                }
            }
            if !is_pushed {
                break;
            }
        }

        clamp_to_arena(position)
    }

    /// Walk from a position to another, sliding along the obstacles on the way, and stopping where there
    /// is not enough room. Done in small steps: on a slow computer, a single one could go through a
    /// wall.
    pub fn walk(&self, from: Vec2, to: Vec2, radius: f32) -> Vec2 {
        let step_count = (from.distance(to) / radius).ceil().max(1.0);
        let step = (to - from) / step_count;

        (0..step_count as u32).fold(from, |position, _| {
            let next_position = self.push_out(position + step, radius);
            // Someone already squeezed can still walk out of there
            let smallest_space = (radius - OVERLAP_TOLERANCE).min(self.space_around(position));
            if self.space_around(next_position) < smallest_space {
                position
            } else {
                next_position
            }
        })
    }

    /// Where a projectile going straight from a position to another hits an obstacle, if it does
    pub fn projectile_impact(&self, from: Vec2, to: Vec2) -> Option<Vec2> {
        steps(from, to, PROJECTILE_STEP).find(|position| {
            self.around(*position)
                .iter()
                .any(|obstacle| obstacle.stops_projectiles && obstacle.distance(*position).0 < 0.0)
        })
    }
}

/// Positions from one to another, both included, at most `step` apart
fn steps(from: Vec2, to: Vec2, step: f32) -> impl Iterator<Item = Vec2> {
    let count = (from.distance(to) / step).ceil().max(1.0) as u32;

    (0..=count).map(move |index| from.lerp(to, index as f32 / count as f32))
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_4;

    use super::*;

    const RADIUS: f32 = 10.0;

    /// Walk straight ahead for a long time, and never overlap an obstacle on the way
    fn walk_without_overlap(obstacles: &Obstacles, start: Vec2, direction: Vec2) -> Vec2 {
        (0..200).fold(start, |position, _| {
            let next_position = obstacles.walk(position, position + direction * 3.0, RADIUS);
            assert!(
                obstacles.is_free(next_position, RADIUS - OVERLAP_TOLERANCE),
                "{next_position}"
            );
            next_position
        })
    }

    #[test]
    fn character_does_not_squeeze_between_a_wall_and_a_post() {
        // There are 17 between them, for a character 20 wide: almost enough
        let wall = Obstacle::block(Vec2::new(-13.5, 0.0), Vec2::splat(13.0), Vec2::X);
        let post = Obstacle::disc(Vec2::new(13.5, 0.0), 3.5);
        let obstacles = Obstacles::new(&[wall, post]);

        for direction in [Vec2::NEG_Y, Vec2::new(-0.2, -0.98), Vec2::new(0.05, -1.0)] {
            let position = walk_without_overlap(&obstacles, Vec2::new(0.0, 60.0), direction);
            // It can still walk away
            let away = obstacles.walk(position, position + Vec2::Y * 30.0, RADIUS);
            assert!(away.y > position.y + 20.0);
        }
    }

    #[test]
    fn border_does_not_push_a_character_into_an_obstacle() {
        // Nobody can pass between the border and this one, which leads there
        let center = Vec2::new(0.0, ARENA_HALF_SIZE.y - 30.0);
        let slope = Obstacle::block(center, Vec2::new(80.0, 20.0), Vec2::new(0.8, 0.6));
        let obstacles = Obstacles::new(&[slope]);

        for y in [-60.0, -20.0, 0.0] {
            let start = Vec2::new(-90.0, ARENA_HALF_SIZE.y + y);
            walk_without_overlap(&obstacles, start, Vec2::X);
            walk_without_overlap(&obstacles, start, Vec2::new(0.8, 0.6));
        }
    }

    /// A wall in the middle, 100 wide and 20 deep
    fn wall() -> Obstacle {
        Obstacle::block(Vec2::ZERO, Vec2::new(100.0, 20.0), Vec2::X)
    }

    #[test]
    fn distance_is_measured_from_the_edge() {
        assert_eq!(wall().distance(Vec2::new(0.0, 25.0)), (15.0, Vec2::Y));
        assert_eq!(wall().distance(Vec2::new(-57.0, 0.0)), (7.0, Vec2::NEG_X));
        assert_eq!(wall().distance(Vec2::new(0.0, -8.0)), (-2.0, Vec2::NEG_Y));

        let disc = Obstacle::disc(Vec2::new(5.0, 0.0), 20.0);
        assert_eq!(disc.distance(Vec2::new(35.0, 0.0)), (10.0, Vec2::X));
    }

    #[test]
    fn turned_block_is_solid_along_its_axis() {
        let axis = Vec2::from_angle(FRAC_PI_4);
        let turned = Obstacle::block(Vec2::ZERO, Vec2::new(100.0, 20.0), axis);

        assert!(turned.distance(axis * 45.0).0 < 0.0);
        assert!(turned.distance(axis.perp() * 45.0).0 > 30.0);
    }

    #[test]
    fn way_between_two_posts_needs_enough_space() {
        // 30 between them
        let posts = [-20.0, 20.0].map(|x| Obstacle::disc(Vec2::new(x, 0.0), 5.0));
        let obstacles = Obstacles::new(&posts);
        let is_way_free = |radius: f32| {
            (0..15).all(|shift| {
                let start = Vec2::new(0.0, 100.0 + shift as f32);
                obstacles.is_way_free(start, Vec2::new(0.0, -100.0), radius)
            })
        };

        assert!(is_way_free(14.5));
        // Wherever it starts from, the narrow part is not missed
        let wide = Vec2::new(0.0, 100.0);
        for shift in 0..15 {
            let start = wide + Vec2::Y * shift as f32;
            assert!(!obstacles.is_way_free(start, Vec2::new(0.0, -100.0), 16.0));
        }
    }

    #[test]
    fn character_slides_along_a_wall() {
        let obstacles = Obstacles::new(&[wall()]);

        // Walking into it in diagonal: stopped by the wall, but not along it
        let position = obstacles.push_out(Vec2::new(12.0, 15.0), RADIUS);

        assert!(position.distance(Vec2::new(12.0, 20.0)) < 1e-3);
        assert!(obstacles.is_free(position + Vec2::new(0.0, 0.01), RADIUS));
    }

    #[test]
    fn character_leaves_a_corner_between_two_walls() {
        let other = Obstacle::block(Vec2::new(60.0, 30.0), Vec2::new(20.0, 80.0), Vec2::X);
        let obstacles = Obstacles::new(&[wall(), other]);

        let position = obstacles.push_out(Vec2::new(44.0, 14.0), RADIUS);

        assert!(position.distance(Vec2::new(40.0, 20.0)) < 1e-3);
    }

    #[test]
    fn character_does_not_go_through_a_wall_on_a_slow_computer() {
        let obstacles = Obstacles::new(&[wall()]);

        let position = obstacles.walk(Vec2::new(0.0, 25.0), Vec2::new(0.0, -100.0), RADIUS);

        assert!(position.distance(Vec2::new(0.0, 20.0)) < 1e-3);
    }

    #[test]
    fn nothing_moves_a_character_away_from_obstacles() {
        let obstacles = Obstacles::new(&[wall()]);

        for position in [Vec2::new(0.0, 21.0), Vec2::new(500.0, -300.0)] {
            assert_eq!(obstacles.push_out(position, RADIUS), position);
            assert!(obstacles.is_free(position, RADIUS));
        }
    }

    #[test]
    fn character_is_not_pushed_out_of_the_arena() {
        let border = clamp_to_arena(Vec2::new(5000.0, 0.0));
        let obstacles = Obstacles::new(&[Obstacle::disc(border - Vec2::X, 20.0)]);

        assert_eq!(obstacles.push_out(border, RADIUS), border);
    }

    #[test]
    fn way_through_a_wall_is_not_free() {
        let obstacles = Obstacles::new(&[wall()]);
        let (from, to) = (Vec2::new(0.0, -200.0), Vec2::new(0.0, 200.0));
        let aside = Vec2::new(100.0, 0.0);

        assert!(!obstacles.is_way_free(from, to, RADIUS));
        assert!(obstacles.is_way_free(from + aside, to + aside, RADIUS));
    }

    #[test]
    fn projectile_stops_on_the_near_side_of_a_wall() {
        let obstacles = Obstacles::new(&[wall()]);

        // Fast enough to go through it in a single frame
        let impact = obstacles.projectile_impact(Vec2::new(0.0, -60.0), Vec2::new(0.0, 60.0));

        let impact = impact.expect("the wall is on the way");
        assert!((-10.0..0.0).contains(&impact.y), "{impact}");
    }

    #[test]
    fn projectile_flies_over_a_low_obstacle() {
        let obstacles = Obstacles::new(&[wall().low()]);
        let (from, to) = (Vec2::new(0.0, -60.0), Vec2::new(0.0, 60.0));

        assert_eq!(obstacles.projectile_impact(from, to), None);
        assert!(!obstacles.is_free(Vec2::ZERO, RADIUS));
    }

    #[test]
    fn map_without_obstacle_is_free() {
        let obstacles = Obstacles::default();

        assert!(obstacles.is_free(Vec2::ZERO, RADIUS));
        assert_eq!(
            obstacles.projectile_impact(Vec2::ZERO, Vec2::X * 500.0),
            None
        );
    }
}
