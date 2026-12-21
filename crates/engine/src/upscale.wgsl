// Stretches the world, drawn in fewer lines of pixels, over the target.
//
// Each of the world's pixels stays a crisp square: nothing is smoothed
// inside one, and only the seam between two is blended, over one pixel of
// the target. Picking the nearest pixel outright would make the squares
// uneven wherever the target is not a whole number of times the world's
// size (every third one a pixel wider, say), which crawls as the view
// turns; blending the seams keeps them even at any size. Where the target
// is a whole number of times the size, no seam falls inside a pixel of the
// target and every square is one flat colour.

@group(0) @binding(0) var world: texture_2d<f32>;
@group(0) @binding(1) var world_sampler: sampler;

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

// One triangle with no vertices of its own, covering the whole target.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> Out {
    let p = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var o: Out;
    o.clip = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    return o;
}

@fragment
fn fs_main(i: Out) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(world));
    // Where this pixel of the target falls, in the world's pixels.
    let at = i.uv * size;
    // The nearest seam between two of them, and how many of them one pixel
    // of the target spans.
    let seam = floor(at + 0.5);
    let grain = max(fwidth(at), vec2<f32>(1e-6));
    // Away from a seam this lands on the middle of a pixel of the world,
    // which the sampler gives back untouched; within half a pixel of the
    // target of one, it slides across and the two blend.
    let p = seam + clamp((at - seam) / grain, vec2<f32>(-0.5), vec2<f32>(0.5));
    return textureSampleLevel(world, world_sampler, p / size, 0.0);
}
