//! The drawing of the city: every shape goes into a few large meshes, along with the obstacles,
//! the lights and the effects that come with it.
//!
//! Thousands of boxes of their own would be slow, above all in a browser. Merged by squares of the
//! map, they are drawn in about fifteen calls, and the squares out of sight are skipped.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::palette::{Paint, Surface};
use crate::physics::Obstacle;

/// Size of the squares of the map drawn together
const CHUNK_SIZE: f32 = 520.0;
/// The bottom of everything is darker, as if the light had trouble to get there: it looks standing
/// on the ground instead of floating over it
const GROUND_SHADE: f32 = 0.55;
/// Height from which nothing is darkened anymore
const SHADE_HEIGHT: f32 = 34.0;
/// How much the shapes of the same color differ from one another
const COLOR_VARIATION: f32 = 0.07;
/// The projectiles fly over whatever is lower than this
pub const COVER_HEIGHT: f32 = 44.0;
/// The corners of a square, counterclockwise from its center
const SQUARE: [Vec2; 4] = [
    Vec2::NEG_ONE,
    Vec2::new(1.0, -1.0),
    Vec2::ONE,
    Vec2::new(-1.0, 1.0),
];

/// A source of light
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    /// Lights the street from above
    StreetLamp,
    /// The same, about to die
    BrokenLamp,
    /// Lights a construction site from above, with a colder light
    Floodlight,
    /// A small light on a pole, all around it
    Lantern,
    Fire,
    Neon,
    /// Inside a building
    Room,
    /// Turns from red to blue
    Police,
}

/// Something that moves on its own, made of many small shapes
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EffectKind {
    Flames,
    Smoke,
    Sparks,
    /// Coming out of the manholes
    Steam,
    Fountain,
    Fireflies,
}

/// A light, somewhere above the ground
#[derive(Clone, Copy, Debug)]
pub struct PlacedLight {
    pub kind: LightKind,
    pub position: Vec2,
    pub height: f32,
}

/// An effect, somewhere above the ground
#[derive(Clone, Copy, Debug)]
pub struct PlacedEffect {
    pub kind: EffectKind,
    pub position: Vec2,
    pub height: f32,
    /// How large it is, 1 being normal
    pub scale: f32,
}

/// Everything needed to build the city
#[derive(Default)]
pub struct Blueprint {
    pub ground: Geometry,
    chunks: BTreeMap<(i32, i32), Geometry>,
    pub obstacles: Vec<Obstacle>,
    pub lights: Vec<PlacedLight>,
    pub effects: Vec<PlacedEffect>,
}

impl Blueprint {
    /// Draw around a ground position, everything being turned by `angle`, in radians
    pub fn at(&mut self, position: Vec2, angle: f32) -> Pen<'_> {
        Pen {
            blueprint: self,
            frame: frame(position, angle),
        }
    }

    /// The meshes of what stands on the ground
    pub fn chunks(&self) -> impl Iterator<Item = &Geometry> {
        self.chunks.values()
    }
}

/// The triangles of a mesh, in the world. Every face has its own corners, for the low poly look.
#[derive(Default)]
pub struct Geometry {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    /// The alpha is a random number of the shape, for the lights to not all blink together
    colors: Vec<[f32; 4]>,
    /// What the shader needs to know: the surface and its detail
    surfaces: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Geometry {
    /// Add a flat polygon. Its corners turn counterclockwise, seen from the outside.
    fn add_face(&mut self, corners: &[Vec3], paint: Paint, brightness: f32, phase: f32) {
        let normal = area(corners).normalize_or(Vec3::Y);
        let color = Color::srgb(paint.red, paint.green, paint.blue).to_linear();
        let first = self.positions.len() as u32;

        for corner in corners {
            let shade = if paint.is_shining() {
                1.0
            } else {
                brightness * GROUND_SHADE.lerp(1.0, (corner.y / SHADE_HEIGHT).clamp(0.0, 1.0))
            };
            self.positions.push(corner.to_array());
            self.normals.push(normal.to_array());
            self.colors.push([
                color.red * shade,
                color.green * shade,
                color.blue * shade,
                phase,
            ]);
            self.surfaces
                .push([paint.surface as u8 as f32, paint.detail]);
        }
        for index in 1..corners.len() as u32 - 1 {
            self.indices
                .extend([first, first + index, first + index + 1]);
        }
    }

    pub fn to_mesh(&self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.surfaces.clone())
        .with_inserted_indices(Indices::U32(self.indices.clone()))
    }

    #[cfg(test)]
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }
}

/// Draws shapes around a position of the map.
///
/// `x` goes right and `y` goes away from the camera, like on the ground, before everything is turned.
/// The points in 3D add the height as `z`.
pub struct Pen<'a> {
    blueprint: &'a mut Blueprint,
    frame: Affine3A,
}

/// The position and the direction of a drawing
fn frame(position: Vec2, angle: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_z(angle), position.extend(0.0))
}

impl Pen<'_> {
    /// Draw around another position, relative to this one
    pub fn at(&mut self, position: Vec2, angle: f32) -> Pen<'_> {
        self.within(frame(position, angle))
    }

    /// Draw something long between two positions, such as a fence: along x, and around its middle. Also
    /// gives its length.
    pub fn between(&mut self, from: Vec2, to: Vec2) -> (Pen<'_>, f32) {
        let along = to - from;

        (self.at((from + to) / 2.0, along.to_angle()), along.length())
    }

    /// Draw something lifted by `height` and tilted, such as what fell down
    pub fn tilted(&mut self, position: Vec2, height: f32, rotation: Quat) -> Pen<'_> {
        self.within(Affine3A::from_rotation_translation(
            rotation,
            position.extend(height),
        ))
    }

    fn within(&mut self, frame: Affine3A) -> Pen<'_> {
        Pen {
            frame: self.frame * frame,
            blueprint: self.blueprint,
        }
    }

    /// The position on the map of a position of the drawing
    fn on_map(&self, position: Vec2) -> Vec2 {
        self.frame.transform_point3(position.extend(0.0)).xy()
    }

    /// The position in the world of a point of the drawing
    fn in_world(&self, point: Vec3) -> Vec3 {
        let point = self.frame.transform_point3(point);

        Vec3::new(point.x, point.z, -point.y)
    }

    /// Add a shape made of flat faces, in the chunk it stands on
    fn add_faces(&mut self, center: Vec3, faces: &[Vec<Vec3>], paint: Paint) {
        let center = self.in_world(center);
        let chunk = (
            (center.x / CHUNK_SIZE).floor() as i32,
            (center.z / CHUNK_SIZE).floor() as i32,
        );
        let chance = random(center.x, center.z + center.y);
        let brightness = 1.0 + COLOR_VARIATION * (2.0 * chance - 1.0);
        let phase = blink_phase(paint).unwrap_or(chance);

        for face in faces {
            let corners: Vec<Vec3> = face.iter().map(|corner| self.in_world(*corner)).collect();
            // Nobody sees what lies on the ground from below
            if corners.iter().all(|corner| corner.y < 0.01) {
                continue;
            }
            self.blueprint
                .chunks
                .entry(chunk)
                .or_default()
                .add_face(&corners, paint, brightness, phase);
        }
    }

    /// A box centered on `center`, from `bottom` to `bottom + height` above the ground. `size` is its
    /// width (x) and its depth (y).
    pub fn block(&mut self, center: Vec2, bottom: f32, size: Vec2, height: f32, paint: Paint) {
        self.taper(center, bottom, size, size, height, paint);
    }

    /// A box of another size at its top: the cabin of a car, or a roof when it ends in a line
    pub fn taper(
        &mut self,
        center: Vec2,
        bottom: f32,
        size: Vec2,
        top_size: Vec2,
        height: f32,
        paint: Paint,
    ) {
        let ring = |size: Vec2, height: f32| {
            SQUARE.map(|corner| (center + corner * size / 2.0).extend(height))
        };

        self.join(&ring(size, bottom), &ring(top_size, bottom + height), paint);
    }

    /// A round shape standing up, of another diameter at its top: a post, a cone, a parasol
    pub fn drum(
        &mut self,
        center: Vec2,
        bottom: f32,
        (diameter, top_diameter): (f32, f32),
        height: f32,
        sides: u32,
        paint: Paint,
    ) {
        let ring = |diameter: f32, height: f32| -> Vec<Vec3> {
            circle(sides)
                .map(|direction| (center + direction * diameter / 2.0).extend(height))
                .collect()
        };

        self.join(
            &ring(diameter, bottom),
            &ring(top_diameter, bottom + height),
            paint,
        );
    }

    /// A round bar from a point to another. With 4 sides it is a beam.
    pub fn rod(&mut self, from: Vec3, to: Vec3, diameter: f32, sides: u32, paint: Paint) {
        let along = (to - from).normalize_or(Vec3::Z);
        // One side of a beam looks up, unless it stands up itself
        let reference = if along.z.abs() > 0.95 {
            Vec3::Y
        } else {
            Vec3::Z
        };
        let across = reference.cross(along).normalize();
        let up = along.cross(across);
        // A beam is measured from a side to the other, not from a corner to the other
        let (radius, turn) = if sides == 4 {
            (diameter / 2.0 * std::f32::consts::SQRT_2, TAU / 8.0)
        } else {
            (diameter / 2.0, 0.0)
        };
        let ring = |center: Vec3| -> Vec<Vec3> {
            circle(sides)
                .map(|direction| {
                    let direction = Vec2::from_angle(turn).rotate(direction);
                    center + (across * direction.x + up * direction.y) * radius
                })
                .collect()
        };

        self.join(&ring(from), &ring(to), paint);
    }

    /// Join two rings of as many points, and close both ends
    fn join(&mut self, bottom: &[Vec3], top: &[Vec3], paint: Paint) {
        let points = || bottom.iter().chain(top);
        let center = points().sum::<Vec3>() / points().count() as f32;

        let mut faces = vec![bottom.iter().rev().copied().collect(), top.to_vec()];
        for index in 0..bottom.len() {
            let next = (index + 1) % bottom.len();
            faces.push(vec![bottom[index], bottom[next], top[next], top[index]]);
        }
        // The end of a cone or of a roof has no surface
        faces.retain(|face: &Vec<Vec3>| area(face).length() > 0.01);
        for face in &mut faces {
            face.dedup_by(|a, b| a.distance_squared(*b) < 1e-4);
        }

        self.add_faces(center, &faces, paint);
    }

    /// An uneven ball: the leaves of a tree, a stone, a heap. `size` is its width, depth and height.
    pub fn boulder(&mut self, center: Vec2, bottom: f32, size: Vec3, paint: Paint) {
        let seed = self.on_map(center);
        let middle = center.extend(bottom + size.z / 2.0);
        let ring = |latitude: f32, turn: f32, index: usize| {
            let corner = Vec2::from_angle((index as f32 + turn) * TAU / 6.0);
            let uneven =
                0.82 + 0.36 * random(seed.x + index as f32 * 7.3, seed.y + latitude * 31.0);
            middle + (corner * latitude.cos() * uneven).extend(latitude.sin()) * size / 2.0
        };
        let low: Vec<Vec3> = (0..6).map(|index| ring(-0.5, 0.0, index)).collect();
        let high: Vec<Vec3> = (0..6).map(|index| ring(0.5, 0.5, index)).collect();
        let bottom_point = middle - Vec3::Z * size.z / 2.0;
        let top_point = middle + Vec3::Z * size.z / 2.0;

        let mut faces = Vec::new();
        for index in 0..6 {
            let next = (index + 1) % 6;
            faces.push(vec![bottom_point, low[next], low[index]]);
            faces.push(vec![low[index], low[next], high[index]]);
            faces.push(vec![high[index], low[next], high[next]]);
            faces.push(vec![top_point, high[index], high[next]]);
        }
        self.add_faces(middle, &faces, paint);
    }

    /// A rectangle lying on the ground, `height` above it to cover what is below
    pub fn floor(&mut self, center: Vec2, height: f32, size: Vec2, paint: Paint) {
        let corners = SQUARE.map(|corner| center + corner * size / 2.0);

        self.polygon(&corners, height, paint);
    }

    /// A disc lying on the ground
    pub fn round_floor(&mut self, center: Vec2, height: f32, diameter: f32, paint: Paint) {
        let corners: Vec<Vec2> = circle(20)
            .map(|direction| center + direction * diameter / 2.0)
            .collect();

        self.polygon(&corners, height, paint);
    }

    /// An uneven stain on the ground
    pub fn stain(&mut self, center: Vec2, height: f32, size: Vec2, paint: Paint) {
        let seed = self.on_map(center);
        let mut corners: Vec<Vec2> = circle(13)
            .enumerate()
            .map(|(index, direction)| {
                let uneven = 0.75 + 0.35 * random(seed.x + index as f32 * 3.7, seed.y);
                center + direction * uneven * size / 2.0
            })
            .collect();
        // Its triangles start from its center, because some corners go inwards
        corners.push(corners[0]);
        corners.insert(0, center);

        self.polygon(&corners, height, paint);
    }

    fn polygon(&mut self, corners: &[Vec2], height: f32, paint: Paint) {
        let corners: Vec<Vec3> = corners
            .iter()
            .map(|corner| self.in_world(corner.extend(height)))
            .collect();
        // Already as dark as it shall be: only what stands on the ground is darkened at its bottom
        let brightness = 1.0 / GROUND_SHADE.lerp(1.0, height / SHADE_HEIGHT);

        self.blueprint
            .ground
            .add_face(&corners, paint, brightness, 0.0);
    }

    /// Stop the characters and the projectiles on a rectangle
    pub fn solid(&mut self, center: Vec2, size: Vec2) {
        let axis = self
            .frame
            .transform_vector3(Vec3::X)
            .xy()
            .normalize_or(Vec2::X);
        let obstacle = Obstacle::block(self.on_map(center), size, axis);
        self.blueprint.obstacles.push(obstacle);
    }

    /// Stop the characters on a rectangle. The projectiles fly over it.
    pub fn low_solid(&mut self, center: Vec2, size: Vec2) {
        self.solid(center, size);
        self.lower_last_obstacle();
    }

    /// Stop the characters on a rectangle, and the projectiles too if it is high enough
    pub fn solid_up_to(&mut self, center: Vec2, size: Vec2, height: f32) {
        if height >= COVER_HEIGHT {
            self.solid(center, size);
        } else {
            self.low_solid(center, size);
        }
    }

    /// Stop the characters on a disc. The projectiles pass over it, or next to it when it is a post.
    pub fn low_round_solid(&mut self, center: Vec2, radius: f32) {
        let obstacle = Obstacle::disc(self.on_map(center), radius);
        self.blueprint.obstacles.push(obstacle);
        self.lower_last_obstacle();
    }

    fn lower_last_obstacle(&mut self) {
        if let Some(obstacle) = self.blueprint.obstacles.last_mut() {
            *obstacle = obstacle.low();
        }
    }

    pub fn light(&mut self, kind: LightKind, position: Vec2, height: f32) {
        let position = self.on_map(position);
        self.blueprint.lights.push(PlacedLight {
            kind,
            position,
            height,
        });
    }

    pub fn effect(&mut self, kind: EffectKind, position: Vec2, height: f32, scale: f32) {
        let position = self.on_map(position);
        self.blueprint.effects.push(PlacedEffect {
            kind,
            position,
            height,
            scale,
        });
    }

    /// Flames with their smoke, their sparks and their light
    pub fn fire(&mut self, position: Vec2, height: f32, scale: f32) {
        self.effect(EffectKind::Flames, position, height, scale);
        self.effect(EffectKind::Sparks, position, height + 12.0 * scale, scale);
        self.effect(EffectKind::Smoke, position, height + 34.0 * scale, scale);
        self.light(LightKind::Fire, position, height + 34.0);
    }
}

/// The red and the blue lights of the police take turns
fn blink_phase(paint: Paint) -> Option<f32> {
    match paint.surface {
        Surface::Blink if paint.blue > 0.5 => Some(0.5),
        Surface::Blink if paint.green < 0.1 => Some(0.0),
        _ => None,
    }
}

/// Points around a circle of radius 1, counterclockwise
fn circle(count: u32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |index| Vec2::from_angle(index as f32 * TAU / count as f32))
}

/// Twice the area of a flat polygon, as a vector going out of it. Right even when it has a corner
/// going inwards, unlike the direction given by three of its corners.
fn area(corners: &[Vec3]) -> Vec3 {
    corners
        .windows(2)
        .skip(1)
        .map(|pair| (pair[0] - corners[0]).cross(pair[1] - corners[0]))
        .sum()
}

/// A number from 0 to 1 that looks random, but is always the same for the same position: the city
/// never changes
pub fn random(x: f32, y: f32) -> f32 {
    ((x * 12.9898 + y * 78.233).sin() * 43_758.547)
        .fract()
        .abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::palette::{CONCRETE, LAMP_LIGHT};

    /// Every face of a shape as its center and the direction it looks at
    fn faces_of(geometry: &Geometry) -> Vec<(Vec3, Vec3)> {
        geometry
            .indices
            .chunks(3)
            .map(|triangle| {
                let corner =
                    |index: usize| Vec3::from(geometry.positions[triangle[index] as usize]);
                let center = (corner(0) + corner(1) + corner(2)) / 3.0;
                let normal = (corner(1) - corner(0)).cross(corner(2) - corner(0));
                (center, normal.normalize())
            })
            .collect()
    }

    /// A shape drawn in the air, turned and tilted, and its center in the world
    fn assert_faces_look_outwards(draw: impl Fn(&mut Pen)) {
        let mut blueprint = Blueprint::default();
        let tilt = Quat::from_rotation_y(0.4);
        draw(
            &mut blueprint
                .at(Vec2::new(60.0, 60.0), 0.7)
                .tilted(Vec2::ZERO, 100.0, tilt),
        );

        let chunk = blueprint.chunks().next().unwrap();
        let faces = faces_of(chunk);
        let center = faces.iter().map(|(center, _)| *center).sum::<Vec3>() / faces.len() as f32;
        for (face, normal) in &faces {
            assert!(
                (face - center).dot(*normal) > 0.0,
                "{face} looks at {normal}"
            );
        }
    }

    #[test]
    fn faces_of_every_shape_look_outwards() {
        let size = Vec2::new(30.0, 20.0);

        assert_faces_look_outwards(|pen| pen.block(Vec2::ZERO, 0.0, size, 10.0, CONCRETE));
        assert_faces_look_outwards(|pen| {
            pen.taper(Vec2::ZERO, 0.0, size, Vec2::new(30.0, 0.0), 10.0, CONCRETE);
        });
        assert_faces_look_outwards(|pen| {
            pen.drum(Vec2::ZERO, 0.0, (20.0, 0.0), 30.0, 7, CONCRETE);
        });
        assert_faces_look_outwards(|pen| {
            pen.rod(Vec3::ZERO, Vec3::new(20.0, 5.0, 9.0), 4.0, 4, CONCRETE);
        });
        assert_faces_look_outwards(|pen| {
            pen.boulder(Vec2::ZERO, 0.0, Vec3::new(30.0, 25.0, 20.0), CONCRETE);
        });
    }

    #[test]
    fn floor_looks_up() {
        let mut blueprint = Blueprint::default();
        let mut pen = blueprint.at(Vec2::ZERO, 1.0);
        pen.floor(Vec2::ZERO, 0.5, Vec2::splat(10.0), CONCRETE);
        // Each one has its own shape
        for x in 0..50 {
            pen.stain(Vec2::new(x as f32, 0.0), 0.5, Vec2::splat(10.0), CONCRETE);
        }

        for (_, normal) in faces_of(&blueprint.ground) {
            assert!(normal.y > 0.99);
        }
        assert!(blueprint
            .ground
            .normals
            .iter()
            .all(|normal| normal[1] > 0.99));
    }

    #[test]
    fn block_is_where_it_is_drawn() {
        let mut blueprint = Blueprint::default();
        let quarter_turn = TAU / 4.0;
        let mut pen = blueprint.at(Vec2::new(200.0, 100.0), quarter_turn);
        pen.block(
            Vec2::new(10.0, 0.0),
            5.0,
            Vec2::new(8.0, 2.0),
            3.0,
            CONCRETE,
        );

        let chunk = blueprint.chunks().next().unwrap();
        let points = || chunk.positions.iter().map(|point| Vec3::from(*point));
        let low = points().reduce(Vec3::min).unwrap();
        let high = points().reduce(Vec3::max).unwrap();
        // Turned, its width goes away from the camera: along -z in the world
        assert!(low.distance(Vec3::new(199.0, 5.0, -114.0)) < 1e-3);
        assert!(high.distance(Vec3::new(201.0, 8.0, -106.0)) < 1e-3);
    }

    #[test]
    fn obstacle_turns_with_the_drawing() {
        let mut blueprint = Blueprint::default();
        let quarter_turn = TAU / 4.0;
        let mut pen = blueprint.at(Vec2::new(200.0, 100.0), quarter_turn);
        pen.solid(Vec2::ZERO, Vec2::new(80.0, 10.0));

        let obstacles = crate::physics::Obstacles::new(&blueprint.obstacles);
        assert!(!obstacles.is_free(Vec2::new(200.0, 135.0), 1.0));
        assert!(obstacles.is_free(Vec2::new(235.0, 100.0), 1.0));
    }

    #[test]
    fn bottom_is_darker_except_for_what_shines() {
        for (paint, is_darker) in [(CONCRETE, true), (LAMP_LIGHT, false)] {
            let mut blueprint = Blueprint::default();
            let mut pen = blueprint.at(Vec2::ZERO, 0.0);
            pen.block(Vec2::ZERO, 0.0, Vec2::splat(10.0), 50.0, paint);

            let chunk = blueprint.chunks().next().unwrap();
            let red = |is_top: bool| {
                let index = (0..chunk.vertex_count())
                    .find(|index| (chunk.positions[*index][1] > 1.0) == is_top);
                chunk.colors[index.unwrap()][0]
            };
            assert_eq!(red(false) < red(true), is_darker);
        }
    }

    #[test]
    fn random_numbers_are_spread() {
        let numbers: Vec<f32> = (0..100).map(|index| random(index as f32, 3.0)).collect();

        assert!(numbers.iter().all(|number| (0.0..=1.0).contains(number)));
        assert!(numbers.iter().any(|number| *number < 0.2));
        assert!(numbers.iter().any(|number| *number > 0.8));
        assert_eq!(random(5.0, 3.0), numbers[5]);
    }
}
