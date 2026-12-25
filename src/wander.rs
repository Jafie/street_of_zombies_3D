//! Walking around without any goal: all that is left to do for the zombies once the game is over.

use std::f32::consts::TAU;
use std::ops::Range;

use bevy::prelude::*;
use rand::Rng;

use crate::game::{is_outside_arena, GameSet};
use crate::math::world_to_ground;
use crate::physics::{Body, Movement, Obstacles};

/// Nobody is in a hurry: compared to the speed at which the character hunts
const SPEED_FACTOR: f32 = 0.45;
/// How fast it turns to its new heading, in radians per second, when it takes its time and when it
/// hurries
const TURN_SPEED: f32 = 2.2;
const HURRIED_TURN_SPEED: f32 = 9.0;
/// Shortest and longest time before it changes its mind
const WALK_SECS: Range<f32> = 1.5..5.0;
const PAUSE_SECS: Range<f32> = 0.6..2.0;
/// How often it stands still for a while rather than leaving in another direction
const PAUSE_CHANCE: f64 = 0.2;
/// How long it goes on after it made way
const MAKE_WAY_SECS: f32 = 0.4;
/// Distance at which it sees an obstacle, and how often it looks
const SIGHT_DISTANCE: f32 = 70.0;
const LOOK_INTERVAL_SECS: f32 = 0.25;
/// Directions it tries before it goes on along the wall
const TRIES: usize = 8;
/// How much it may rub against an obstacle
const CONTACT_MARGIN: f32 = 0.5;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, wander_system.in_set(GameSet::Behavior));
}

/// Makes a character walk around at random, out of the obstacles
#[derive(Component, Debug)]
pub struct Wander {
    /// How fast the character can go
    full_speed: f32,
    /// Where it goes. `None` while it stands still.
    heading: Option<Vec2>,
    /// Time left before it does something else
    secs_left: f32,
    /// Time left before it looks for obstacles again
    secs_before_look: f32,
    is_making_way: bool,
    is_hurried: bool,
}

impl Wander {
    /// Start walking around in `delay_secs`
    pub fn new(full_speed: f32, delay_secs: f32) -> Self {
        Wander {
            full_speed,
            heading: None,
            secs_left: delay_secs,
            secs_before_look: 0.,
            is_making_way: false,
            is_hurried: false,
        }
    }

    /// Go away from a place
    pub fn make_way(&mut self, position: Vec2, place: Vec2, is_hurried: bool) {
        self.heading = Some((position - place).normalize_or(Vec2::Y));
        self.secs_left = MAKE_WAY_SECS;
        self.is_making_way = true;
        self.is_hurried = is_hurried;
    }

    /// Let time pass, and choose what to do next when it is time to. `is_way_free` tells whether
    /// nothing is in the way in a direction.
    fn update(&mut self, delta_secs: f32, rng: &mut impl Rng, is_way_free: impl Fn(Vec2) -> bool) {
        self.secs_left -= delta_secs;
        self.secs_before_look -= delta_secs;

        let is_looking = self.secs_before_look <= 0. && !self.is_making_way;
        if is_looking {
            self.secs_before_look = LOOK_INTERVAL_SECS;
        }
        let is_blocked = is_looking && self.heading.is_some_and(|heading| !is_way_free(heading));
        if self.secs_left > 0. && !is_blocked {
            return;
        }

        self.is_making_way = false;
        self.is_hurried = false;
        if !is_blocked && self.heading.is_some() && rng.gen_bool(PAUSE_CHANCE) {
            self.heading = None;
            self.secs_left = rng.gen_range(PAUSE_SECS);
            return;
        }
        let mut random_heading = || Vec2::from_angle(rng.gen_range(0.0..TAU));
        let heading = (0..TRIES)
            .map(|_| random_heading())
            .find(|heading| is_way_free(*heading));
        self.heading = Some(heading.unwrap_or_else(random_heading));
        self.secs_left = rng.gen_range(WALK_SECS);
    }

    /// The movement that follows, turning little by little from the direction it had
    fn movement(&self, direction: Vec2, delta_secs: f32) -> Movement {
        let Some(heading) = self.heading else {
            return Movement::standing(0., direction);
        };
        let (speed, turn_speed) = if self.is_hurried {
            (self.full_speed, HURRIED_TURN_SPEED)
        } else {
            (self.full_speed * SPEED_FACTOR, TURN_SPEED)
        };

        let largest_turn = turn_speed * delta_secs;
        let turn = direction
            .angle_to(heading)
            .clamp(-largest_turn, largest_turn);
        Movement::new(
            speed,
            Vec2::from_angle(turn)
                .rotate(direction)
                .normalize_or(heading),
        )
    }
}

fn wander_system(
    time: Res<Time>,
    obstacles: Res<Obstacles>,
    mut query: Query<(&mut Wander, &Transform, &Body, &mut Movement)>,
) {
    let mut rng = rand::thread_rng();

    for (mut wander, transform, Body(radius), mut movement) in query.iter_mut() {
        let position = world_to_ground(transform.translation);

        wander.update(time.delta_secs(), &mut rng, |heading| {
            let destination = position + heading * SIGHT_DISTANCE;
            !is_outside_arena(destination)
                && obstacles.is_way_free(position, destination, radius - CONTACT_MARGIN)
        });
        *movement = wander.movement(movement.direction(), time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_SECS: f32 = 1.0 / 60.0;

    #[test]
    fn waits_before_it_leaves() {
        let mut wander = Wander::new(100., 0.5);
        wander.update(0.4, &mut rand::thread_rng(), |_| true);
        assert_eq!(
            wander.movement(Vec2::X, 0.4),
            Movement::standing(0., Vec2::X)
        );

        wander.update(0.2, &mut rand::thread_rng(), |_| true);
        assert!(wander.heading.is_some());
    }

    #[test]
    fn changes_its_mind_sooner_or_later() {
        let mut wander = Wander::new(100., 0.);
        wander.update(FRAME_SECS, &mut rand::thread_rng(), |_| true);
        let first_heading = wander.heading;

        wander.update(WALK_SECS.end, &mut rand::thread_rng(), |_| true);
        assert_ne!(wander.heading, first_heading);
    }

    #[test]
    fn turns_away_from_an_obstacle() {
        for _ in 0..50 {
            let mut wander = Wander::new(100., 10.);
            wander.heading = Some(Vec2::X);
            // Everything on the right is blocked. Eight tries out of eight can fail: once in 256.
            let is_way_free = |heading: Vec2| heading.x < 0.;
            for _ in 0..8 {
                wander.secs_before_look = 0.;
                wander.update(FRAME_SECS, &mut rand::thread_rng(), is_way_free);
            }

            assert!(wander.heading.unwrap().x < 0.);
        }
    }

    #[test]
    fn turns_little_by_little() {
        let mut wander = Wander::new(100., 0.);
        wander.heading = Some(Vec2::NEG_X);
        let mut direction = Vec2::X;
        for _ in 0..10 {
            direction = wander.movement(direction, FRAME_SECS).direction();
        }
        assert!(direction.x > 0.8);

        for _ in 0..120 {
            direction = wander.movement(direction, FRAME_SECS).direction();
        }
        assert!(direction.distance(Vec2::NEG_X) < 1e-3);
    }

    #[test]
    fn makes_way_as_fast_as_asked() {
        for (is_hurried, speed) in [(true, 100.), (false, 100. * SPEED_FACTOR)] {
            let mut wander = Wander::new(100., 0.);
            wander.make_way(Vec2::new(10., 0.), Vec2::ZERO, is_hurried);

            assert_eq!(
                wander.movement(Vec2::X, FRAME_SECS),
                Movement::new(speed, Vec2::X)
            );
        }
    }
}
