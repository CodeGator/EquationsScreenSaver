struct View {
    // Width and height in pixels, then how bright.
    size: vec4f,
}

struct Shape {
    points: array<vec2f, 4>,
    uv: array<vec2f, 2>,
    colour: vec4f,
    // Kind, then half width and glow reach for a line, or whether a letter is bare.
    params: vec4f,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> shapes: array<Shape>;
@group(0) @binding(2) var smooth_: sampler;
@group(0) @binding(3) var letters: texture_2d<f32>;

struct Out {
    @builtin(position) position: vec4f,
    @location(0) pixel: vec2f,
    @location(1) uv: vec2f,
    @location(2) @interpolate(flat) shape: u32,
}

@vertex
fn vs(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> Out {
    // Two triangles over corners 0 to 3.
    var order = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
    let corner = order[vertex];
    let s = shapes[instance];
    var out: Out;
    var at: vec2f;
    if s.params.x == 0.0 {
        // A box around the line, wide enough for its glow.
        let a = s.points[0];
        let b = s.points[1];
        var along = b - a;
        if length(along) < 0.001 {
            along = vec2f(1.0, 0.0);
        }
        along = normalize(along);
        let across = vec2f(-along.y, along.x);
        let reach = s.params.y + s.params.z;
        let first = corner == 0u || corner == 3u;
        let end = select(b + along * reach, a - along * reach, first);
        let side = select(1.0, -1.0, corner < 2u);
        at = end + across * side * reach;
    } else {
        at = s.points[corner];
        let right = corner == 1u || corner == 2u;
        let low = corner > 1u;
        out.uv = vec2f(
            select(s.uv[0].x, s.uv[1].x, right),
            select(s.uv[0].y, s.uv[1].y, low),
        );
    }
    out.pixel = at;
    out.shape = instance;
    out.position = vec4f(at.x / view.size.x * 2.0 - 1.0, 1.0 - at.y / view.size.y * 2.0, 0.0, 1.0);
    return out;
}

@fragment
fn fs(in: Out) -> @location(0) vec4f {
    let s = shapes[in.shape];
    // Sampled before branching, as derivatives must be taken in step.
    let ink = textureSample(letters, smooth_, in.uv).rg;
    var core = 0.0;
    var halo = 0.0;
    if s.params.x == 0.0 {
        let a = s.points[0];
        let ab = s.points[1] - a;
        let h = clamp(dot(in.pixel - a, ab) / max(dot(ab, ab), 0.0001), 0.0, 1.0);
        let d = length(in.pixel - a - ab * h);
        core = clamp(s.params.y - d + 0.5, 0.0, 1.0);
        let far = max(d - s.params.y, 0.0) / s.params.z;
        halo = 0.3 * max(exp(-3.0 * far * far) - 0.0498, 0.0);
    } else if s.params.x == 1.0 {
        core = ink.r;
        halo = 0.3 * ink.g * (1.0 - s.params.y);
    } else if s.params.x == 2.0 {
        halo = 1.0;
    } else {
        // The Mandelbrot set: brightest where a point takes longest to escape.
        var z = vec2f(0.0);
        var n = 0.0;
        while n < s.params.y && dot(z, z) <= 16.0 {
            z = vec2f(z.x * z.x - z.y * z.y, 2.0 * z.x * z.y) + in.uv;
            n += 1.0;
        }
        if dot(z, z) <= 16.0 {
            halo = 0.11;
        } else {
            let smoothed = n + 1.0 - log2(log2(dot(z, z)) * 0.5);
            halo = 0.85 * pow(clamp((smoothed - 3.0) / 37.0, 0.0, 1.0), 1.2);
        }
    }
    // The middle of a stroke is nearly white, like a lit tube.
    let hot = mix(s.colour.rgb, vec3f(1.0), 0.3);
    let light = max(hot * core * 0.82, s.colour.rgb * halo);
    return vec4f(light * s.colour.a * view.size.z, 1.0);
}
