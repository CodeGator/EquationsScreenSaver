// Lays the page and its glow over the night.

struct Look {
    night: vec4f,
}

@group(0) @binding(0) var smooth_: sampler;
@group(0) @binding(1) var page: texture_2d<f32>;
@group(0) @binding(2) var glow: texture_2d<f32>;
@group(0) @binding(3) var<uniform> look: Look;

struct Out {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn vs(@builtin(vertex_index) vertex: u32) -> Out {
    let uv = vec2f(f32((vertex << 1u) & 2u), f32(vertex & 2u));
    return Out(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

@fragment
fn fs(in: Out) -> @location(0) vec4f {
    let sharp = textureSample(page, smooth_, in.uv).rgb;
    let soft = textureSample(glow, smooth_, in.uv).rgb;
    let light = sharp * 0.95 + soft * 0.6;
    // Brightness rolls off rather than clipping, so that colors stay colors.
    let shown = 1.0 - exp(-light * 1.35);
    return vec4f(look.night.rgb + shown * (1.0 - look.night.rgb), 1.0);
}
