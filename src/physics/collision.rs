//! Axis-aligned hitboxes on the ground and the contacts between them.
//!
//! Everything fights at the same height, so the footprints are enough: heights are not compared.

use bevy::prelude::*;
use bevy::shape::{Aabb2d, BoundingCircle, IntersectsVolume};

/// The footprint, centered on the entity position, in which the entity can be touched.
/// Holds the full width (x) and depth (y).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Hitbox(pub Vec2);

impl Hitbox {
    /// True when this hitbox, at `position`, overlaps `other` at `other_position`
    pub fn collides_with(&self, position: Vec2, other: &Hitbox, other_position: Vec2) -> bool {
        self.bounds_at(position)
            .intersects(&other.bounds_at(other_position))
    }

    /// True when this hitbox, at `position`, overlaps a circle
    pub fn touches_circle(&self, position: Vec2, center: Vec2, radius: f32) -> bool {
        self.bounds_at(position)
            .intersects(&BoundingCircle::new(center, radius))
    }

    fn bounds_at(&self, position: Vec2) -> Aabb2d {
        // Hitboxes store full sizes; Aabb2d expects half sizes.
        Aabb2d::new(position, self.0 / 2.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENNEMY_HITBOX: Hitbox = Hitbox(Vec2::new(40., 50.));
    const PLAYER_HITBOX: Hitbox = Hitbox(Vec2::new(35., 40.));
    const PROJECTILE_HITBOX: Hitbox = Hitbox(Vec2::new(10., 10.));

    #[test]
    fn hitboxes_at_same_position_collide() {
        let position = Vec2::new(15., 20.);

        assert!(ENNEMY_HITBOX.collides_with(position, &PLAYER_HITBOX, position));
    }

    #[test]
    fn projectile_just_outside_hitbox_not_collides() {
        // Ennemy is 40 wide and projectile 10 wide, so edges touch at an x gap of 25.
        assert!(!ENNEMY_HITBOX.collides_with(Vec2::ZERO, &PROJECTILE_HITBOX, Vec2::new(30., 0.)));
    }

    #[test]
    fn projectile_just_inside_hitbox_collides() {
        assert!(ENNEMY_HITBOX.collides_with(Vec2::ZERO, &PROJECTILE_HITBOX, Vec2::new(20., 0.)));
    }

    #[test]
    fn circle_touches_hitbox_from_its_edge() {
        // Ennemy is 40 wide: its side is at 20 from its center
        let circle_center = Vec2::new(50., 0.);

        assert!(ENNEMY_HITBOX.touches_circle(Vec2::ZERO, circle_center, 31.));
        assert!(!ENNEMY_HITBOX.touches_circle(Vec2::ZERO, circle_center, 29.));
    }

    #[test]
    fn distant_hitboxes_not_collide() {
        assert!(!ENNEMY_HITBOX.collides_with(
            Vec2::new(15., 20.),
            &PROJECTILE_HITBOX,
            Vec2::new(150., 2000.)
        ));
    }
}
