//! The objects lying on the map.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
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
}
