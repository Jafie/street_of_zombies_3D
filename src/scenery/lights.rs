//! The lights of the city: the moon, the lamps and the fires.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::asset::{embedded_asset, RenderAssetUsages};
use bevy::light::{
    CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster, NotShadowReceiver,
};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use super::blueprint::{LightKind, Placed};
use crate::game::GameSet;
use crate::math::ground_to_world;
use crate::player::Player;

const MOON_COLOR: Color = Color::srgb(0.62, 0.74, 1.0);
const MOON_ILLUMINANCE: f32 = 6000.0;
/// Where the moon light comes from: behind the camera, on the left, so the characters are lit on
/// the side we see and their shadows stay visible
const MOON_DIRECTION: Vec3 = Vec3::new(-0.55, 1.0, 0.45);
/// Range of distances from the camera in which shadows are drawn. It just covers what the camera
/// sees, to use all the resolution of the shadow map on it.
const SHADOW_MINIMUM_DISTANCE: f32 = 150.0;
const SHADOW_MAXIMUM_DISTANCE: f32 = 1500.0;
const SHADOW_MAP_SIZE: usize = 2048;

const AMBIENT_COLOR: Color = Color::srgb(0.55, 0.65, 1.0);
const AMBIENT_BRIGHTNESS: f32 = 430.0;

const PLAYER_LIGHT_INTENSITY: f32 = 1.3e8;

/// Radius of the beam of a lamp on the ground
const BEAM_RADIUS: f32 = 96.0;
/// Its radius at the lamp, compared to the one on the ground
const BEAM_TOP_RADIUS: f32 = 0.09;
const BEAM_SIDES: u32 = 18;

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "beam.wesl");
    app.add_plugins(MaterialPlugin::<BeamMaterial>::default())
        .insert_resource(DirectionalLightShadowMap {
            size: SHADOW_MAP_SIZE,
        })
        .insert_resource(GlobalAmbientLight {
            color: AMBIENT_COLOR,
            brightness: AMBIENT_BRIGHTNESS,
            ..Default::default()
        })
        .add_observer(light_player)
        .add_systems(Startup, spawn_moon_system)
        .add_systems(
            Update,
            (flicker_system, police_lights_system).in_set(GameSet::Presentation),
        );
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

/// A faint light follows the player, to see them and what comes close in the darkest places
fn light_player(event: On<Add<Player>>, mut commands: Commands) {
    let light = commands
        .spawn((
            PointLight {
                // Wide, to not be reflected by the wet road like a lamp
                radius: 80.0,
                ..point_light(0.86, 0.92, 1.0, PLAYER_LIGHT_INTENSITY, 190.0)
            },
            Transform::from_xyz(0.0, 110.0, 30.0),
        ))
        .id();
    commands.entity(event.entity).add_child(light);
}

/// The light of a lamp visible in the mist: see `beam.wesl`
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct BeamMaterial {
    /// Its color, and 1 when it has failures
    #[uniform(0)]
    light: Vec4,
}

impl Material for BeamMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://street_of_zombies_3d/scenery/beam.wesl".into()
    }

    /// Without opacity, this is the same as adding the light to what is behind
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// How the brightness of a light changes
#[derive(Component, Clone, Copy, Debug)]
enum Flicker {
    /// Dances like a flame, each one in its own way
    Fire { phase: f32 },
    /// Goes out for a moment from time to time
    Failure,
}

impl Flicker {
    /// Part of the full brightness, from 0 to 1
    fn level(self, time: f32) -> f32 {
        match self {
            Flicker::Fire { phase } => {
                let time = time + phase;
                0.78 + 0.10 * (9.0 * time).sin()
                    + 0.07 * (14.3 * time).sin()
                    + 0.05 * (23.1 * time).sin()
            }
            Flicker::Failure => failure(time),
        }
    }
}

/// The same as `failure` in beam.wesl, for the beam to follow its lamp
fn failure(time: f32) -> f32 {
    let wave = (7.0 * time).sin() + (11.3 * time).sin() + (23.7 * time).sin();
    let progress = ((wave + 1.2) / 0.5).clamp(0.0, 1.0);

    0.12f32.lerp(1.0, progress * progress * (3.0 - 2.0 * progress))
}

/// The brightness of a light that changes, at its best
#[derive(Component)]
struct FullIntensity(f32);

#[derive(Component)]
struct PoliceLight;

/// None of them has shadows: the moon is enough to put everything on the ground, and each of these
/// shadows would draw the city again
fn point_light(red: f32, green: f32, blue: f32, intensity: f32, range: f32) -> PointLight {
    PointLight {
        color: Color::srgb(red, green, blue),
        intensity,
        range,
        ..Default::default()
    }
}

fn spot_light(red: f32, green: f32, blue: f32, intensity: f32, range: f32) -> SpotLight {
    SpotLight {
        color: Color::srgb(red, green, blue),
        intensity,
        range,
        inner_angle: 0.35,
        outer_angle: 1.05,
        ..Default::default()
    }
}

/// A cone 1 high, of radius 1 at its bottom and open at both ends. The second texture coordinate goes
/// from 0 at the bottom to 1 at the top.
fn beam_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut heights = Vec::new();
    let mut indices = Vec::new();

    for index in 0..=BEAM_SIDES {
        let direction = Vec2::from_angle(index as f32 * 2.0 * PI / BEAM_SIDES as f32);
        for (radius, height) in [(1.0, 0.0), (BEAM_TOP_RADIUS, 1.0)] {
            let side = direction * radius;
            positions.push([side.x, height - 0.5, side.y]);
            normals.push([direction.x, 0.0, direction.y]);
            heights.push([0.0, height]);
        }
        if index < BEAM_SIDES {
            let first = 2 * index;
            indices.extend([first, first + 1, first + 2, first + 2, first + 1, first + 3]);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, heights)
    .with_inserted_indices(Indices::U32(indices))
}

/// Spawn the lights of the city, with the beams of the street lamps
pub fn spawn_lights(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<BeamMaterial>,
    lights: &[Placed<LightKind>],
) {
    let beam = meshes.add(beam_mesh());
    let warm_beam = materials.add(BeamMaterial {
        light: Vec4::new(0.30, 0.18, 0.075, 0.0),
    });
    let broken_beam = materials.add(BeamMaterial {
        light: Vec4::new(0.30, 0.18, 0.075, 1.0),
    });
    let cold_beam = materials.add(BeamMaterial {
        light: Vec4::new(0.24, 0.23, 0.20, 0.0),
    });

    for light in lights {
        let transform = Transform::from_translation(ground_to_world(light.position, light.height));
        // The spot lights look along -z
        let downwards = transform.with_rotation(Quat::from_rotation_x(-FRAC_PI_2));
        let lamp = spot_light(1.0, 0.66, 0.32, 2.2e9, 280.0);
        let flicker_phase = light.position.x * 0.37 + light.position.y * 0.71;

        match light.kind {
            LightKind::StreetLamp => {
                commands.spawn((lamp, downwards));
            }
            LightKind::BrokenLamp => {
                let intensity = FullIntensity(lamp.intensity);
                commands.spawn((lamp, downwards, Flicker::Failure, intensity));
            }
            LightKind::Floodlight => {
                commands.spawn((spot_light(1.0, 0.90, 0.76, 2.2e9, 330.0), downwards));
            }
            LightKind::Lantern => {
                commands.spawn((point_light(1.0, 0.64, 0.32, 2.1e8, 170.0), transform));
            }
            LightKind::Fire => {
                let fire = point_light(1.0, 0.38, 0.09, 6.3e8 * light.scale, 260.0);
                let intensity = FullIntensity(fire.intensity);
                let flicker = Flicker::Fire {
                    phase: flicker_phase.rem_euclid(2.0 * PI),
                };
                commands.spawn((fire, transform, flicker, intensity));
            }
            LightKind::Neon => {
                commands.spawn((point_light(1.0, 0.20, 0.36, 2.5e8, 220.0), transform));
            }
            LightKind::Room => {
                commands.spawn((point_light(1.0, 0.74, 0.44, 1.9e8, 200.0), transform));
            }
            LightKind::Police => {
                let intensity = 3.2e8;
                commands.spawn((
                    point_light(1.0, 0.1, 0.1, intensity, 240.0),
                    transform,
                    PoliceLight,
                ));
            }
        }

        let beam_material = match light.kind {
            LightKind::StreetLamp => &warm_beam,
            LightKind::BrokenLamp => &broken_beam,
            LightKind::Floodlight => &cold_beam,
            _ => continue,
        };
        commands.spawn((
            Mesh3d(beam.clone()),
            MeshMaterial3d(beam_material.clone()),
            Transform::from_translation(ground_to_world(light.position, light.height / 2.0))
                .with_scale(Vec3::new(BEAM_RADIUS, light.height, BEAM_RADIUS)),
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

fn flicker_system(
    time: Res<Time>,
    mut lights: Query<(
        &Flicker,
        &FullIntensity,
        Option<&mut PointLight>,
        Option<&mut SpotLight>,
    )>,
) {
    // The same clock as the shaders
    let time = time.elapsed_secs_wrapped();

    for (flicker, full_intensity, point_light, spot_light) in lights.iter_mut() {
        let intensity = full_intensity.0 * flicker.level(time);
        if let Some(mut light) = point_light {
            light.intensity = intensity;
        }
        if let Some(mut light) = spot_light {
            light.intensity = intensity;
        }
    }
}

/// The police lights turn from red to blue, along with the bulbs drawn by `city.wesl`
fn police_lights_system(time: Res<Time>, mut lights: Query<&mut PointLight, With<PoliceLight>>) {
    let is_red = (time.elapsed_secs_wrapped() * 1.1).fract() < 0.5;
    let color = if is_red {
        Color::srgb(1.0, 0.08, 0.06)
    } else {
        Color::srgb(0.10, 0.22, 1.0)
    };

    for mut light in lights.iter_mut() {
        if light.color != color {
            light.color = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_never_go_over_their_full_brightness() {
        for flicker in [Flicker::Fire { phase: 1.3 }, Flicker::Failure] {
            let levels: Vec<f32> = (0..2000)
                .map(|step| flicker.level(step as f32 * 0.016))
                .collect();

            assert!(levels.iter().all(|level| (0.1..=1.001).contains(level)));
            // They do change
            assert!(levels.iter().any(|level| *level < 0.65));
            assert!(levels.iter().any(|level| *level > 0.9));
        }
    }

    #[test]
    fn broken_lamp_is_lit_most_of_the_time() {
        let lit = (0..2000).filter(|step| failure(*step as f32 * 0.016) > 0.9);

        assert!(lit.count() > 1200);
    }
}
