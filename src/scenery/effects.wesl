// Everything that moves on its own: flames, smoke, sparks, steam, water and fireflies. The GPU moves
// the particles by itself, from the time and a few random numbers given by each vertex.

import bevy_pbr::render::{
    forward_io::Vertex,
    mesh_functions::get_world_from_local,
    mesh_view_bindings::{view, globals, fog},
    pbr_functions::apply_fog,
    view_transformations::position_world_to_clip,
};

struct Effect {
    // Color and opacity of a particle, at the beginning and at the end of its life
    start_color: vec4<f32>,
    end_color: vec4<f32>,
    // How far it rises, how much it falls back, and how far it is from the center at the beginning
    // and at the end
    path: vec4<f32>,
    // Size at the beginning and at the end, duration of its life, how much higher than wide it is
    shape: vec4<f32>,
    // How much it sways, how fast, how soft its border is, and 1 when it blinks
    style: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> effect: Effect;

struct Particle {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) corner: vec2<f32>,
    @location(2) color: vec4<f32>,
};

@vertex
fn vertex(in: Vertex) -> Particle {
    // The position of the vertex holds random numbers from 0 to 1, the same for its whole particle
    let seed = in.position;
    let world_from_local = get_world_from_local(in.instance_index);
    let origin = world_from_local[3].xyz;
    let scale = length(world_from_local[0].xyz);
    // The effects of the same kind do not all move together
    let shift = fract(dot(origin.xz, vec2(0.0137, 0.0211)));

    let age = fract(globals.time / effect.shape.z * mix(0.8, 1.2, seed.y) + seed.x + shift);
    let turn = 6.2832 * seed.z;
    let radius = mix(effect.path.z, effect.path.w, age) * sqrt(fract(seed.x * 7.31 + seed.y));
    let sway = effect.style.x * age * sin(effect.style.y * globals.time + 6.2832 * (seed.x + shift));
    var center = vec3(cos(turn) * radius, 0.0, sin(turn) * radius);
    center.x += sway;
    center.z += 0.6 * sway * cos(1.7 * effect.style.y * globals.time + turn);
    center.y = effect.path.x * age * mix(0.7, 1.2, seed.y) - effect.path.y * age * age;

    // It grows quickly when it appears
    let size = mix(effect.shape.x, effect.shape.y, age) * smoothstep(0.0, 0.12, age) * mix(0.7, 1.3, seed.z);
    let corner = in.uv;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let offset = (right * corner.x + up * corner.y * effect.shape.w) * size;

    var out: Particle;
    out.world_position = origin + (center + offset) * scale;
    out.position = position_world_to_clip(out.world_position);
    out.corner = corner;
    out.color = mix(effect.start_color, effect.end_color, smoothstep(0.0, 1.0, age));
    let blink = 0.5 + 0.5 * sin(2.4 * globals.time + 31.0 * seed.y);
    out.color = vec4(out.color.rgb * mix(1.0, blink * blink, effect.style.w), out.color.a);
@if(SOFT)
    // It fades out before the end
    out.color.a *= smoothstep(0.0, 0.2, age) * (1.0 - smoothstep(0.55, 1.0, age));
    return out;
}

@fragment
fn fragment(in: Particle) -> @location(0) vec4<f32> {
    var color = in.color;
@if(SOFT)
    color.a *= 1.0 - smoothstep(1.0 - effect.style.z, 1.0, length(in.corner));
@if(DISTANCE_FOG)
    color = apply_fog(fog, color, in.world_position, view.world_position.xyz, in.position.xy);
    return color;
}
