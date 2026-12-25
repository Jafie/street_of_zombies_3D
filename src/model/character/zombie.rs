//! The zombies with a common build: one with its arms stretched out, one with a rifle.

use std::f32::consts::FRAC_PI_2;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::{rising_body, BLOOD, HIP_HEIGHT, SHOULDER_HEIGHT, ZOMBIE_EYES};
use crate::animation::Limb;
use crate::model::{glowing, matte, ModelAssets};

/// Arms stretched out in front, one higher than the other
pub fn zombie_arm_rest(side: f32) -> Quat {
    Quat::from_rotation_x(FRAC_PI_2 - 0.12 + side * 0.15)
}

pub struct ZombieMaterials {
    skin: Handle<StandardMaterial>,
    shirt: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl ZombieMaterials {
    pub fn green(materials: &mut Assets<StandardMaterial>) -> Self {
        let (skin, shirt) = (Color::srgb(0.42, 0.62, 0.45), Color::srgb(0.80, 0.80, 0.76));
        ZombieMaterials::new(materials, skin, shirt)
    }

    fn new(materials: &mut Assets<StandardMaterial>, skin: Color, shirt: Color) -> Self {
        ZombieMaterials {
            skin: materials.add(matte(skin)),
            shirt: materials.add(matte(shirt)),
            trousers: materials.add(matte(Color::srgb(0.33, 0.17, 0.09))),
            blood: materials.add(matte(BLOOD)),
            eyes: materials.add(glowing(ZOMBIE_EYES)),
        }
    }
}

pub struct ArmedZombieMaterials {
    body: ZombieMaterials,
    brows: Handle<StandardMaterial>,
    teeth: Handle<StandardMaterial>,
}

impl ArmedZombieMaterials {
    pub fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        let (skin, shirt) = (Color::srgb(0.10, 0.27, 0.11), Color::srgb(0.42, 0.36, 0.24));
        ArmedZombieMaterials {
            body: ZombieMaterials::new(materials, skin, shirt),
            brows: materials.add(matte(Color::srgb(0.02, 0.05, 0.02))),
            teeth: materials.add(matte(Color::srgb(0.90, 0.86, 0.68))),
        }
    }
}

impl ModelAssets {
    /// A zombie with its arms stretched out in front
    pub(super) fn spawn_unarmed_zombie(
        &self,
        character: &mut ChildSpawnerCommands,
        materials: &ZombieMaterials,
    ) {
        let ZombieMaterials {
            skin,
            shirt,
            blood,
            eyes,
            ..
        } = materials;

        self.spawn_zombie_body(character, materials, |body| {
            self.spawn_boxes(
                body,
                &[
                    // Jaw, eyes
                    (Vec3::new(10., 2.5, 1.), Vec3::new(0., 49.5, -10.4), blood),
                    (Vec3::new(3., 3., 1.), Vec3::new(-4., 55., -10.4), eyes),
                    (Vec3::new(3., 3., 1.), Vec3::new(4., 55., -10.4), eyes),
                ],
            );

            for side in [-1., 1.] {
                // One arm higher than the other
                self.spawn_limb(
                    body,
                    Vec3::new(side * 14., SHOULDER_HEIGHT + 1., 0.),
                    Limb {
                        rest: zombie_arm_rest(side),
                        swing_angle: side * 0.18,
                    },
                    &[
                        (Vec3::new(7., 7., 7.), Vec3::new(0., -2., 0.), shirt),
                        (Vec3::new(6., 20., 6.), Vec3::new(0., -15., 0.), skin),
                    ],
                );
            }
        });
    }

    /// A zombie with an angry face, aiming a rifle held in both hands
    pub(super) fn spawn_armed_zombie(&self, character: &mut ChildSpawnerCommands) {
        let ArmedZombieMaterials {
            body: materials,
            brows,
            teeth,
        } = &self.armed_zombie;
        let ZombieMaterials {
            skin,
            shirt,
            blood,
            eyes,
            ..
        } = materials;

        self.spawn_zombie_body(character, materials, |body| {
            // Mouth wide open, showing its teeth
            self.spawn_boxes(
                body,
                &[(Vec3::new(12., 5.5, 1.), Vec3::new(0., 49.5, -10.4), blood)],
            );
            for x in [-4.2, -1.4, 1.4, 4.2] {
                self.spawn_boxes(
                    body,
                    &[
                        (Vec3::new(1.8, 1.8, 1.), Vec3::new(x, 51.2, -10.9), teeth),
                        (Vec3::new(1.8, 1.5, 1.), Vec3::new(x, 47.6, -10.9), teeth),
                    ],
                );
            }

            for side in [-1., 1.] {
                // Eyes and thick brows, frowning: they go down towards the nose
                let frown = side * 0.45;
                self.spawn_tilted_box(
                    body,
                    (
                        Vec3::new(5., 2.6, 1.),
                        Vec3::new(side * 4., 55., -10.5),
                        eyes,
                    ),
                    frown,
                );
                self.spawn_tilted_box(
                    body,
                    (
                        Vec3::new(8.5, 2.6, 3.),
                        Vec3::new(side * 4.1, 57.6, -11.),
                        brows,
                    ),
                    frown,
                );

                // One hand on the grip, the other one further along the rifle
                let (turn, forearm_length) = if side > 0. { (0.62, 16.) } else { (0.48, 21.) };
                self.spawn_limb(
                    body,
                    Vec3::new(side * 14., SHOULDER_HEIGHT + 1., 0.),
                    Limb {
                        rest: Quat::from_rotation_y(side * turn) * Quat::from_rotation_x(FRAC_PI_2),
                        swing_angle: 0.05,
                    },
                    &[
                        (Vec3::new(7., 7., 7.), Vec3::new(0., -2., 0.), shirt),
                        (
                            Vec3::new(6., forearm_length, 6.),
                            Vec3::new(0., -5. - forearm_length / 2., 0.),
                            skin,
                        ),
                    ],
                );
            }

            self.spawn_boxes(
                body,
                &[
                    // Stock, body, barrel, magazine
                    (Vec3::new(3.5, 5., 8.), Vec3::new(0., 45., -10.), &self.gun),
                    (Vec3::new(4.5, 6., 18.), Vec3::new(0., 46., -22.), &self.gun),
                    (
                        Vec3::new(2.5, 2.5, 14.),
                        Vec3::new(0., 46.5, -37.),
                        &self.gun,
                    ),
                    (Vec3::new(3., 9., 4.5), Vec3::new(0., 39.5, -21.), &self.gun),
                ],
            );
        });
    }

    /// What the zombies with a common build share, coming out of the ground: everything but the face and
    /// the arms, added by `spawn_face_and_arms`
    fn spawn_zombie_body(
        &self,
        character: &mut ChildSpawnerCommands,
        materials: &ZombieMaterials,
        spawn_face_and_arms: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        let ZombieMaterials {
            skin,
            shirt,
            trousers,
            blood,
            ..
        } = materials;

        character.spawn(rising_body()).with_children(|body| {
            self.spawn_boxes(
                body,
                &[
                    // Hips, torso, blood on the shirt
                    (Vec3::new(20., 7., 12.), Vec3::new(0., 26., 0.), trousers),
                    (Vec3::new(23., 18., 13.), Vec3::new(0., 38., 0.), shirt),
                    (Vec3::new(9., 11., 1.), Vec3::new(3., 38., -6.6), blood),
                    // Head sunk in the shoulders
                    (Vec3::new(16., 15., 15.), Vec3::new(0., 54., -3.), skin),
                ],
            );

            for side in [-1., 1.] {
                self.spawn_limb(
                    body,
                    Vec3::new(side * 5.2, HIP_HEIGHT, 0.),
                    Limb {
                        rest: Quat::IDENTITY,
                        swing_angle: side * 0.6,
                    },
                    &[
                        (Vec3::new(9., 18., 9.), Vec3::new(0., -9., 0.), trousers),
                        (Vec3::new(8., 6., 11.), Vec3::new(0., -21., -1.), skin),
                    ],
                );
            }

            spawn_face_and_arms(body);
        });
    }
}
