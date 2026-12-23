//! Conversions between the ground plane, where the game is played, and the 3D world, where it is
//! drawn.
//!
//! Every gameplay rule (movement, range, hitboxes, arena) works on the ground, in `Vec2`: x goes
//! right and y goes away from the camera. Bevy's world is Y-up and looks towards -Z, so the ground
//! position `(x, y)` is the world position `(x, height, -y)`.

use bevy::prelude::*;

/// The world position of a point `height` above a ground position
pub fn ground_to_world(position: Vec2, height: f32) -> Vec3 {
    Vec3::new(position.x, height, -position.y)
}

/// The ground position right below a world position
pub fn world_to_ground(translation: Vec3) -> Vec2 {
    Vec2::new(translation.x, -translation.z)
}

/// The rotation of a model, built facing -Z, that heads along a ground direction
pub fn facing_rotation(direction: Vec2) -> Quat {
    Quat::from_rotation_y(f32::atan2(-direction.x, direction.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn away_from_the_camera_is_negative_z() {
        assert_eq!(
            ground_to_world(Vec2::new(10., 20.), 5.),
            Vec3::new(10., 5., -20.)
        );
    }

    #[test]
    fn ground_position_survives_the_round_trip() {
        let position = Vec2::new(-120., 45.);

        assert_eq!(world_to_ground(ground_to_world(position, 42.)), position);
    }

    #[test]
    fn model_faces_its_direction() {
        for direction in [
            Vec2::Y,
            Vec2::NEG_Y,
            Vec2::X,
            Vec2::NEG_X,
            Vec2::new(0.6, -0.8),
        ] {
            let heading = facing_rotation(direction) * Vec3::NEG_Z;

            assert!(heading.distance(ground_to_world(direction, 0.)) < 1e-5);
        }
    }
}
