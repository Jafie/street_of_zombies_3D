//! The 3D models of the game. They are all assembled from boxes and a few simple shapes, so there
//! is no model file to load.

mod character;
mod item;

pub use character::{
    player_arm_rest, zombie_arm_rest, CharacterModel, PlayerPart, PLAYER_GUN_POSITION,
    PLAYER_SHIN_LENGTH, PLAYER_THIGH_LENGTH,
};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    // Created while the app is built rather than by a startup system, so every schedule can use it:
    // the `OnEnter` of the initial state runs before `PreStartup`.
    app.init_resource::<ModelAssets>();
}

/// Meshes and materials shared by every model. Sharing them lets the GPU draw all the zombies in a
/// few batches.
#[derive(Resource)]
pub struct ModelAssets {
    /// Box of size 1, scaled into every box of the models
    cube: Handle<Mesh>,
    /// Ball of diameter 1
    pub ball: Handle<Mesh>,
    player: character::PlayerMaterials,
    zombie: character::ZombieMaterials,
    yellow_zombie: character::ZombieMaterials,
    armed_zombie: character::ArmedZombieMaterials,
    bodybuilder: character::BodybuilderMaterials,
    gun: Handle<StandardMaterial>,
    /// Replaces the materials of a zombie while it flashes
    pub red_flash: Handle<StandardMaterial>,
    /// Replaces the materials of the player while they flash
    pub white_flash: Handle<StandardMaterial>,
    player_projectile: Handle<StandardMaterial>,
    ennemy_projectile: Handle<StandardMaterial>,
    rocket: Handle<StandardMaterial>,
    warhead: Handle<StandardMaterial>,
    boomerang: Handle<StandardMaterial>,
}

impl FromWorld for ModelAssets {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let cube = meshes.add(Cuboid::from_length(1.0));
        let ball = meshes.add(Sphere::new(0.5));

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        ModelAssets {
            cube,
            ball,
            player: character::PlayerMaterials::new(&mut materials),
            zombie: character::ZombieMaterials::green(&mut materials),
            yellow_zombie: character::ZombieMaterials::yellow(&mut materials),
            armed_zombie: character::ArmedZombieMaterials::new(&mut materials),
            bodybuilder: character::BodybuilderMaterials::new(&mut materials),
            gun: materials.add(matte(Color::srgb(0.10, 0.10, 0.12))),
            red_flash: materials.add(glowing(LinearRgba::rgb(3.0, 0.15, 0.1))),
            white_flash: materials.add(glowing(LinearRgba::rgb(3.0, 3.0, 3.0))),
            player_projectile: materials.add(glowing(LinearRgba::rgb(9.0, 7.5, 4.0))),
            ennemy_projectile: materials.add(glowing(LinearRgba::rgb(12.0, 0.6, 0.3))),
            rocket: materials.add(matte(Color::srgb(0.75, 0.77, 0.80))),
            warhead: materials.add(matte(Color::srgb(0.85, 0.10, 0.08))),
            boomerang: materials.add(glowing(LinearRgba::rgb(0.3, 3.0, 1.4))),
        }
    }
}

/// A mesh of a model that flashes on a hit. Keeps its normal material, to restore it afterwards.
#[derive(Component)]
pub struct FlashingPart {
    pub material: Handle<StandardMaterial>,
}

/// A box of a model: its size, the position of its center, and its material
pub type BoxPart<'a> = (Vec3, Vec3, &'a Handle<StandardMaterial>);

impl ModelAssets {
    /// The mesh of a box, alone or as a child of a model
    pub fn box_part(&self, (size, center, material): BoxPart) -> impl Bundle {
        (
            Mesh3d(self.cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(center).with_scale(size),
        )
    }

    /// The tracer of a bullet, along its direction
    pub fn player_projectile(&self) -> impl Bundle {
        (
            Mesh3d(self.cube.clone()),
            MeshMaterial3d(self.player_projectile.clone()),
            Transform::from_scale(Vec3::new(2.5, 2.5, 16.0)),
            NotShadowCaster,
        )
    }

    /// The burning ball thrown by the zombies
    pub fn ennemy_projectile(&self) -> impl Bundle {
        (
            Mesh3d(self.ball.clone()),
            MeshMaterial3d(self.ennemy_projectile.clone()),
            Transform::from_scale(Vec3::splat(9.0)),
            NotShadowCaster,
        )
    }
}

/// A material without shine
pub fn matte(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.95,
        reflectance: 0.2,
        ..Default::default()
    }
}

/// A material shining by itself. Channels above 1 also bloom.
pub fn glowing(emissive: LinearRgba) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        emissive,
        ..Default::default()
    }
}
