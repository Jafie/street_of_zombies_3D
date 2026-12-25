//! The zombie dog.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::{rising_body, BLOOD, ZOMBIE_EYES};
use crate::animation::Limb;
use crate::model::{glowing, matte, ModelAssets};

/// Height around which its four legs turn
const DOG_HIP_HEIGHT: f32 = 19.0;

pub struct DogMaterials {
    /// Light enough to see it come at night: it is the fastest of all
    fur: Handle<StandardMaterial>,
    dark_fur: Handle<StandardMaterial>,
    /// Where the fur is gone
    skin: Handle<StandardMaterial>,
    /// Ribs and teeth
    bones: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl DogMaterials {
    pub fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        DogMaterials {
            fur: materials.add(matte(Color::srgb(0.60, 0.40, 0.18))),
            dark_fur: materials.add(matte(Color::srgb(0.17, 0.11, 0.07))),
            skin: materials.add(matte(Color::srgb(0.50, 0.44, 0.34))),
            bones: materials.add(matte(Color::srgb(0.80, 0.74, 0.56))),
            blood: materials.add(matte(BLOOD)),
            eyes: materials.add(glowing(ZOMBIE_EYES)),
        }
    }
}

impl ModelAssets {
    /// A large dog, thin and mangy, which gallops with its mouth wide open
    pub(super) fn spawn_zombie_dog(&self, character: &mut ChildSpawnerCommands) {
        let DogMaterials {
            fur,
            dark_fur,
            skin,
            bones,
            blood,
            eyes,
        } = &self.zombie_dog;

        // The whole body rocks at each bound
        let rocking = Limb {
            rest: Quat::IDENTITY,
            swing_angle: 0.09,
        };
        character
            .spawn((rising_body(), rocking))
            .with_children(|body| {
                self.spawn_boxes(
                    body,
                    &[
                        // Deep chest, hollow belly, rump
                        (Vec3::new(15., 16., 17.), Vec3::new(0., 25., -5.), fur),
                        (Vec3::new(10., 9.5, 13.), Vec3::new(0., 27., 9.), skin),
                        (Vec3::new(13., 12., 11.), Vec3::new(0., 26., 18.5), fur),
                        // Open sides, under the ribs
                        (Vec3::new(15.6, 9., 9.5), Vec3::new(0., 25.5, 0.8), blood),
                        // Hair standing up on the back, from the neck to the tail
                        (Vec3::new(6., 5., 7.), Vec3::new(0., 34.5, -9.), dark_fur),
                        (Vec3::new(5., 4., 6.), Vec3::new(0., 33.5, -1.), dark_fur),
                        (Vec3::new(4., 3., 9.), Vec3::new(0., 32., 8.5), dark_fur),
                        (Vec3::new(5., 2.5, 7.), Vec3::new(0., 32.5, 17.5), dark_fur),
                        // Tail up
                        (Vec3::new(3.5, 3.5, 8.), Vec3::new(0., 31., 26.5), fur),
                        (Vec3::new(2.8, 8., 3.5), Vec3::new(0., 35., 30.5), dark_fur),
                        // Neck stretched forward, bitten at the throat
                        (Vec3::new(10., 11., 10.), Vec3::new(0., 31., -14.5), fur),
                        (Vec3::new(10.6, 4., 7.), Vec3::new(0., 26.5, -15.), blood),
                        // Head, muzzle, nose
                        (Vec3::new(14., 11., 11.), Vec3::new(0., 34.5, -21.), fur),
                        (Vec3::new(8., 5., 10.), Vec3::new(0., 33.5, -30.), dark_fur),
                        (Vec3::new(4., 2.5, 2.), Vec3::new(0., 35.5, -35.), blood),
                        // Mouth, and the lower jaw hanging
                        (Vec3::new(6.5, 5., 8.), Vec3::new(0., 29., -28.), blood),
                        (Vec3::new(7.4, 2.2, 9.5), Vec3::new(0., 26., -29.), dark_fur),
                    ],
                );

                for side in [-1., 1.] {
                    self.spawn_boxes(
                        body,
                        &[
                            (
                                Vec3::new(3.6, 2.8, 1.),
                                Vec3::new(side * 4., 37., -26.7),
                                eyes,
                            ),
                            // Fangs, up and down
                            (
                                Vec3::new(1.5, 3.2, 1.5),
                                Vec3::new(side * 2.8, 29.9, -33.8),
                                bones,
                            ),
                            (
                                Vec3::new(1.3, 2.4, 1.3),
                                Vec3::new(side * 2.6, 28.1, -32.),
                                bones,
                            ),
                        ],
                    );
                    for z in [-2.4, 0.8, 4.] {
                        self.spawn_boxes(
                            body,
                            &[(
                                Vec3::new(1., 9.5, 1.2),
                                Vec3::new(side * 7.9, 25.5, z),
                                bones,
                            )],
                        );
                    }
                    // One ear is torn
                    let ear_height = if side > 0. { 6. } else { 3. };
                    self.spawn_tilted_box(
                        body,
                        (
                            Vec3::new(4.5, ear_height, 3.),
                            Vec3::new(side * 5.8, 39. + ear_height / 2., -18.),
                            dark_fur,
                        ),
                        side * -0.4,
                    );

                    // A gallop: the front legs go together, against the back ones. Those of the left
                    // side reach a little further.
                    let reach = 0.75 - side * 0.12;
                    for (z, thigh, swing_angle) in [
                        (-8., Vec3::new(6., 11., 7.), reach),
                        (18.5, Vec3::new(7., 12., 9.), -reach),
                    ] {
                        self.spawn_limb(
                            body,
                            Vec3::new(side * 5.2, DOG_HIP_HEIGHT, z),
                            Limb {
                                rest: Quat::IDENTITY,
                                swing_angle,
                            },
                            &[
                                (thigh, Vec3::new(0., -3., 0.), fur),
                                (Vec3::new(4.4, 8.5, 4.4), Vec3::new(0., -12., 1.), skin),
                                (
                                    Vec3::new(5.6, 3., 7.5),
                                    Vec3::new(0., -17.5, -0.5),
                                    dark_fur,
                                ),
                            ],
                        );
                    }
                }
            });
    }
}
