//! The material of the whole city: see `city.wesl`

use bevy::asset::embedded_asset;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::game::GameSet;
use crate::player::Player;

/// The middle of the body of the player, which nothing shall hide
const PLAYER_HEIGHT: f32 = 30.0;
/// The shader only hears about the player when they moved that much
const PLAYER_STEP: f32 = 2.0;

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "city.wesl");
    app.add_plugins(MaterialPlugin::<CityMaterial>::default())
        .add_systems(Update, show_player_system.in_set(GameSet::Presentation));
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(CityKey)]
pub struct CityMaterial {
    /// Position of the player in the world, and 1 when there is one
    #[uniform(0)]
    player: Vec4,
    #[texture(1)]
    #[sampler(2)]
    noise: Handle<Image>,
    is_see_through: bool,
}

/// What changes the shader itself
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CityKey {
    is_see_through: bool,
}

impl From<&CityMaterial> for CityKey {
    fn from(material: &CityMaterial) -> Self {
        CityKey {
            is_see_through: material.is_see_through,
        }
    }
}

impl CityMaterial {
    /// For the ground. Nothing is ever behind it, so it skips the test.
    pub fn ground(noise: Handle<Image>) -> Self {
        CityMaterial {
            player: Vec4::ZERO,
            noise,
            is_see_through: false,
        }
    }

    /// For what stands on the ground: it lets the player be seen behind it
    pub fn standing(noise: Handle<Image>) -> Self {
        CityMaterial {
            is_see_through: true,
            ..CityMaterial::ground(noise)
        }
    }
}

impl Material for CityMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://street_of_zombies_3d/scenery/city.wesl".into()
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.is_see_through {
            if let Some(fragment) = &mut descriptor.fragment {
                fragment.shader_defs.push("SEE_THROUGH".into());
            }
        }
        Ok(())
    }
}

/// Tell the shader where the player is
fn show_player_system(
    player: Query<&Transform, With<Player>>,
    mut materials: ResMut<Assets<CityMaterial>>,
    mut shown: Local<Vec4>,
) {
    let position = match player.single() {
        Ok(transform) => (transform.translation.with_y(PLAYER_HEIGHT)).extend(1.0),
        Err(_) => shown.with_w(0.0),
    };
    if position.distance(*shown) < PLAYER_STEP && position.w == shown.w {
        return;
    }

    *shown = position;
    for (_, material) in materials.iter_mut() {
        if material.is_see_through {
            material.player = position;
        }
    }
}
