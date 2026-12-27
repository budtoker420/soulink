// The 2D overlay: solid quads, bitmap-font glyphs and texture-array images in
// pixel coordinates, alpha blended over the 3D scene.

struct UiGlobals {
    // xy render target size in pixels
    screen: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: UiGlobals;
// Font coverage atlas, read texel by texel (see coverage).
@group(0) @binding(1) var font: texture_2d<f32>;
// The renderer's material texture array, for images.
@group(1) @binding(0) var tex: texture_2d_array<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsIn {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) layer: u32,
    @location(4) mode: u32,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) layer: u32,
    @location(3) @interpolate(flat) mode: u32,
};

const MODE_GLYPH: u32 = 1u;
const MODE_IMAGE: u32 = 2u;
const MODE_PICTURE: u32 = 3u;
const MODE_SHADE: u32 = 4u;

// The target is sRGB, so the shader works in linear light and the hardware
// encodes on write: an opaque sRGB colour lands on screen exactly as given.
fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

@vertex
fn vs_main(v: VsIn) -> VsOut {
    var o: VsOut;
    let ndc = v.position / u.screen.xy * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
    o.clip = vec4<f32>(ndc, 0.0, 1.0);
    o.uv = v.uv;
    o.color = vec4<f32>(srgb_to_linear(clamp(v.color.rgb, vec3<f32>(0.0), vec3<f32>(1.0))), v.color.a);
    o.layer = v.layer;
    o.mode = v.mode;
    return o;
}

// How much of a pixel the font covers, which steps `across` and `down` it in
// texels to the next: a pixel of text at a whole scale lies in one texel, and
// one of text shrunk to fit is shared between several.
fn coverage(uv: vec2<f32>, across: vec2<f32>, down: vec2<f32>) -> f32 {
    var sum = 0.0;
    for (var n = 0; n < 16; n++) {
        let at = (vec2<f32>(f32(n % 4), f32(n / 4)) - 1.5) / 4.0;
        let texel = vec2<i32>(floor(uv + across * at.x + down * at.y));
        if all(texel >= vec2<i32>(0)) {
            sum += textureLoad(font, texel, 0).r;
        }
    }
    return sum / 16.0;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    var c = i.color;
    // Taken before the branches: a mip level needs them, and they may only
    // be asked for where every pixel goes the same way.
    let across = dpdx(i.uv);
    let down = dpdy(i.uv);
    if i.mode == MODE_GLYPH {
        c.a *= coverage(i.uv, across, down);
    } else if i.mode == MODE_IMAGE {
        let t = textureSampleLevel(tex, samp, i.uv, i.layer, 0.0);
        c = vec4<f32>(c.rgb * t.rgb, c.a * t.a);
    } else if i.mode == MODE_PICTURE {
        let t = textureSampleGrad(tex, samp, i.uv, i.layer, across, down);
        c = vec4<f32>(c.rgb * t.rgb, c.a * t.a);
    } else if i.mode == MODE_SHADE {
        let t = textureSampleGrad(tex, samp, i.uv, i.layer, across, down);
        let light = sqrt(dot(t.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)));
        c = vec4<f32>(c.rgb * (0.45 + 1.1 * light), c.a * t.a);
    }
    if c.a <= 0.0 {
        discard;
    }
    return c;
}
