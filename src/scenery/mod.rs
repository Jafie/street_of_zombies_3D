//! The street around the fight: ground, buildings and lights. It is only decoration: nothing here
//! blocks a character or a projectile, so whatever stands inside the arena is flat or tiny, and
//! everything tall is outside.

mod ground;
mod surroundings;

use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::prelude::*;

use crate::math::ground_to_world;
use crate::model::{glowing, matte, ModelAssets};

const MOON_COLOR: Color = Color::srgb(0.72, 0.80, 1.0);
const MOON_ILLUMINANCE: f32 = 5600.0;
/// Where the moon light comes from: behind the camera, on the left, so the characters are lit on
/// the side we see and their shadows stay visible
const MOON_DIRECTION: Vec3 = Vec3::new(-0.55, 1.0, 0.45);
/// Range of distances from the camera in which shadows are drawn. It just covers the arena, to use
/// all the resolution of the shadow map on it.
const SHADOW_MINIMUM_DISTANCE: f32 = 150.0;
const SHADOW_MAXIMUM_DISTANCE: f32 = 1500.0;
const SHADOW_MAP_SIZE: usize = 4096;

const AMBIENT_COLOR: Color = Color::srgb(0.62, 0.70, 1.0);
const AMBIENT_BRIGHTNESS: f32 = 420.0;

pub fn plugin(app: &mut App) {
    app.insert_resource(DirectionalLightShadowMap {
        size: SHADOW_MAP_SIZE,
    })
    .insert_resource(GlobalAmbientLight {
        color: AMBIENT_COLOR,
        brightness: AMBIENT_BRIGHTNESS,
        ..Default::default()
    })
    .add_systems(Startup, (spawn_moon_system, spawn_scenery_system));
}

fn spawn_moon_system(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: MOON_COLOR,
            illuminance: MOON_ILLUMINANCE,
            shadow_maps_enabled: true,
            ..Default::default()
        },
        // A single cascade: WebGL2 does not support more
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: SHADOW_MINIMUM_DISTANCE,
            maximum_distance: SHADOW_MAXIMUM_DISTANCE,
            ..Default::default()
        }
        .build(),
        Transform::from_translation(MOON_DIRECTION).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn spawn_scenery_system(
    mut commands: Commands,
    models: Res<ModelAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut builder = SceneryBuilder {
        commands: &mut commands,
        models: &models,
        cone: meshes.add(Cone::new(0.5, 1.0).mesh().resolution(7)),
        materials: &mut materials,
    };

    ground::build(&mut builder);
    surroundings::build(&mut builder);
}

/// Spawns the pieces of the scenery. Positions are on the ground, like in the rest of the game.
struct SceneryBuilder<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    models: &'a ModelAssets,
    /// Cone of diameter and height 1
    cone: Handle<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
}

impl SceneryBuilder<'_, '_, '_> {
    fn matte(&mut self, red: f32, green: f32, blue: f32) -> Handle<StandardMaterial> {
        self.materials.add(matte(Color::srgb(red, green, blue)))
    }

    fn glowing(&mut self, red: f32, green: f32, blue: f32) -> Handle<StandardMaterial> {
        self.materials
            .add(glowing(LinearRgba::rgb(red, green, blue)))
    }

    /// A box centered on `center`, from `bottom` to `bottom + height` above the ground. `size` is
    /// its width (x) and depth (y) on the ground.
    fn block(
        &mut self,
        center: Vec2,
        bottom: f32,
        size: Vec2,
        height: f32,
        material: &Handle<StandardMaterial>,
    ) {
        self.commands.spawn(self.models.box_part((
            Vec3::new(size.x, height, size.y),
            ground_to_world(center, bottom + height / 2.0),
            material,
        )));
    }

    /// A cone standing at `bottom` above the ground
    fn spike(
        &mut self,
        center: Vec2,
        bottom: f32,
        diameter: f32,
        height: f32,
        material: &Handle<StandardMaterial>,
    ) {
        self.commands.spawn((
            Mesh3d(self.cone.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(ground_to_world(center, bottom + height / 2.0))
                .with_scale(Vec3::new(diameter, height, diameter)),
        ));
    }
}
