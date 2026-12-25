//! The player and the zombies. They stand on y = 0, face -Z and are about 65 units tall.

use std::f32::consts::FRAC_PI_2;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::{glowing, matte, BoxPart, FlashingPart, ModelAssets};
use crate::animation::{Limb, RiseFromGround};

/// Height of the hips, around which the legs turn
const HIP_HEIGHT: f32 = 24.0;
/// Height of the shoulders, around which the arms turn
const SHOULDER_HEIGHT: f32 = 42.0;
/// Deep enough to hide a whole character below the ground
const RISE_DEPTH: f32 = 68.0;

/// A character of the game
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharacterModel {
    Player,
    Zombie,
    /// Darker and angry, with a rifle held in both hands
    ArmedZombie,
    YellowZombie,
    /// All muscles, with a bare chest
    Bodybuilder,
}

pub(super) struct PlayerMaterials {
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    top: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    shoes: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl PlayerMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        PlayerMaterials {
            skin: materials.add(matte(Color::srgb(0.93, 0.70, 0.55))),
            hair: materials.add(matte(Color::srgb(0.98, 0.80, 0.12))),
            top: materials.add(matte(Color::srgb(0.05, 0.42, 0.14))),
            trousers: materials.add(matte(Color::srgb(0.20, 0.20, 0.25))),
            shoes: materials.add(matte(Color::srgb(0.06, 0.05, 0.06))),
            eyes: materials.add(matte(Color::srgb(0.10, 0.25, 0.55))),
        }
    }
}

pub(super) struct ZombieMaterials {
    skin: Handle<StandardMaterial>,
    shirt: Handle<StandardMaterial>,
    trousers: Handle<StandardMaterial>,
    blood: Handle<StandardMaterial>,
    eyes: Handle<StandardMaterial>,
}

impl ZombieMaterials {
    pub(super) fn green(materials: &mut Assets<StandardMaterial>) -> Self {
        let (skin, shirt) = (Color::srgb(0.42, 0.62, 0.45), Color::srgb(0.80, 0.80, 0.76));
        ZombieMaterials::new(materials, skin, shirt)
    }

    pub(super) fn yellow(materials: &mut Assets<StandardMaterial>) -> Self {
        let (skin, shirt) = (Color::srgb(0.95, 0.85, 0.10), Color::srgb(0.90, 0.65, 0.05));
        ZombieMaterials::new(materials, skin, shirt)
    }

    fn new(materials: &mut Assets<StandardMaterial>, skin: Color, shirt: Color) -> Self {
        ZombieMaterials {
            skin: materials.add(matte(skin)),
            shirt: materials.add(matte(shirt)),
            trousers: materials.add(matte(Color::srgb(0.33, 0.17, 0.09))),
            blood: materials.add(matte(Color::srgb(0.40, 0.03, 0.03))),
            eyes: materials.add(glowing(LinearRgba::rgb(5.0, 0.4, 0.1))),
        }
    }
}

pub(super) struct ArmedZombieMaterials {
    body: ZombieMaterials,
    brows: Handle<StandardMaterial>,
    teeth: Handle<StandardMaterial>,
}

impl ArmedZombieMaterials {
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        let (skin, shirt) = (Color::srgb(0.10, 0.27, 0.11), Color::srgb(0.42, 0.36, 0.24));
        ArmedZombieMaterials {
            body: ZombieMaterials::new(materials, skin, shirt),
            brows: materials.add(matte(Color::srgb(0.02, 0.05, 0.02))),
            teeth: materials.add(matte(Color::srgb(0.90, 0.86, 0.68))),
        }
    }
}

pub(super) struct BodybuilderMaterials {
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
    pub(super) fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        BodybuilderMaterials {
            skin: materials.add(matte(Color::srgb(0.42, 0.28, 0.48))),
            muscles: materials.add(matte(Color::srgb(0.58, 0.42, 0.64))),
            shorts: materials.add(matte(Color::srgb(0.55, 0.05, 0.06))),
            belt: materials.add(matte(Color::srgb(0.10, 0.07, 0.05))),
            buckle: materials.add(matte(Color::srgb(0.90, 0.70, 0.15))),
            mouth: materials.add(matte(Color::srgb(0.12, 0.02, 0.05))),
            eyes: materials.add(glowing(LinearRgba::rgb(5.0, 0.4, 0.1))),
        }
    }
}

impl ModelAssets {
    /// Add the model of a character to the entity that carries its gameplay components
    pub fn spawn_character(&self, character: &mut ChildSpawnerCommands, model: CharacterModel) {
        match model {
            CharacterModel::Player => self.spawn_player(character),
            CharacterModel::Zombie => self.spawn_unarmed_zombie(character, &self.zombie),
            CharacterModel::ArmedZombie => self.spawn_armed_zombie(character),
            CharacterModel::YellowZombie => {
                self.spawn_unarmed_zombie(character, &self.yellow_zombie);
            }
            CharacterModel::Bodybuilder => self.spawn_bodybuilder(character),
        }
    }

    fn spawn_player(&self, character: &mut ChildSpawnerCommands) {
        let PlayerMaterials {
            skin,
            hair,
            top,
            trousers,
            shoes,
            eyes,
        } = &self.player;

        character
            .spawn((Transform::default(), Visibility::default()))
            .with_children(|body| {
                self.spawn_boxes(
                    body,
                    &[
                        // Hips, torso, neck
                        (Vec3::new(18., 7., 11.), Vec3::new(0., 26., 0.), trousers),
                        (Vec3::new(19., 16., 11.), Vec3::new(0., 37., 0.), top),
                        (Vec3::new(6., 4., 6.), Vec3::new(0., 46., 0.), skin),
                        // Head, eyes
                        (Vec3::new(15., 14., 14.), Vec3::new(0., 54., 0.), skin),
                        (Vec3::new(2.5, 3., 1.), Vec3::new(-3.5, 54., -7.), eyes),
                        (Vec3::new(2.5, 3., 1.), Vec3::new(3.5, 54., -7.), eyes),
                        // Hair: top, fringe, back, both sides
                        (Vec3::new(18., 5., 17.), Vec3::new(0., 62., 0.5), hair),
                        (Vec3::new(17., 3., 2.), Vec3::new(0., 59., -7.5), hair),
                        (Vec3::new(18., 24., 5.), Vec3::new(0., 50.5, 7.5), hair),
                        (Vec3::new(3., 18., 11.), Vec3::new(-8.5, 53., 1.), hair),
                        (Vec3::new(3., 18., 11.), Vec3::new(8.5, 53., 1.), hair),
                    ],
                );

                for side in [-1., 1.] {
                    self.spawn_limb(
                        body,
                        Vec3::new(side * 4.8, HIP_HEIGHT, 0.),
                        Limb {
                            rest: Quat::IDENTITY,
                            swing_angle: side * 0.75,
                        },
                        &[
                            (Vec3::new(8., 21., 8.), Vec3::new(0., -10.5, 0.), trousers),
                            (Vec3::new(8., 4., 12.), Vec3::new(0., -22., -1.5), shoes),
                        ],
                    );
                    // Both hands meet on the gun, held in front of the chest
                    self.spawn_limb(
                        body,
                        Vec3::new(side * 11.5, SHOULDER_HEIGHT, 0.),
                        Limb {
                            rest: Quat::from_rotation_y(side * 0.56)
                                * Quat::from_rotation_x(FRAC_PI_2),
                            swing_angle: 0.05,
                        },
                        &[
                            (Vec3::new(6., 7., 6.), Vec3::new(0., -2., 0.), top),
                            (Vec3::new(5., 14., 5.), Vec3::new(0., -12., 0.), skin),
                        ],
                    );
                }

                self.spawn_boxes(
                    body,
                    &[
                        (
                            Vec3::new(3.5, 4.5, 15.),
                            Vec3::new(0., 45., -24.),
                            &self.gun,
                        ),
                        (Vec3::new(3., 7., 4.), Vec3::new(0., 40.5, -19.), &self.gun),
                    ],
                );
            });
    }

    /// A zombie with its arms stretched out in front
    fn spawn_unarmed_zombie(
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
                        rest: Quat::from_rotation_x(FRAC_PI_2 - 0.12 + side * 0.15),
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
    fn spawn_armed_zombie(&self, character: &mut ChildSpawnerCommands) {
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

    /// A zombie with a small head on huge shoulders, showing off its muscles
    fn spawn_bodybuilder(&self, character: &mut ChildSpawnerCommands) {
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

    /// A limb turning around `joint`. The boxes are placed relatively to the joint, the limb
    /// hanging down.
    fn spawn_limb(
        &self,
        body: &mut ChildSpawnerCommands,
        joint: Vec3,
        limb: Limb,
        boxes: &[BoxPart],
    ) {
        body.spawn((
            limb,
            Transform::from_translation(joint).with_rotation(limb.rest),
            Visibility::default(),
        ))
        .with_children(|limb| self.spawn_boxes(limb, boxes));
    }

    /// A box turned by `angle` around the axis the character looks along
    fn spawn_tilted_box(&self, parent: &mut ChildSpawnerCommands, part: BoxPart, angle: f32) {
        let (size, center, material) = part;
        parent
            .spawn((
                self.box_part(part),
                FlashingPart {
                    material: material.clone(),
                },
            ))
            .insert(
                Transform::from_translation(center)
                    .with_rotation(Quat::from_rotation_z(angle))
                    .with_scale(size),
            );
    }

    fn spawn_boxes(&self, parent: &mut ChildSpawnerCommands, boxes: &[BoxPart]) {
        for part in boxes {
            parent.spawn((
                self.box_part(*part),
                FlashingPart {
                    material: part.2.clone(),
                },
            ));
        }
    }
}

/// What carries the boxes of a zombie: it starts below the ground, and climbs out of it
fn rising_body() -> impl Bundle {
    (
        Transform::from_xyz(0., -RISE_DEPTH, 0.),
        Visibility::default(),
        RiseFromGround::new(RISE_DEPTH),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_MODELS: [CharacterModel; 5] = [
        CharacterModel::Player,
        CharacterModel::Zombie,
        CharacterModel::ArmedZombie,
        CharacterModel::YellowZombie,
        CharacterModel::Bodybuilder,
    ];

    /// A world with a single character
    fn world_with(model: CharacterModel) -> World {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<ModelAssets>();
        world.resource_scope(|world, models: Mut<ModelAssets>| {
            world
                .commands()
                .spawn(Transform::default())
                .with_children(|character| models.spawn_character(character, model));
        });
        world.flush();
        world
    }

    #[test]
    fn characters_have_two_arms_and_two_legs() {
        for model in ALL_MODELS {
            let mut world = world_with(model);

            assert_eq!(world.query::<&Limb>().iter(&world).count(), 4, "{model:?}");
        }
    }

    #[test]
    fn whole_body_flashes_on_a_hit() {
        for model in ALL_MODELS {
            let mut world = world_with(model);

            assert!(world.query::<&FlashingPart>().iter(&world).count() > 10);
        }
    }

    #[test]
    fn only_the_player_and_the_armed_zombie_hold_a_gun() {
        for model in ALL_MODELS {
            let mut world = world_with(model);
            let gun = world.resource::<ModelAssets>().gun.clone();

            let has_gun = world
                .query::<&FlashingPart>()
                .iter(&world)
                .any(|part| part.material == gun);
            let is_armed = matches!(model, CharacterModel::Player | CharacterModel::ArmedZombie);
            assert_eq!(has_gun, is_armed, "{model:?}");
        }
    }

    #[test]
    fn only_zombies_rise_from_the_ground() {
        for model in ALL_MODELS {
            let mut world = world_with(model);

            let expected_count = usize::from(model != CharacterModel::Player);
            let count = world.query::<&RiseFromGround>().iter(&world).count();
            assert_eq!(count, expected_count, "{model:?}");
        }
    }
}
