// Spreads the light of the page into a wide, soft glow.

@group(0) @binding(0) var smooth_: sampler;
@group(0) @binding(1) var source_: texture_2d<f32>;

struct Out {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn vs(@builtin(vertex_index) vertex: u32) -> Out {
    // One triangle that covers the target.
    let uv = vec2f(f32((vertex << 1u) & 2u), f32(vertex & 2u));
    return Out(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

fn around(uv: vec2f, reach: f32) -> vec3f {
    let step = reach / vec2f(textureDimensions(source_));
    var sum = textureSample(source_, smooth_, uv).rgb * 4.0;
    for (var y = -1; y <= 1; y += 2) {
        for (var x = -1; x <= 1; x += 2) {
            sum += textureSample(source_, smooth_, uv + vec2f(f32(x), f32(y)) * step).rgb;
        }
    }
    return sum / 8.0;
}

// To a picture half the size.
@fragment
fn shrink(in: Out) -> @location(0) vec4f {
    return vec4f(around(in.uv, 1.0), 1.0);
}

// Back up, to be added to the picture twice the size.
@fragment
fn spread(in: Out) -> @location(0) vec4f {
    return vec4f(around(in.uv, 0.8) * 0.8, 1.0);
}
