//! The weapons lying on the map, and the rocket.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::ModelAssets;

impl ModelAssets {
    /// A machine gun, seen from its side and centered on its parent
    pub fn spawn_machine_gun(
        &self,
        parent: &mut ChildSpawnerCommands,
        material: &Handle<StandardMaterial>,
    ) {
        for (size, center) in [
            // Body, barrel, stock
            (Vec3::new(18., 6., 5.), Vec3::new(0., 0., 0.)),
            (Vec3::new(14., 2.5, 2.5), Vec3::new(15., 1., 0.)),
            (Vec3::new(9., 4., 4.), Vec3::new(-13., -1., 0.)),
            // Magazine, grip, sight
            (Vec3::new(4., 10., 3.5), Vec3::new(4., -7., 0.)),
            (Vec3::new(3.5, 7., 3.5), Vec3::new(-6., -6., 0.)),
            (Vec3::new(5., 2., 2.), Vec3::new(1., 4., 0.)),
        ] {
            parent.spawn(self.box_part((size, center, material)));
        }
    }

    /// A bazooka, seen from its side and centered on its parent
    pub fn spawn_bazooka(
        &self,
        parent: &mut ChildSpawnerCommands,
        material: &Handle<StandardMaterial>,
    ) {
        for (size, center) in [
            // Tube, wider at both ends
            (Vec3::new(40., 7., 7.), Vec3::new(0., 0., 0.)),
            (Vec3::new(5., 10., 10.), Vec3::new(20., 0., 0.)),
            (Vec3::new(6., 10., 10.), Vec3::new(-20., 0., 0.)),
            // Grips, sight
            (Vec3::new(3.5, 8., 3.5), Vec3::new(6., -7., 0.)),
            (Vec3::new(3.5, 8., 3.5), Vec3::new(-4., -7., 0.)),
            (Vec3::new(5., 4., 2.), Vec3::new(3., 5., 0.)),
        ] {
            parent.spawn(self.box_part((size, center, material)));
        }
    }

    /// The rocket of a bazooka, heading along -Z
    pub fn spawn_rocket(&self, parent: &mut ChildSpawnerCommands) {
        for (size, center, material) in [
            // Body, warhead, fins, flame
            (Vec3::new(6., 6., 20.), Vec3::ZERO, &self.rocket),
            (
                Vec3::new(4., 4., 6.),
                Vec3::new(0., 0., -13.),
                &self.warhead,
            ),
            (Vec3::new(14., 1.5, 5.), Vec3::new(0., 0., 8.), &self.rocket),
            (Vec3::new(1.5, 14., 5.), Vec3::new(0., 0., 8.), &self.rocket),
            (
                Vec3::new(4., 4., 14.),
                Vec3::new(0., 0., 17.),
                &self.player_projectile,
            ),
        ] {
            parent.spawn((self.box_part((size, center, material)), NotShadowCaster));
        }
    }
}
