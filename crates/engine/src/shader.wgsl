// Static textured meshes lit by one point light (the player's torch),
// with distance fog.

struct Globals {
    view_proj: mat4x4<f32>,
    // xyz camera position
    camera_pos: vec4<f32>,
    // xyz light position, w light radius (light is zero beyond it)
    light_pos: vec4<f32>,
    // rgb light colour times intensity
    light_color: vec4<f32>,
    // rgb ambient light
    ambient: vec4<f32>,
    // rgb fog colour
    fog_color: vec4<f32>,
    // x fog start distance, y fog end distance
    fog: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var tex: texture_2d_array<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) tint: vec3<f32>,
    @location(4) layer: u32,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) tint: vec3<f32>,
    @location(4) @interpolate(flat) layer: u32,
};

@vertex
fn vs_main(v: VsIn) -> VsOut {
    var o: VsOut;
    o.clip = g.view_proj * vec4<f32>(v.position, 1.0);
    o.world = v.position;
    o.normal = v.normal;
    o.uv = v.uv;
    o.tint = v.tint;
    o.layer = v.layer;
    return o;
}

// Moving instances: the same vertex format plus a per-instance model matrix,
// normal matrix and tint. The fragment stage is shared with static meshes, so
// lighting and fog match exactly.
struct InstIn {
    @location(5) m0: vec4<f32>,
    @location(6) m1: vec4<f32>,
    @location(7) m2: vec4<f32>,
    @location(8) m3: vec4<f32>,
    @location(9) n0: vec3<f32>,
    @location(10) n1: vec3<f32>,
    @location(11) n2: vec3<f32>,
    @location(12) tint: vec3<f32>,
};

@vertex
fn vs_instanced(v: VsIn, inst: InstIn) -> VsOut {
    let model = mat4x4<f32>(inst.m0, inst.m1, inst.m2, inst.m3);
    let world = (model * vec4<f32>(v.position, 1.0)).xyz;
    var o: VsOut;
    o.clip = g.view_proj * vec4<f32>(world, 1.0);
    o.world = world;
    o.normal = mat3x3<f32>(inst.n0, inst.n1, inst.n2) * v.normal;
    o.uv = v.uv;
    o.tint = v.tint * inst.tint;
    o.layer = v.layer;
    return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let albedo = textureSample(tex, samp, i.uv, i.layer).rgb * i.tint;

    let to_light = g.light_pos.xyz - i.world;
    let d = length(to_light);
    let l = to_light / max(d, 1e-4);
    let n = normalize(i.normal);
    // Wrap the diffuse term a little so surfaces at grazing angles stay readable.
    let diffuse = clamp((dot(n, l) + 0.25) / 1.25, 0.0, 1.0);
    // Inverse-square falloff, windowed to reach exactly zero at the radius.
    let x = clamp(d / g.light_pos.w, 0.0, 1.0);
    let window = (1.0 - x * x) * (1.0 - x * x);
    let atten = window / (1.0 + 1.6 * d * d);

    let lit = albedo * (g.ambient.rgb + g.light_color.rgb * diffuse * atten);

    let cam_d = length(g.camera_pos.xyz - i.world);
    let fog = clamp((cam_d - g.fog.x) / max(g.fog.y - g.fog.x, 1e-3), 0.0, 1.0);
    return vec4<f32>(mix(lit, g.fog_color.rgb, fog), 1.0);
}
