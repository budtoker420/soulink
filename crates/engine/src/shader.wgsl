// Static textured meshes lit by one point light (the player's torch) plus up
// to MAX_LIGHTS extra point lights (some of them wall lights, which stop at
// their own wall), over an ambient floor, with distance fog. Glowing
// instances skip the lighting and are only fogged.

// An extra point light. Must match `LightRaw` in scene.rs.
struct PointLight {
    // xyz world position, w radius (light is zero beyond it, always > 0)
    pos_radius: vec4<f32>,
    // rgb colour times intensity; w the facing of a wall light, packed as
    // 1 + PI + atan2(z, x) of its horizontal direction, or 0 for none
    color: vec4<f32>,
};

// Must match `MAX_LIGHTS` in scene.rs.
const MAX_LIGHTS: u32 = 16u;
// How far behind itself a wall light still reaches. Must match
// `WALL_LIGHT_BEHIND` in scene.rs.
const WALL_LIGHT_BEHIND: f32 = 0.5;
// Light at distance d is (window) / (1 + FALLOFF * d * d): a little softer
// than true inverse-square, so a wall torch throws a pool about three tiles
// across before the window takes it to nothing at its radius.
const FALLOFF: f32 = 1.0;
const PI: f32 = 3.14159265;
// A texel whose alpha is below this is a hole: nothing is drawn there, as
// through the gaps of a cobweb. Alpha cutout, with no blending or sorting;
// every opaque layer has alpha 1 and is untouched. Must match `CUTOUT` in
// renderer.rs, which keeps a see-through layer's coverage at this level
// down its mips.
const CUTOUT: f32 = 0.5;

// Must match `Globals` in renderer.rs.
struct Globals {
    view_proj: mat4x4<f32>,
    // xyz camera position
    camera_pos: vec4<f32>,
    // xyz light position, w light radius (light is zero beyond it)
    light_pos: vec4<f32>,
    // rgb light colour times intensity; w how strongly it fills moving
    // instances (see `ActorFill` in renderer.rs)
    light_color: vec4<f32>,
    // rgb ambient light; w its multiple on moving instances
    ambient: vec4<f32>,
    // rgb fog colour
    fog_color: vec4<f32>,
    // x fog start distance, y fog end distance, z the falloff of the
    // carried light's fill on moving instances
    fog: vec4<f32>,
    // x number of extra lights in use (0..=MAX_LIGHTS)
    light_count: vec4<u32>,
    lights: array<PointLight, MAX_LIGHTS>,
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
    // 1 for a moving instance, 0 for the static world.
    @location(5) @interpolate(flat) actor: f32,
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
    o.actor = 0.0;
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
    o.actor = 1.0;
    return o;
}

// Light reaching a surface at `world` with unit normal `n` from a point light
// at `pos_radius.xyz` that fades to nothing at `pos_radius.w`. `color.w` is a
// wall light's packed facing (0 for an all-round light). The torch and every
// extra light go through this, so they shade alike.
fn point_light(pos_radius: vec4<f32>, color: vec4<f32>, world: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    return point_light_falling(pos_radius, color, world, n, FALLOFF);
}

// `point_light` with its own `falloff` in place of `FALLOFF`.
fn point_light_falling(
    pos_radius: vec4<f32>,
    color: vec4<f32>,
    world: vec3<f32>,
    n: vec3<f32>,
    falloff: f32,
) -> vec3<f32> {
    let to_light = pos_radius.xyz - world;
    let d = length(to_light);
    let l = to_light / max(d, 1e-4);
    // Wrap the diffuse term a little so surfaces at grazing angles stay readable.
    let diffuse = clamp((dot(n, l) + 0.25) / 1.25, 0.0, 1.0);
    // Softened inverse-square falloff, windowed to reach exactly zero at the radius.
    let x = clamp(d / pos_radius.w, 0.0, 1.0);
    let window = (1.0 - x * x) * (1.0 - x * x);
    var atten = window / (1.0 + falloff * d * d);
    // A wall light stops at its own wall, standing in for the shadow it
    // would cast on the far side.
    if color.w >= 0.5 {
        let a = color.w - 1.0 - PI;
        let facing = vec3<f32>(cos(a), 0.0, sin(a));
        let ahead = dot(world - pos_radius.xyz, facing);
        atten *= smoothstep(-WALL_LIGHT_BEHIND - 0.1, -WALL_LIGHT_BEHIND + 0.1, ahead);
    }
    return color.rgb * diffuse * atten;
}

// Blends `color` at `world` towards the fog colour with distance from the camera.
fn fogged(color: vec3<f32>, world: vec3<f32>) -> vec4<f32> {
    let cam_d = length(g.camera_pos.xyz - world);
    let fog = clamp((cam_d - g.fog.x) / max(g.fog.y - g.fog.x, 1e-3), 0.0, 1.0);
    return vec4<f32>(mix(color, g.fog_color.rgb, fog), 1.0);
}

// The texel under a fragment, with the fragment thrown away where the
// texel is see-through. Sampled before any discard, so the sampler's
// derivatives stay in uniform control flow.
fn texel(i: VsOut) -> vec3<f32> {
    let t = textureSample(tex, samp, i.uv, i.layer);
    if t.a < CUTOUT {
        discard;
    }
    return t.rgb;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let albedo = texel(i) * i.tint;
    let n = normalize(i.normal);

    let carried = point_light(g.light_pos, vec4<f32>(g.light_color.rgb, 0.0), i.world, n);
    // Moving instances get a higher ambient floor, and the carried light
    // (when the frame has one: its colour may be black) reaches them
    // further, so a figure stands out from the wall behind.
    var light = g.ambient.rgb * mix(1.0, g.ambient.w, i.actor) + carried;
    if i.actor > 0.5 {
        let fill = point_light_falling(
            g.light_pos,
            vec4<f32>(g.light_color.rgb * g.light_color.w, 0.0),
            i.world,
            n,
            g.fog.z,
        );
        light += max(fill - carried, vec3<f32>(0.0));
    }
    // Only as many iterations as lights in use; the count is uniform, so
    // every pixel takes the same path.
    let count = min(g.light_count.x, MAX_LIGHTS);
    for (var k = 0u; k < count; k++) {
        let pl = g.lights[k];
        light += point_light(pl.pos_radius, pl.color, i.world, n);
    }

    return fogged(albedo * light, i.world);
}

// Glowing instances: their own colour, no light at all, still fogged.
@fragment
fn fs_glow(i: VsOut) -> @location(0) vec4<f32> {
    let albedo = texel(i) * i.tint;
    return fogged(albedo, i.world);
}
