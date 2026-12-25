//! The bodybuilder, the largest zombie.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::{rising_body, HIP_HEIGHT, SHOULDER_HEIGHT, ZOMBIE_EYES};
use crate::animation::Limb;
use crate::model::{glowing, matte, ModelAssets};

pub struct BodybuilderMaterials {
    skin: Handle<StandardMaterial>,
    /// Lighter skin, to make the muscles stand out
    muscles: Handle<StandardMaterial>,
    shorts: Handle<StandardMaterial>,
    belt: Handle<StandardMaterial>,
    buckle: Handle<StandardMaterial>,
    mouth: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl BodybuilderMaterials {
    pub fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        BodybuilderMaterials {
            skin: materials.add(matte(Color::srgb(0.42, 0.28, 0.48))),
            muscles: materials.add(matte(Color::srgb(0.58, 0.42, 0.64))),
            shorts: materials.add(matte(Color::srgb(0.55, 0.05, 0.06))),
            belt: materials.add(matte(Color::srgb(0.10, 0.07, 0.05))),
            buckle: materials.add(matte(Color::srgb(0.90, 0.70, 0.15))),
            mouth: materials.add(matte(Color::srgb(0.12, 0.02, 0.05))),
            eyes: materials.add(glowing(ZOMBIE_EYES)),
        }
    }
}

impl ModelAssets {
    /// A zombie with a small head on huge shoulders, showing off its muscles
    pub(super) fn spawn_bodybuilder(&self, character: &mut ChildSpawnerCommands) {
        let BodybuilderMaterials {
            skin,
            muscles,
            shorts,
            belt,
            buckle,
            mouth,
            eyes,
        } = &self.bodybuilder;

        character.spawn(rising_body()).with_children(|body| {
            self.spawn_boxes(
                body,
                &[
                    // Hips, belt and its buckle
                    (Vec3::new(21., 7., 13.), Vec3::new(0., 25.5, 0.), shorts),
                    (Vec3::new(21.5, 3.5, 13.5), Vec3::new(0., 30., 0.), belt),
                    (Vec3::new(6., 4.5, 1.), Vec3::new(0., 30., -7.), buckle),
                    // Narrow waist, wide chest, back of the neck
                    (Vec3::new(19., 9., 11.), Vec3::new(0., 35.5, 0.), skin),
                    (Vec3::new(27., 13., 16.), Vec3::new(0., 45.5, 0.), skin),
                    (Vec3::new(17., 5., 11.), Vec3::new(0., 53.5, 0.5), skin),
                    // Small head, square jaw, frowning brows, mouth
                    (Vec3::new(11., 10., 11.), Vec3::new(0., 60.5, -3.), skin),
                    (Vec3::new(12., 5., 12.), Vec3::new(0., 57., -3.5), skin),
                    (Vec3::new(11.5, 2., 2.), Vec3::new(0., 63.2, -9.), muscles),
                    (Vec3::new(7., 1.6, 1.), Vec3::new(0., 57., -9.4), mouth),
                ],
            );

            for side in [-1., 1.] {
                self.spawn_boxes(
                    body,
                    &[
                        (
                            Vec3::new(2.6, 2., 1.),
                            Vec3::new(side * 2.8, 61., -8.7),
                            eyes,
                        ),
                        // Half of the chest, then of the abs
                        (
                            Vec3::new(11.5, 9., 3.),
                            Vec3::new(side * 6.2, 46.5, -8.8),
                            muscles,
                        ),
                        (
                            Vec3::new(6.5, 3., 1.5),
                            Vec3::new(side * 3.8, 38.2, -5.8),
                            muscles,
                        ),
                        (
                            Vec3::new(6.5, 3., 1.5),
                            Vec3::new(side * 3.8, 34.4, -5.8),
                            muscles,
                        ),
                    ],
                );
                self.spawn_limb(
                    body,
                    Vec3::new(side * 6., HIP_HEIGHT, 0.),
                    Limb {
                        rest: Quat::IDENTITY,
                        swing_angle: side * 0.45,
                    },
                    &[
                        (Vec3::new(11.5, 8., 12.5), Vec3::new(0., -3., 0.), shorts),
                        (Vec3::new(10.5, 8., 11.5), Vec3::new(0., -10., 0.), skin),
                        (Vec3::new(8.5, 8., 9.), Vec3::new(0., -17., 0.), skin),
                        (Vec3::new(9.5, 4., 13.), Vec3::new(0., -22., -1.5), skin),
                    ],
                );
                // Thick arms, the forearms bent forward. They stay within the hitbox: a bullet
                // going through them would look like a miss.
                self.spawn_limb(
                    body,
                    Vec3::new(side * 17., SHOULDER_HEIGHT + 6., 0.),
                    Limb {
                        rest: Quat::from_rotation_z(side * 0.1),
                        swing_angle: side * 0.3,
                    },
                    &[
                        // Shoulder, upper arm and its biceps
                        (Vec3::new(12., 11., 14.), Vec3::ZERO, skin),
                        (Vec3::new(9.5, 14., 11.), Vec3::new(0., -11., 0.), skin),
                        (Vec3::new(7.5, 8., 3.), Vec3::new(0., -9., -5.8), muscles),
                        // Forearm, fist
                        (Vec3::new(9., 9., 17.), Vec3::new(0., -17., -10.), skin),
                        (Vec3::new(9.8, 10., 9.), Vec3::new(0., -17., -21.), muscles),
                    ],
                );
            }
        });
    }
}
