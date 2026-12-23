// Static textured meshes lit by one point light (the player's torch) plus up
// to MAX_LIGHTS extra point lights (some of them wall lights, which stop at
// their own wall), over an ambient floor, with distance fog. Glowing
// instances skip the lighting and are only fogged. A shimmer is light laid
// over an instance already drawn: a band of colour across it. An instance
// wearing a
// layer that shines takes a soft sheen from the same lights, by as much as
// each texel's alpha says. Where the frame has a
// sky, it is drawn behind everything (a gradient, stars, a moon with its
// ring and a little thin cloud) and its light falls on whatever faces the
// moon.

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

// How far round from the moon the sky's light still reaches a surface: 0
// would light only what faces it, 1 everything but what faces straight away.
const SKY_WRAP: f32 = 0.45;
// The sky's stars: how many cells of the star grid cross a radian, the
// share of cells that hold a star, and how low in the sky they fade out.
const STAR_GRID: f32 = 56.0;
const STAR_SHARE: f32 = 0.085;
const STAR_FLOOR: f32 = 0.04;
const STAR_FULL: f32 = 0.32;
// The least a star may measure across its middle, as a share of the pixel
// it falls in. A picture of 720 lines or more has no star so small, and is
// drawn as it always was; in fewer lines (see upscale.wgsl) the smallest
// would slip between the pixels and wink in and out as the view turned, so
// they are kept big enough to light one.
const STAR_GRAIN: f32 = 0.64;
// The sky's cloud: how low it fades out and where it is whole (as the
// stars, by the height of the view ray); how much of the sky behind a
// cloud's thickest part it covers; how pale it is away from the moon, as a
// multiple of the horizon's colour; how bright by the moon, as a share of
// the moon's colour; and how fast that falls off, per radius of the disc.
const CLOUD_FLOOR: f32 = 0.05;
const CLOUD_FULL: f32 = 0.30;
const CLOUD_BODY: f32 = 0.85;
const CLOUD_PALE: f32 = 1.5;
const CLOUD_MOONLIT: f32 = 0.16;
const CLOUD_MOON_REACH: f32 = 0.16;
// How fast the moon's ring falls off, per radius of the disc out from its
// edge: measured off the references, it is a third as bright half a
// radius out and gone a little past one.
const RING_FALL: f32 = 2.6;

// The sheen of what shines (see `sheen_of`): how tight it is (the power its
// highlight falls off by; a mirror's would be in the hundreds), how bright
// against the light that makes it, how much of the dim room a surface
// facing the eye shows when no light is near, and how far it takes the
// colour of the metal itself, as gold's does and steel's hardly.
const SHEEN_POWER: f32 = 12.0;
const SHEEN_LIGHT: f32 = 0.7;
const SHEEN_ROOM: f32 = 0.22;
const SHEEN_HUE: f32 = 0.7;

// The ambient light is not quite the same from every side, so that where
// nothing else falls a room is still planes that meet and not one flat dark:
// more of it on what faces up and less on what faces down, and a little more
// on walls that run north and south than on those that run east and west. A
// wall gets the ambient as given, on the average.
const AMBIENT_UP: f32 = 0.30;
const AMBIENT_ASIDE: f32 = 0.16;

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
    // Clip space back to world space, for the sky's view rays.
    inv_view_proj: mat4x4<f32>,
    // rgb the sky straight up; w how bright its stars are
    sky_zenith: vec4<f32>,
    // rgb the sky at the horizon; w how much of it thin cloud takes
    sky_horizon: vec4<f32>,
    // xyz unit vector towards the moon; w the cosine of its disc's radius
    moon_dir: vec4<f32>,
    // rgb the moon's disc; w how bright its ring is where it meets the
    // disc, as a share of that colour
    moon_color: vec4<f32>,
    // rgb the light the sky throws on a surface facing the moon; black
    // where there is no sky; w how far the cloud has drifted
    sky_light: vec4<f32>,
    // x number of extra lights in use (0..=MAX_LIGHTS); y the first texture
    // layer that shines by its alpha and z how many there are of them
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
    // Invariant, so that a shimmer drawn over an instance falls at exactly
    // the depth the instance was drawn at.
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) tint: vec3<f32>,
    @location(4) @interpolate(flat) layer: u32,
    // 1 for a moving instance, 0 for the static world.
    @location(5) @interpolate(flat) actor: f32,
    // How many widths from the middle of a shimmer's band (see `fs_shimmer`).
    @location(6) band: f32,
    // The instance's own tint, without the mesh's: a shimmer's colour.
    @location(7) @interpolate(flat) glint: vec3<f32>,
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
    o.band = 0.0;
    o.glint = vec3<f32>(0.0);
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
    // A shimmer's band: a plane in the mesh's own space, in widths of the
    // band from its middle. Zero for everything else.
    @location(13) band: vec4<f32>,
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
    o.band = dot(vec4<f32>(v.position, 1.0), inst.band);
    o.glint = inst.tint;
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
    let l = normalize(pos_radius.xyz - world);
    // Wrap the diffuse term a little so surfaces at grazing angles stay readable.
    let diffuse = clamp((dot(n, l) + 0.25) / 1.25, 0.0, 1.0);
    return color.rgb * diffuse * reach(pos_radius, color.w, world, falloff);
}

// How much of a point light's strength reaches `world`, whichever way the
// surface there faces: 1 at the light, nothing at `pos_radius.w` and
// beyond, and nothing behind the wall of a wall light, whose packed facing
// is `facing` (0 for an all-round light).
fn reach(pos_radius: vec4<f32>, facing: f32, world: vec3<f32>, falloff: f32) -> f32 {
    let d = length(pos_radius.xyz - world);
    // Softened inverse-square falloff, windowed to reach exactly zero at the radius.
    let x = clamp(d / pos_radius.w, 0.0, 1.0);
    let window = (1.0 - x * x) * (1.0 - x * x);
    var atten = window / (1.0 + falloff * d * d);
    // A wall light stops at its own wall, standing in for the shadow it
    // would cast on the far side.
    if facing >= 0.5 {
        let a = facing - 1.0 - PI;
        let front = vec3<f32>(cos(a), 0.0, sin(a));
        let ahead = dot(world - pos_radius.xyz, front);
        atten *= smoothstep(-WALL_LIGHT_BEHIND - 0.1, -WALL_LIGHT_BEHIND + 0.1, ahead);
    }
    return atten;
}

// How much a texel with alpha `alpha` on `layer` shines, 0 to 1: nothing
// unless the layer is one of those that shine, and there nothing where it
// is opaque and the most at the cutout level.
fn sheen_of(alpha: f32, layer: u32) -> f32 {
    let first = g.light_count.y;
    if layer < first || layer >= first + g.light_count.z {
        return 0.0;
    }
    return clamp((1.0 - alpha) / (1.0 - CUTOUT), 0.0, 1.0);
}

// The sheen a point light lays on a surface at `world` facing `n`, seen
// from the direction `v`: brightest where the surface is turned half way
// between the light and the eye, and falling off broadly round that.
fn glint(
    pos_radius: vec4<f32>,
    color: vec4<f32>,
    world: vec3<f32>,
    n: vec3<f32>,
    v: vec3<f32>,
    falloff: f32,
) -> vec3<f32> {
    let l = normalize(pos_radius.xyz - world);
    let h = normalize(l + v);
    let turned = pow(max(dot(n, h), 0.0), SHEEN_POWER);
    // Nothing on a surface the light is behind.
    let lit = smoothstep(-0.1, 0.2, dot(n, l));
    return color.rgb * (turned * lit * reach(pos_radius, color.w, world, falloff));
}

// The ambient light on a surface facing `n`.
fn ambient(n: vec3<f32>) -> vec3<f32> {
    return g.ambient.rgb * (1.0 + AMBIENT_UP * n.y + AMBIENT_ASIDE * (n.x * n.x - n.z * n.z));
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
fn texel(i: VsOut) -> vec4<f32> {
    let t = textureSample(tex, samp, i.uv, i.layer);
    if t.a < CUTOUT {
        discard;
    }
    return t;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let t = texel(i);
    let albedo = t.rgb * i.tint;
    let n = normalize(i.normal);

    let carried = point_light(g.light_pos, vec4<f32>(g.light_color.rgb, 0.0), i.world, n);
    // Moving instances get a higher ambient floor, and the carried light
    // (when the frame has one: its colour may be black) reaches them
    // further, so a figure stands out from the wall behind.
    var light = ambient(n) * mix(1.0, g.ambient.w, i.actor) + carried;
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
    // The sky's light, where there is one: full on what faces the moon,
    // wrapped a good way round so a wall turned from it is not left with
    // the ambient alone, and nothing on what faces straight away.
    light += g.sky_light.rgb * clamp((dot(n, g.moon_dir.xyz) + SKY_WRAP) / (1.0 + SKY_WRAP), 0.0, 1.0);
    // Only as many iterations as lights in use; the count is uniform, so
    // every pixel takes the same path.
    let count = min(g.light_count.x, MAX_LIGHTS);
    for (var k = 0u; k < count; k++) {
        let pl = g.lights[k];
        light += point_light(pl.pos_radius, pl.color, i.world, n);
    }

    var color = albedo * light;

    // What shines takes a sheen from the same lights: only instances wear
    // such layers, and most texels of those do not shine at all.
    let sheen = sheen_of(t.a, i.layer) * i.actor;
    if sheen > 0.0 {
        let v = normalize(g.camera_pos.xyz - i.world);
        // The dim room, in what faces the eye.
        var shine = ambient(n) * g.ambient.w * (SHEEN_ROOM * pow(max(dot(n, v), 0.0), 3.0));
        shine += glint(
            g.light_pos,
            vec4<f32>(g.light_color.rgb * max(g.light_color.w, 1.0), 0.0),
            i.world,
            n,
            v,
            g.fog.z,
        ) * SHEEN_LIGHT;
        shine += g.sky_light.rgb
            * (SHEEN_LIGHT * pow(max(dot(n, normalize(g.moon_dir.xyz + v)), 0.0), SHEEN_POWER));
        for (var k = 0u; k < count; k++) {
            let pl = g.lights[k];
            shine += glint(pl.pos_radius, pl.color, i.world, n, v, FALLOFF) * SHEEN_LIGHT;
        }
        let peak = max(max(albedo.r, max(albedo.g, albedo.b)), 1e-3);
        color += shine * (sheen * mix(vec3<f32>(1.0), albedo / peak, SHEEN_HUE));
    }
    return fogged(color, i.world);
}

// Glowing instances: their own colour, no light at all, still fogged.
@fragment
fn fs_glow(i: VsOut) -> @location(0) vec4<f32> {
    let albedo = texel(i).rgb * i.tint;
    return fogged(albedo, i.world);
}

// How much of what is behind it the brightest part of a flame hides, so
// that it keeps its colour in front of a lit wall instead of washing out.
const FIRE_HIDES: f32 = 0.3;

// Fire: a picture of light painted on black, added to what is behind it. It
// has no light on it but its own, and distance dims it into the dark rather
// than turning it the murk's colour, which it has behind it already.
@fragment
fn fs_fire(i: VsOut) -> @location(0) vec4<f32> {
    let light = textureSample(tex, samp, i.uv, i.layer).rgb * i.tint;
    let cam_d = length(g.camera_pos.xyz - i.world);
    let fog = clamp((cam_d - g.fog.x) / max(g.fog.y - g.fog.x, 1e-3), 0.0, 1.0);
    let seen = light * (1.0 - fog);
    let hides = FIRE_HIDES * clamp(max(seen.r, max(seen.g, seen.b)), 0.0, 1.0);
    return vec4<f32>(seen, hides);
}

// A shimmer: how strong it is on what does not shine (wood, hide, cloth)
// against what does; how much stronger on a face turned edge-on to the
// eye than on one that faces it; and how much of the thing under it it
// hides where it is whole.
const SHIMMER_DULL: f32 = 0.3;
const SHIMMER_EDGE: f32 = 0.6;
const SHIMMER_HIDES: f32 = 0.6;

// A shimmer: coloured light lying on an instance already drawn. A band of
// it lies across the thing where `band` is near nothing, falling off to
// either side as a bell does; it is strongest on the thing's steel, catches
// the faces turned from the eye, and takes none of the thing's own colour.
// It is light, so it is added; but as far as it is strong it also hides
// the surface under it, taking the thing's colour towards its own, so that
// it shows on pale steel in torchlight as it does on iron in the dark, and
// does not burn out to white. Drawn at the thing's own depth, so it is on its surface and
// nowhere else, with the same holes.
@fragment
fn fs_shimmer(i: VsOut) -> @location(0) vec4<f32> {
    let t = texel(i);
    let glide = exp(-i.band * i.band);
    let n = normalize(i.normal);
    let v = normalize(g.camera_pos.xyz - i.world);
    let turned = 1.0 - abs(dot(n, v));
    let lift = 1.0 + SHIMMER_EDGE * turned * turned;
    let takes = mix(SHIMMER_DULL, 1.0, sheen_of(t.a, i.layer));
    let cam_d = length(g.camera_pos.xyz - i.world);
    let fog = clamp((cam_d - g.fog.x) / max(g.fog.y - g.fog.x, 1e-3), 0.0, 1.0);
    let laid = i.glint * (glide * takes * lift * (1.0 - fog));
    let strong = clamp(max(laid.r, max(laid.g, laid.b)), 0.0, 1.0);
    // Its hue kept where it is past whole.
    let colour = laid / max(max(laid.r, max(laid.g, laid.b)), 1e-4);
    return vec4<f32>(colour * strong, strong * SHIMMER_HIDES);
}

// The sky: one triangle over the whole screen, behind everything.
struct SkyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) index: u32) -> SkyOut {
    let p = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u)) * 2.0 - 1.0;
    var o: SkyOut;
    o.clip = vec4<f32>(p, 1.0, 1.0);
    o.ndc = p;
    return o;
}

// A number from 0 to 1 for each cell of a grid, the same every time.
fn hash3(p: vec3<f32>) -> f32 {
    let q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}

// A number from 0 to 1 that varies smoothly over the plane, about once a
// unit, the same every time.
fn noise2(p: vec2<f32>) -> f32 {
    let c = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash3(vec3<f32>(c, 5.0));
    let b = hash3(vec3<f32>(c + vec2<f32>(1.0, 0.0), 5.0));
    let d = hash3(vec3<f32>(c + vec2<f32>(0.0, 1.0), 5.0));
    let e = hash3(vec3<f32>(c + vec2<f32>(1.0, 1.0), 5.0));
    return mix(mix(a, b, s.x), mix(d, e, s.x), s.y);
}

// How much cloud lies along a view ray, 0 to 1: thin, torn streaks combed
// one way across the sky, gathered into a few ragged banks with clear sky
// between, thinning to nothing at the horizon (so the horizon keeps the
// fog's colour). `cover` is roughly the share of the sky they take; `drift`
// carries them along their own length.
fn cloud(dir: vec3<f32>, cover: f32, drift: f32) -> f32 {
    if (cover <= 0.0 || dir.y <= CLOUD_FLOOR) {
        return 0.0;
    }
    // The sky as a flat sheet overhead, so cloud bunches up towards the
    // horizon as it does under a real one.
    let sheet = dir.xz / (dir.y + 0.22);
    // Turned so the streaks run aslant of the square, and squeezed across
    // their length so they are long.
    let across = sheet.x * 0.56 + sheet.y * 0.83;
    let along = sheet.y * 0.56 - sheet.x * 0.83 + drift;
    let banks = noise2(vec2<f32>(along * 0.21, across * 0.34) + 11.0);
    // Pushed about by a slower swell, so no streak runs straight for long
    // and their ends fray.
    let swell = vec2<f32>(
        noise2(vec2<f32>(along * 0.47, across * 0.61) + 3.7),
        noise2(vec2<f32>(along * 0.39, across * 0.71) + 41.3),
    ) - 0.5;
    var q = vec2<f32>(along * 0.85, across * 2.3) + swell * vec2<f32>(1.1, 2.2);
    var streaks = 0.0;
    var weight = 0.5;
    for (var octave = 0; octave < 4; octave++) {
        streaks += weight * noise2(q);
        q = q * 2.13 + vec2<f32>(17.3, 9.1);
        weight *= 0.56;
    }
    // `streaks` runs about 0.25 to 0.85 round a middle of 0.54; the banks
    // say where it may show.
    let need = 0.70 - 0.35 * clamp(cover, 0.0, 1.0) - 0.30 * (banks - 0.5);
    let thick = smoothstep(need, need + 0.17, streaks);
    return thick * smoothstep(CLOUD_FLOOR, CLOUD_FULL, dir.y);
}

// The night sky along the view ray: dark overhead and paler towards the
// horizon, which is the fog's colour, so the far roofs fade into it; stars,
// fixed and thinning out low down; the moon, a disc with a bite of shadow
// out of it, wearing a soft ring of its own light; and a little thin cloud
// that hides the stars and shows pale where it drifts near the moon.
@fragment
fn fs_sky(i: SkyOut) -> @location(0) vec4<f32> {
    let far = g.inv_view_proj * vec4<f32>(i.ndc, 1.0, 1.0);
    let dir = normalize(far.xyz / far.w - g.camera_pos.xyz);
    let up = clamp(dir.y, 0.0, 1.0);
    var color = mix(g.sky_horizon.rgb, g.sky_zenith.rgb, sqrt(up));

    let moon = g.moon_dir.xyz;
    let cos_r = g.moon_dir.w;
    let m = dot(dir, moon);
    let sin_r = sqrt(max(1.0 - cos_r * cos_r, 0.0));
    // How far the ray is from the moon's middle, in discs' radii.
    let off = sqrt(max(2.0 - 2.0 * m, 0.0)) / max(sin_r, 1e-4);

    let cover = g.sky_horizon.w;
    let veil = cloud(dir, cover, g.sky_light.w);
    // Its lit side: where the cloud is thinner a step towards the moon,
    // the moon's light catches its edge.
    let towards = normalize(dir + (moon - dir * m) * 0.05);
    let rim = clamp(veil - cloud(towards, cover, g.sky_light.w), 0.0, 1.0);

    let p = dir * STAR_GRID;
    let cell = floor(p);
    let lit = step(1.0 - STAR_SHARE, hash3(cell));
    let at = 0.2 + 0.6 * vec3<f32>(hash3(cell + 17.0), hash3(cell + 31.0), hash3(cell + 59.0));
    // How much of the grid one pixel spans here.
    let grain = max(length(dpdx(p)), length(dpdy(p)));
    let size = max(0.07 + 0.11 * hash3(cell + 7.0), STAR_GRAIN * grain);
    let point = 1.0 - smoothstep(0.0, size, length(fract(p) - at));
    let bright = 0.3 + 0.7 * hash3(cell + 3.0);
    let low = smoothstep(STAR_FLOOR, STAR_FULL, dir.y);
    let stars = lit * point * bright * low * g.sky_zenith.w * (1.0 - veil);
    color += vec3<f32>(0.82, 0.86, 1.0) * stars;

    // The air between here and the moon takes the sky's hue, so the ring
    // and the lit cloud are the moon's light gone cool, not the disc's bone.
    let peak = max(g.moon_color.r, max(g.moon_color.g, g.moon_color.b));
    let air = g.sky_horizon.rgb / max(max(g.sky_horizon.r, max(g.sky_horizon.g, g.sky_horizon.b)), 1e-5);
    let cool = mix(g.moon_color.rgb, air * peak, 0.6);

    // Cloud: away from the moon a shade paler than the sky behind it and
    // no more, near the moon lit by it, brightest on the edge towards it.
    let near_moon = exp(-off * CLOUD_MOON_REACH);
    let cloud_color = g.sky_horizon.rgb * CLOUD_PALE
        + cool * (near_moon * CLOUD_MOONLIT * (0.45 + 0.55 * min(rim * 4.0, 1.0)));
    color = mix(color, cloud_color, veil * CLOUD_BODY);

    let edge = 0.0004;
    let disc = smoothstep(cos_r - edge, cos_r + edge, m);
    // The bite: a second disc the same size, set off to one side.
    let side = normalize(cross(moon, vec3<f32>(0.0, 1.0, 0.0)) + vec3<f32>(0.0, 0.35, 0.0));
    let shade = normalize(moon + side * sin_r * 1.05);
    let bite = smoothstep(cos_r - edge * 2.0, cos_r + edge * 2.0, dot(dir, shade));
    // The ring: brightest where it meets the disc, gone by a little over
    // two radii from the middle. Painted into the sky, not a bloom.
    let ring = g.moon_color.w * exp(-RING_FALL * max(off - 1.0, 0.0));
    color += cool * ring;
    // Cloud across the moon dims it a little; it never hides it.
    color += g.moon_color.rgb * (disc * (1.0 - 0.94 * bite) * (1.0 - 0.45 * veil));
    return vec4<f32>(color, 1.0);
}
