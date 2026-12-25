// The surface of the whole city, ground included. A single shader for everything: the GPU never has
// to switch from one to another. Each vertex tells what it is made of (see `Surface` in palette.rs).

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    mesh_view_bindings::{view, globals},
    pbr_functions::{apply_pbr_lighting, calculate_view, main_pass_post_lighting_processing},
    pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT},
};

const GRASS: u32 = 1u;
const ASPHALT: u32 = 2u;
const PAVING: u32 = 3u;
const EARTH: u32 = 4u;
const WATER: u32 = 5u;
const MARKING: u32 = 6u;
const TILES: u32 = 7u;
const GLOW: u32 = 8u;
const BLINK: u32 = 9u;

// How far the wind pushes the clouds, in parts of the noise texture per second
const WIND: vec2<f32> = vec2(0.0105, 0.0062);
const CLOUD_SCALE: f32 = 2300.0;
const CLOUD_DARKNESS: f32 = 0.55;

const MIST_COLOR: vec3<f32> = vec3(0.030, 0.043, 0.075);
const MIST_OPACITY: f32 = 0.62;
const MIST_HEIGHT: f32 = 46.0;

// Radius around the player in which nothing hides them
const SIGHT_RADIUS: f32 = 62.0;

// The position of the player, and 1 when there is one
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> player: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var noise_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    let position = in.world_position.xyz;
    let normal = normalize(in.world_normal);
    let surface = u32(in.uv.x + 0.5);
    let detail = in.uv.y;

@if(SEE_THROUGH)
    if is_hiding_player(position, in.position.xy) {
        discard;
    }

    // The patterns lie on the ground, or go along the walls
    let is_flat = abs(normal.y) > 0.5;
    var place = vec2(position.x + position.z, position.y);
    if is_flat {
        place = position.xz;
    }
    let pixel_size = fwidth(place);

    // Always the same three reads, whatever the surface is
    let time = globals.time;
    let clouds = textureSample(noise, noise_sampler, position.xz / CLOUD_SCALE + WIND * time);
    let coarse = textureSample(noise, noise_sampler, place / 760.0);
    var fine_place = place / 210.0;
    if surface == WATER {
        fine_place += vec2(0.021, 0.033) * time;
    }
    let fine = textureSample(noise, noise_sampler, fine_place);

    if surface >= GLOW {
        out.color = vec4(shine(in.color, surface, detail, time), 1.0);
        out.color = vec4(finish(out.color.rgb, position, clouds.g, in.position.xy), 1.0);
        out.color = with_fog(out.color, in);
        return out;
    }

    var color = in.color.rgb;
    var roughness = 0.94;
    var reflectance = 0.2;
    var bumps = vec2(0.0);

    if surface == GRASS {
        // Large patches, blades, and the wind going through them
        let gust = sin(dot(position.xz, vec2(0.011, 0.007)) + 5.0 * clouds.b + 1.1 * time);
        color *= mix(0.55, 1.35, coarse.g) * mix(0.62, 1.30, fine.b) * (1.0 + 0.07 * gust);
        color = mix(color, color.ggb * vec3(1.05, 0.86, 0.6), 0.55 * smoothstep(0.55, 0.85, coarse.r));
    } else if surface == ASPHALT {
        color *= mix(0.72, 1.18, coarse.g) * mix(0.84, 1.14, fine.b);
        let crack = 1.0 - smoothstep(0.015, 0.06, fine.a);
        color *= 1.0 - 0.6 * crack * smoothstep(0.42, 0.62, coarse.b);
        // It rained a few hours ago
        let wet = smoothstep(0.38, 0.72, coarse.r + 0.10 * (fine.g - 0.5));
        color *= mix(1.0, 0.50, wet);
        roughness = mix(0.80, 0.27, wet);
        reflectance = mix(0.25, 0.75, wet);
        bumps = (coarse.gb - 0.5) * 0.03 * wet;
    } else if surface == PAVING {
        let slab = place / detail;
        let row = floor(slab.y);
        let shifted = vec2(slab.x + 0.5 * (row % 2.0), slab.y);
        let joint = lines(shifted, pixel_size / detail, 1.6 / detail);
        color *= mix(0.80, 1.12, hash(floor(shifted))) * mix(0.82, 1.12, fine.b);
        color *= mix(0.80, 1.10, coarse.g);
        color *= 1.0 - 0.55 * joint;
        let wet = smoothstep(0.62, 0.74, coarse.r);
        color *= mix(1.0, 0.62, wet);
        roughness = mix(0.9, 0.34, wet);
        reflectance = mix(0.2, 0.5, wet);
    } else if surface == EARTH {
        color *= mix(0.62, 1.22, coarse.g) * mix(0.68, 1.26, fine.b);
        color *= 1.0 - 0.25 * (1.0 - smoothstep(0.0, 0.14, fine.a));
    } else if surface == WATER {
        let swell = fine.gb - 0.5 + 0.5 * (coarse.gb - 0.5);
        bumps = swell * 0.22;
        // Bright lines moving on the surface
        let ripple = 1.0 - smoothstep(0.0, 0.10, fine.a);
        color = color * mix(0.45, 1.0, fine.g) + vec3(0.05, 0.085, 0.12) * ripple * fine.b;
        roughness = 0.16;
        reflectance = 0.8;
    } else if surface == MARKING {
        // Worn by the wheels until the road shows
        let worn = smoothstep(0.42, 0.66, 0.6 * coarse.b + 0.5 * fine.b);
        let crack = 1.0 - smoothstep(0.015, 0.07, fine.a);
        color = mix(color, vec3(0.026, 0.029, 0.045), max(0.72 * worn, 0.6 * crack));
    } else if surface == TILES {
        let tile = place / detail;
        let joint = lines(tile, pixel_size / detail, 1.0 / detail);
        let cell = floor(tile);
        color *= mix(0.72, 1.12, abs((cell.x + cell.y) % 2.0));
        color *= mix(0.78, 1.10, fine.b) * (1.0 - 0.45 * joint);
        roughness = 0.55;
        reflectance = 0.4;
    } else {
        // A little dirt, for the low poly shapes to not look like plastic
        color *= mix(0.84, 1.12, fine.b) * mix(0.90, 1.06, coarse.g);
    }

    var pbr_input = pbr_input_new();
    pbr_input.material.base_color = vec4(color, 1.0);
    pbr_input.material.perceptual_roughness = roughness;
    pbr_input.material.reflectance = vec3(reflectance);
    pbr_input.material.flags |= STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    pbr_input.flags = MESH_FLAGS_SHADOW_RECEIVER_BIT;
    pbr_input.frag_coord = in.position;
    pbr_input.world_position = in.world_position;
    pbr_input.world_normal = normal;
    pbr_input.N = normalize(normal + vec3(bumps.x, 0.0, bumps.y));
    pbr_input.V = calculate_view(in.world_position, false);
    // The clouds only hide the moon: the lamps and the fires are below them
    pbr_input.directional_shadow_factor = 1.0 - CLOUD_DARKNESS * smoothstep(0.42, 0.68, clouds.r);

    let lit = apply_pbr_lighting(pbr_input);
    out.color = vec4(finish(lit.rgb, position, clouds.g, in.position.xy), 1.0);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}

// The mist between the things standing on the ground, and the darker corners of the picture
fn finish(color: vec3<f32>, position: vec3<f32>, density: f32, pixel: vec2<f32>) -> vec3<f32> {
    let height = clamp(1.0 - position.y / MIST_HEIGHT, 0.0, 1.0);
    let mist = MIST_OPACITY * smoothstep(0.45, 0.85, density) * height * height;
    let corner = pixel / view.viewport.zw - 0.5;
    let vignette = 1.0 - 0.65 * smoothstep(0.18, 0.62, dot(corner, corner));

    return mix(color, MIST_COLOR, mist) * vignette;
}

fn with_fog(color: vec4<f32>, in: VertexOutput) -> vec4<f32> {
    var pbr_input = pbr_input_new();
    pbr_input.material.flags |= STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    pbr_input.frag_coord = in.position;
    pbr_input.world_position = in.world_position;
    return main_pass_post_lighting_processing(pbr_input, color);
}

// The light of what shines by itself. The alpha of the color is a random number of the shape, for
// the lights to not all blink together.
fn shine(color: vec4<f32>, surface: u32, brightness: f32, time: f32) -> vec3<f32> {
    var level = 1.0;
    if surface == BLINK {
        level = mix(0.10, 1.0, smoothstep(0.45, 0.55, abs(fract(1.1 * time + color.a) - 0.5) * 2.0));
    } else if surface != GLOW {
        let wave = 0.86 + 0.14 * sin(5.3 * time + 43.0 * color.a);
        let failure = hash(vec2(floor(14.0 * time), floor(97.0 * color.a)));
        level = wave * mix(0.45, 1.0, step(0.07, failure));
    }
    return color.rgb * brightness * level;
}

// 1 on the lines between the squares of size 1, 0 inside of them
fn lines(place: vec2<f32>, pixel_size: vec2<f32>, width: f32) -> f32 {
    let distance = 0.5 - abs(fract(place) - 0.5);
    let blur = max(pixel_size, vec2(1e-4));
    let line = 1.0 - smoothstep(vec2(width) - blur, vec2(width) + blur, 2.0 * distance);
    // Too far to be seen, the lines fade instead of twinkling
    return max(line.x, line.y) * (1.0 - smoothstep(0.15, 0.5, max(blur.x, blur.y)));
}

fn hash(place: vec2<f32>) -> f32 {
    let mixed = fract(place * vec2(0.1031, 0.1030));
    let shifted = mixed + dot(mixed, mixed.yx + 33.33);
    return fract((shifted.x + shifted.y) * shifted.x);
}

// True for most of the pixels of what stands between the camera and the player
@if(SEE_THROUGH)
fn is_hiding_player(position: vec3<f32>, pixel: vec2<f32>) -> bool {
    let to_camera = normalize(view.world_position.xyz - player.xyz);
    let from_player = position - player.xyz;
    let along = dot(from_player, to_camera);
    let away = length(from_player - along * to_camera);
    // Only in front of them
    let hidden = player.w * smoothstep(16.0, 34.0, along) * (1.0 - smoothstep(0.7, 1.0, away / SIGHT_RADIUS));

    // Every other pixel in both directions, more or less
    let cell = vec2<u32>(pixel) % 4u;
    let thresholds = array<f32, 16>(
        0.03, 0.53, 0.16, 0.66,
        0.78, 0.28, 0.91, 0.41,
        0.22, 0.72, 0.09, 0.59,
        0.97, 0.47, 0.84, 0.34,
    );
    return hidden * 0.80 > thresholds[cell.y * 4u + cell.x];
}
