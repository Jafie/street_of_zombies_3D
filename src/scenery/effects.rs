//! The fires, the smoke and everything else that moves on its own: see `effects.wesl`.
//!
//! Every effect is a single mesh that never changes on the CPU, so a hundred flames cost as much as
//! one box.

use std::collections::BTreeMap;

use bevy::asset::{embedded_asset, RenderAssetUsages};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::NoAutoAabb;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::blueprint::{random, EffectKind, Placed};
use crate::math::ground_to_world;

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "effects.wesl");
    app.add_plugins(MaterialPlugin::<EffectMaterial>::default());
}

/// How the particles of an effect look and move. The same as `Effect` in the shader.
#[derive(ShaderType, Clone, Debug)]
struct EffectSettings {
    start_color: Vec4,
    end_color: Vec4,
    /// Rise, fall, distance to the center at the beginning and at the end
    path: Vec4,
    /// Size at the beginning and at the end, duration in seconds, stretch
    shape: Vec4,
    /// Sway, its speed, softness of the border, blinking
    style: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(EffectKey)]
pub struct EffectMaterial {
    #[uniform(0)]
    settings: EffectSettings,
    is_soft: bool,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct EffectKey {
    is_soft: bool,
}

impl From<&EffectMaterial> for EffectKey {
    fn from(material: &EffectMaterial) -> Self {
        EffectKey {
            is_soft: material.is_soft,
        }
    }
}

impl Material for EffectMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://street_of_zombies_3d/scenery/effects.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://street_of_zombies_3d/scenery/effects.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.is_soft {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.is_soft {
            descriptor.vertex.shader_defs.push("SOFT".into());
            if let Some(fragment) = &mut descriptor.fragment {
                fragment.shader_defs.push("SOFT".into());
            }
        }
        // The particles always face the camera
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

impl EffectKind {
    fn particle_count(self) -> u32 {
        match self {
            EffectKind::Flames => 34,
            EffectKind::Smoke => 11,
            EffectKind::Sparks => 12,
            EffectKind::Steam => 7,
            EffectKind::Fountain => 46,
            EffectKind::Fireflies => 12,
        }
    }

    /// The corners of a particle: a flame is a kite, what is soft is an octagon around a disc
    fn outline(self) -> Vec<Vec2> {
        if self.is_soft() {
            // Large enough for the disc of radius 1 to fit inside
            return (0..8)
                .map(|index| Vec2::from_angle(index as f32 * std::f32::consts::FRAC_PI_4) * 1.083)
                .collect();
        }
        vec![
            Vec2::new(0.0, -0.75),
            Vec2::new(0.72, -0.1),
            Vec2::new(0.0, 1.35),
            Vec2::new(-0.72, -0.1),
        ]
    }

    fn is_soft(self) -> bool {
        matches!(self, EffectKind::Smoke | EffectKind::Steam)
    }

    /// Half of the box in which the effect stays, and its center above its position
    fn reach(self) -> (Vec3, f32) {
        match self {
            EffectKind::Flames => (Vec3::new(45.0, 62.0, 45.0), 40.0),
            EffectKind::Smoke => (Vec3::new(145.0, 170.0, 145.0), 130.0),
            EffectKind::Sparks => (Vec3::new(70.0, 90.0, 70.0), 70.0),
            EffectKind::Steam => (Vec3::new(75.0, 85.0, 75.0), 60.0),
            EffectKind::Fountain => (Vec3::new(50.0, 45.0, 50.0), -12.0),
            EffectKind::Fireflies => (Vec3::new(170.0, 40.0, 170.0), 15.0),
        }
    }

    fn settings(self) -> EffectSettings {
        match self {
            EffectKind::Flames => EffectSettings {
                start_color: Vec4::new(4.6, 1.75, 0.22, 1.0),
                end_color: Vec4::new(1.7, 0.10, 0.01, 1.0),
                path: Vec4::new(74.0, 0.0, 25.0, 5.0),
                shape: Vec4::new(11.5, 0.5, 0.95, 1.35),
                style: Vec4::new(9.0, 5.0, 0.0, 0.0),
            },
            EffectKind::Smoke => EffectSettings {
                start_color: Vec4::new(0.085, 0.045, 0.035, 0.50),
                end_color: Vec4::new(0.020, 0.024, 0.036, 0.20),
                path: Vec4::new(165.0, 0.0, 8.0, 52.0),
                shape: Vec4::new(15.0, 52.0, 4.6, 1.0),
                style: Vec4::new(24.0, 0.7, 0.85, 0.0),
            },
            EffectKind::Sparks => EffectSettings {
                start_color: Vec4::new(12.0, 5.5, 1.2, 1.0),
                end_color: Vec4::new(6.0, 0.8, 0.05, 1.0),
                path: Vec4::new(125.0, 0.0, 16.0, 46.0),
                shape: Vec4::new(1.7, 0.2, 1.9, 1.0),
                style: Vec4::new(22.0, 2.6, 0.0, 0.0),
            },
            EffectKind::Steam => EffectSettings {
                start_color: Vec4::new(0.30, 0.34, 0.42, 0.22),
                end_color: Vec4::new(0.22, 0.26, 0.34, 0.08),
                path: Vec4::new(72.0, 0.0, 5.0, 24.0),
                shape: Vec4::new(7.0, 28.0, 3.4, 1.0),
                style: Vec4::new(14.0, 0.8, 1.0, 0.0),
            },
            EffectKind::Fountain => EffectSettings {
                start_color: Vec4::new(0.55, 0.78, 1.05, 1.0),
                end_color: Vec4::new(0.16, 0.30, 0.46, 1.0),
                path: Vec4::new(78.0, 104.0, 2.0, 46.0),
                shape: Vec4::new(2.0, 2.6, 1.15, 1.2),
                style: Vec4::new(0.0, 0.0, 0.0, 0.0),
            },
            EffectKind::Fireflies => EffectSettings {
                start_color: Vec4::new(2.6, 5.4, 0.7, 1.0),
                end_color: Vec4::new(2.6, 5.4, 0.7, 1.0),
                path: Vec4::new(26.0, 14.0, 135.0, 120.0),
                shape: Vec4::new(1.7, 0.3, 9.0, 1.0),
                style: Vec4::new(34.0, 0.7, 0.0, 1.0),
            },
        }
    }

    /// All the particles, on top of each other: the shader spreads them. The position of a vertex is
    /// the random numbers of its particle.
    fn mesh(self) -> Mesh {
        let outline = self.outline();
        let mut seeds = Vec::new();
        let mut corners = Vec::new();
        let mut indices = Vec::new();
        for particle in 0..self.particle_count() {
            let first = seeds.len() as u32;
            // Evenly spread in time: the effect never stops
            let seed = [
                particle as f32 / self.particle_count() as f32,
                random(particle as f32, 1.0),
                random(particle as f32, 2.0),
            ];
            for corner in &outline {
                seeds.push(seed);
                corners.push(corner.to_array());
            }
            for index in 1..outline.len() as u32 - 1 {
                indices.extend([first, first + index, first + index + 1]);
            }
        }

        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, seeds)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners)
        .with_inserted_indices(Indices::U32(indices))
    }
}

/// Spawn the effects of the city, those of the same kind sharing their mesh and their material
pub fn spawn_effects(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<EffectMaterial>,
    effects: &[Placed<EffectKind>],
) {
    let mut models = BTreeMap::new();

    for effect in effects {
        let (mesh, material) = models.entry(effect.kind).or_insert_with(|| {
            (
                meshes.add(effect.kind.mesh()),
                materials.add(EffectMaterial {
                    settings: effect.kind.settings(),
                    is_soft: effect.kind.is_soft(),
                }),
            )
        });
        let (half_size, height) = effect.kind.reach();

        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(ground_to_world(effect.position, effect.height))
                .with_scale(Vec3::splat(effect.scale)),
            // The mesh does not know where the shader sends its particles
            Aabb::from_min_max(Vec3::Y * height - half_size, Vec3::Y * height + half_size),
            NoAutoAabb,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [EffectKind; 6] = [
        EffectKind::Flames,
        EffectKind::Smoke,
        EffectKind::Sparks,
        EffectKind::Steam,
        EffectKind::Fountain,
        EffectKind::Fireflies,
    ];

    #[test]
    fn every_particle_has_its_own_random_numbers() {
        for kind in KINDS {
            let corner_count = kind.outline().len();
            let expected = kind.particle_count() as usize * corner_count;

            assert_eq!(kind.mesh().count_vertices(), expected, "{kind:?}");
        }
    }

    /// What goes out of its box would disappear at the border of the screen while still in view
    #[test]
    fn particles_stay_in_their_box() {
        for kind in KINDS {
            let settings = kind.settings();
            let (half_size, center) = kind.reach();
            for step in 0..=20 {
                let age = step as f32 / 20.0;
                let size = settings.shape.x.lerp(settings.shape.y, age) * 1.3;
                let radius = settings.path.z.lerp(settings.path.w, age);
                let side = radius + settings.style.x * age + size;
                let fall = settings.path.y * age * age;
                let top = settings.path.x * age * 1.2 - fall + size * 1.35 * settings.shape.w;
                let bottom = settings.path.x * age * 0.7 - fall - size * settings.shape.w;

                assert!(side <= half_size.x + 0.1, "{kind:?} {side}");
                assert!(top <= center + half_size.y, "{kind:?} {top}");
                assert!(bottom >= center - half_size.y, "{kind:?} {bottom}");
            }
        }
    }
}
