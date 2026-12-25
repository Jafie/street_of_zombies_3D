//! The city around the fight: a crossroads between a park, a destroyed house, a construction site and
//! a café.
//!
//! Everything is drawn once into a [`Blueprint`]. The rules of the game take the obstacles from it,
//! and the screen takes the shapes, the lights and the effects.

mod blueprint;
mod border;
mod cafe;
mod city;
mod construction;
mod effects;
mod house;
mod lights;
mod noise;
mod palette;
mod park;
mod props;
mod street;
mod vehicle;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use self::blueprint::Blueprint;
use self::city::CityMaterial;
use self::effects::EffectMaterial;
use self::lights::BeamMaterial;
use crate::physics::Obstacles;

/// Put the obstacles of the city on the map
pub fn map_plugin(app: &mut App) {
    let blueprint = draw_city();

    app.insert_resource(Obstacles::new(&blueprint.obstacles))
        .insert_resource(City(blueprint));
}

/// Show the city. It needs `map_plugin`.
pub fn plugin(app: &mut App) {
    app.add_plugins((city::plugin, effects::plugin, lights::plugin))
        .add_systems(Startup, spawn_city_system);
}

/// The city, until it is shown
#[derive(Resource)]
struct City(Blueprint);

fn draw_city() -> Blueprint {
    let mut blueprint = Blueprint::default();

    street::draw(&mut blueprint);
    park::draw(&mut blueprint);
    house::draw(&mut blueprint);
    construction::draw(&mut blueprint);
    cafe::draw(&mut blueprint);
    border::draw(&mut blueprint);
    blueprint
}

/// The obstacles of the real map, for the tests
#[cfg(test)]
pub fn city_obstacles() -> Obstacles {
    Obstacles::new(&draw_city().obstacles)
}

fn spawn_city_system(
    mut commands: Commands,
    city: Res<City>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut city_materials: ResMut<Assets<CityMaterial>>,
    mut effect_materials: ResMut<Assets<EffectMaterial>>,
    mut beam_materials: ResMut<Assets<BeamMaterial>>,
) {
    let City(blueprint) = &*city;
    let noise = images.add(noise::noise_image());

    commands.spawn((
        Mesh3d(meshes.add(blueprint.ground.to_mesh())),
        MeshMaterial3d(city_materials.add(CityMaterial::ground(noise.clone()))),
        // Its shadow would be below it
        NotShadowCaster,
    ));
    let material = city_materials.add(CityMaterial::standing(noise));
    for chunk in blueprint.chunks() {
        commands.spawn((
            Mesh3d(meshes.add(chunk.to_mesh())),
            MeshMaterial3d(material.clone()),
        ));
    }

    effects::spawn_effects(
        &mut commands,
        &mut meshes,
        &mut effect_materials,
        &blueprint.effects,
    );
    lights::spawn_lights(
        &mut commands,
        &mut meshes,
        &mut beam_materials,
        &blueprint.lights,
    );

    // The meshes are on their way to the GPU: nothing needs the drawing anymore
    commands.remove_resource::<City>();
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use self::blueprint::{EffectKind, LightKind};
    use super::*;
    use crate::game::ARENA_HALF_SIZE;

    /// Radius of a character on the ground
    const BODY: f32 = 17.0;
    const STEP: f32 = 15.0;

    /// Every place the player can walk to from the crossroads, one every few steps
    fn places_to_walk(obstacles: &Obstacles) -> Vec<Vec2> {
        let size = (2.0 * ARENA_HALF_SIZE / STEP).as_ivec2();
        let place = |cell: IVec2| cell.as_vec2() * STEP - ARENA_HALF_SIZE;
        let start = size / 2;
        let mut is_seen = vec![false; ((size.x + 1) * (size.y + 1)) as usize];
        is_seen[(start.y * (size.x + 1) + start.x) as usize] = true;
        let mut waiting = VecDeque::from([start]);
        let mut places = Vec::new();

        while let Some(cell) = waiting.pop_front() {
            places.push(place(cell));
            for step in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
                let next = cell + step;
                if next.cmplt(IVec2::ZERO).any() || next.cmpgt(size).any() {
                    continue;
                }
                let index = (next.y * (size.x + 1) + next.x) as usize;
                if !is_seen[index] && obstacles.is_way_free(place(cell), place(next), BODY) {
                    is_seen[index] = true;
                    waiting.push_back(next);
                }
            }
        }
        places
    }

    /// Something to recognize a place by: how many times it is in each corner of the map
    fn corners_of(positions: impl Iterator<Item = Vec2>) -> [usize; 4] {
        let mut corners = [0; 4];
        for position in positions {
            // Bottom left, bottom right, top left, top right
            let corner = usize::from(position.x > 0.0) + 2 * usize::from(position.y > 0.0);
            corners[corner] += 1;
        }
        corners
    }

    #[test]
    fn every_district_is_in_its_corner() {
        let city = draw_city();
        let lights = |kind| {
            let lights = city.lights.iter().filter(move |light| light.kind == kind);
            corners_of(lights.map(|light| light.position))
        };
        let effects = |kind| {
            let effects = city
                .effects
                .iter()
                .filter(move |effect| effect.kind == kind);
            corners_of(effects.map(|effect| effect.position))
        };

        // The park, the café and the construction site
        assert_eq!(effects(EffectKind::Fountain), [1, 0, 0, 0]);
        assert_eq!(lights(LightKind::Neon), [0, 1, 0, 0]);
        assert_eq!(lights(LightKind::Floodlight), [0, 0, 0, 2]);
        // The house is the only thing that burns away from the roads
        let fires = city.effects.iter().filter(|effect| {
            effect.kind == EffectKind::Flames
                && effect.position.abs().cmpgt(street::STREET_HALF_SIZE).all()
        });
        assert_eq!(corners_of(fires.map(|fire| fire.position)), [0, 0, 2, 0]);
    }

    #[test]
    fn roads_have_burning_cars_and_street_lamps() {
        let city = draw_city();
        let is_on_street = |position: Vec2| position.abs().cmplt(street::STREET_HALF_SIZE).any();

        let fires = city
            .effects
            .iter()
            .filter(|effect| effect.kind == EffectKind::Flames && is_on_street(effect.position));
        assert_eq!(fires.count(), 3);
        let lamps = city.lights.iter().filter(|light| {
            matches!(light.kind, LightKind::StreetLamp | LightKind::BrokenLamp)
                && is_on_street(light.position)
        });
        assert_eq!(lamps.count(), 14);
    }

    #[test]
    fn crossroads_are_free() {
        let obstacles = city_obstacles();

        for step in 0..60 {
            let direction = Vec2::from_angle(step as f32 * 0.7);
            let position = direction * step as f32 * 2.5;
            assert!(obstacles.is_free(position, BODY), "{position}");
        }
    }

    /// Nothing can appear where the player cannot go
    #[test]
    fn no_place_is_closed() {
        let obstacles = city_obstacles();
        let places = places_to_walk(&obstacles);
        let is_place = |position: Vec2| {
            places
                .iter()
                .any(|place| place.distance(position) < 1.5 * STEP)
        };

        let mut position = -ARENA_HALF_SIZE;
        while position.y <= ARENA_HALF_SIZE.y {
            if obstacles.is_free(position, 25.0) {
                assert!(is_place(position), "{position} is closed");
            }
            position.x += 2.0 * STEP;
            if position.x > ARENA_HALF_SIZE.x {
                position = Vec2::new(-ARENA_HALF_SIZE.x, position.y + 2.0 * STEP);
            }
        }
    }

    /// The map is there to fight: most of it stays open
    #[test]
    fn most_of_the_map_is_free() {
        let places = places_to_walk(&city_obstacles()).len() as f32;
        let all = (2.0 * ARENA_HALF_SIZE / STEP).element_product();

        assert!(places / all > 0.7, "{}", places / all);
    }

    /// A low end computer, or a browser, shall be able to draw it
    #[test]
    fn city_is_light_to_draw() {
        let city = draw_city();
        let vertices: usize = city.chunks().map(|chunk| chunk.vertex_count()).sum();

        assert!(city.chunks().count() <= 60, "{}", city.chunks().count());
        assert!(vertices < 160_000, "{vertices}");
    }
}
