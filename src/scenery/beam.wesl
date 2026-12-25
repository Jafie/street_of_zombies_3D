// The light of a lamp caught by the mist: a cone, brighter close to the lamp and in its middle

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals, fog},
};

// The color of the light, and 1 when it has failures
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> light: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let to_camera = view.world_position.xyz - in.world_position.xyz;
    let distance = length(to_camera);
    let facing = abs(dot(normalize(in.world_normal), to_camera / distance));
    // Strong at the top, nothing at the ground
    let height = in.uv.y;
    let place = in.world_position.xz + in.world_position.y;
    let drift = 0.85 + 0.15 * sin(0.021 * place.x + 0.6 * globals.time) * sin(0.017 * place.y - 0.4 * globals.time);
    var strength = facing * facing * height * height * drift;
    if light.w > 0.0 {
        strength *= failure(globals.time);
    }
@if(DISTANCE_FOG)
    strength *= clamp((fog.be.y - distance) / (fog.be.y - fog.be.x), 0.0, 1.0);

    return vec4(light.rgb * strength, 0.0);
}

// The same as `failure` in lights.rs, for the beam to follow its lamp
fn failure(time: f32) -> f32 {
    let wave = sin(7.0 * time) + sin(11.3 * time) + sin(23.7 * time);
    return mix(0.12, 1.0, smoothstep(-1.2, -0.7, wave));
}
