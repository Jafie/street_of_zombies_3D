//! The play area: its bounds on the ground.

use bevy::prelude::*;
use rand::Rng;

/// Half the size of the play area: positions stay within +/-x and +/-y of the center. It is about
/// three screens wide and three screens deep: the camera scrolls with the player.
pub const ARENA_HALF_SIZE: Vec2 = Vec2::new(1400.0, 860.0);

/// Half the size of the area where things happen, around the player: what they see of the arena
const SURROUNDINGS_HALF_SIZE: Vec2 = Vec2::new(500.0, 300.0);

/// Bring a position back inside the play area
pub fn clamp_to_arena(position: Vec2) -> Vec2 {
    position.clamp(-ARENA_HALF_SIZE, ARENA_HALF_SIZE)
}

/// True when a position is outside the play area
pub fn is_outside_arena(position: Vec2) -> bool {
    position.x.abs() > ARENA_HALF_SIZE.x || position.y.abs() > ARENA_HALF_SIZE.y
}

/// A random position of the play area, on the screen or right next to it.
///
/// The area it is drawn from has always the same size. Next to the border of the arena it goes
/// further on the other side, so there is as much to do there as anywhere else.
///
/// # Arguments
///
/// * `player_position` - Where the player is, which is about the middle of the screen
pub fn random_position_around(player_position: Vec2) -> Vec2 {
    let mut rng = rand::thread_rng();
    let farthest_center = ARENA_HALF_SIZE - SURROUNDINGS_HALF_SIZE;
    let center = player_position.clamp(-farthest_center, farthest_center);

    center
        + Vec2::new(
            rng.gen_range(-SURROUNDINGS_HALF_SIZE.x..SURROUNDINGS_HALF_SIZE.x),
            rng.gen_range(-SURROUNDINGS_HALF_SIZE.y..SURROUNDINGS_HALF_SIZE.y),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_inside_arena_is_not_clamped() {
        assert_eq!(clamp_to_arena(Vec2::ZERO), Vec2::ZERO);
    }

    #[test]
    fn position_outside_arena_is_clamped_to_the_limit() {
        let outside = ARENA_HALF_SIZE + Vec2::new(50.0, 50.0);

        assert_eq!(clamp_to_arena(outside), ARENA_HALF_SIZE);
        assert_eq!(clamp_to_arena(-outside), -ARENA_HALF_SIZE);
    }

    #[test]
    fn position_past_the_limit_is_outside_arena() {
        assert!(is_outside_arena(ARENA_HALF_SIZE + Vec2::new(1.0, 1.0)));
    }

    #[test]
    fn position_on_the_limit_is_inside_arena() {
        assert!(!is_outside_arena(ARENA_HALF_SIZE));
        assert!(!is_outside_arena(Vec2::ZERO));
    }

    #[test]
    fn random_position_is_near_the_player_and_inside_the_arena() {
        for player in [Vec2::ZERO, Vec2::new(700.0, -200.0), ARENA_HALF_SIZE] {
            for _ in 0..100 {
                let position = random_position_around(player);
                let distance = (position - player).abs();

                assert!(!is_outside_arena(position));
                assert!(distance.x <= 2.0 * SURROUNDINGS_HALF_SIZE.x);
                assert!(distance.y <= 2.0 * SURROUNDINGS_HALF_SIZE.y);
            }
        }
    }
}
