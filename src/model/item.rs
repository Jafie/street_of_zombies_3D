//! The weapons lying on the map, the rocket and the boomerang.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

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

    /// A shotgun, seen from its side and centered on its parent
    pub fn spawn_shotgun(
        &self,
        parent: &mut ChildSpawnerCommands,
        material: &Handle<StandardMaterial>,
    ) {
        for (size, center) in [
            // Two barrels side by side, pump
            (Vec3::new(30., 3.5, 3.5), Vec3::new(9., 2., -2.2)),
            (Vec3::new(30., 3.5, 3.5), Vec3::new(9., 2., 2.2)),
            (Vec3::new(11., 4., 7.5), Vec3::new(9., -2., 0.)),
            // Body, stock, grip
            (Vec3::new(10., 7., 6.), Vec3::new(-8., 0., 0.)),
            (Vec3::new(12., 6., 4.5), Vec3::new(-18., -3., 0.)),
            (Vec3::new(3.5, 6., 3.5), Vec3::new(-9., -5.5, 0.)),
        ] {
            parent.spawn(self.box_part((size, center, material)));
        }
    }

    /// A boomerang standing up like a V upside down, centered on its parent
    pub fn spawn_boomerang(
        &self,
        parent: &mut ChildSpawnerCommands,
        material: &Handle<StandardMaterial>,
    ) {
        parent
            .spawn((
                Transform::from_xyz(0., 9., 0.).with_rotation(Quat::from_rotation_z(-FRAC_PI_4)),
                Visibility::default(),
            ))
            .with_children(|corner| {
                for (size, center) in [
                    // Two arms at a right angle, thinner at their ends
                    (Vec3::new(20., 7., 3.5), Vec3::new(6.5, 0., 0.)),
                    (Vec3::new(7., 5., 3.), Vec3::new(20., -0.5, 0.)),
                    (Vec3::new(7., 20., 3.5), Vec3::new(0., -6.5, 0.)),
                    (Vec3::new(5., 7., 3.), Vec3::new(-0.5, -20., 0.)),
                ] {
                    corner.spawn((self.box_part((size, center, material)), NotShadowCaster));
                }
            });
    }

    /// A boomerang in flight: lying flat, to turn around its parent
    pub fn spawn_flying_boomerang(&self, parent: &mut ChildSpawnerCommands) {
        parent
            .spawn((
                Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                Visibility::default(),
            ))
            .with_children(|model| self.spawn_boomerang(model, &self.boomerang));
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
