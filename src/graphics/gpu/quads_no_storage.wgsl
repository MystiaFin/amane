// rounded rectangles, borders, letters and images, each drawn as one quad of two triangles

struct Quad {
    // where it is on the canvas, in pixels: x, y, width, height
    @location(0) rect: vec4<f32>,

    // it only shows inside this rounded rectangle, and inside inner_clip too
    @location(1) clip: vec4<f32>,

    // not premultiplied, 0 to 1
    @location(2) color: vec4<f32>,

    // border thickness (0 fills it), two unused, and the kind:
    // 0 a shape, 1 a letter, 2 an image
    @location(3) shape: vec4<f32>,

    // where it reads from, left, top, right, bottom: a letter's texels in the atlas,
    // or the part of the image, from 0 to 1
    @location(4) source: vec4<f32>,

    @location(5) inner_clip: vec4<f32>,

    // corner radii of the quad, its clip and its inner clip, clockwise from the top left
    @location(6) radius: vec4<f32>,
    @location(7) clip_radius: vec4<f32>,
    @location(8) inner_radius: vec4<f32>,
}


@group(0) @binding(1) var<uniform> canvas: vec4<f32>;
@group(0) @binding(2) var atlas: texture_2d<f32>;

@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var picture_sampler: sampler;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) point: vec2<f32>,
    @location(1) source: vec2<f32>,
    @location(2) rect: vec4<f32>,
    @location(3) clip: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) shape: vec4<f32>,
    @location(6) inner_clip: vec4<f32>,
    @location(7) radius: vec4<f32>,
    @location(8) clip_radius: vec4<f32>,
    @location(9) inner_radius: vec4<f32>,
}

@vertex
fn vertex(@builtin(vertex_index) vertex: u32, quad: Quad) -> VertexOutput {
   var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
    );

    let corner = corners[vertex];

    // a shape's soft edge reaches half a pixel past it, letters and images fill theirs exactly
    var grow = 1.0;

    if quad.shape.w != 0.0 {
        grow = 0.0;
    }

    let point = quad.rect.xy - grow + corner * (quad.rect.zw + grow * 2.0);

    let size = canvas.xy;

    var out: VertexOutput;

    out.position = vec4<f32>(point.x / size.x * 2.0 - 1.0, 1.0 - point.y / size.y * 2.0, 0.0, 1.0);
    out.point = point;
    out.source = mix(quad.source.xy, quad.source.zw, corner);
    out.rect = quad.rect;
    out.clip = quad.clip;
    out.color = quad.color;
    out.shape = quad.shape;
    out.inner_clip = quad.inner_clip;
    out.radius = quad.radius;
    out.clip_radius = quad.clip_radius;
    out.inner_radius = quad.inner_radius;
    return out;
}

// how far point is outside the rounded rectangle, negative inside;
// radius holds the corners clockwise from the top left
fn rounded_rectangle(point: vec2<f32>, rect: vec4<f32>, radius: vec4<f32>) -> f32 {
    let half = rect.zw * 0.5;
    let center = rect.xy + half;

    let from_center = point - center;

    // the corner of the quarter the point is in, y grows downward
    let side = select(radius.xw, radius.yz, from_center.x > 0.0);
    let corner = select(side.x, side.y, from_center.y > 0.0);

    let safe_radius = clamp(corner, 0.0, min(half.x, half.y));

    let offset = abs(from_center) - half + safe_radius;

    let inside = min(max(offset.x, offset.y), 0.0);
    let outside = length(max(offset, vec2<f32>(0.0)));

    return inside + outside - safe_radius;
}

// one pixel of soft edge
fn coverage(distance: f32) -> f32 {
    return clamp(0.5 - distance, 0.0, 1.0);
}

@fragment
fn fragment(corner: VertexOutput) -> @location(0) vec4<f32> {
   // sampled for every quad, since sampling has to happen outside of branches
    let image = textureSample(picture, picture_sampler, corner.source);

    let outer_clip = coverage(rounded_rectangle(corner.point, corner.clip, corner.clip_radius));
    let inner_clip = coverage(rounded_rectangle(corner.point, corner.inner_clip, corner.inner_radius));

    let clip = outer_clip * inner_clip;

    // images hold premultiplied colors already, the color's alpha fades them
    if corner.shape.w == 2.0 {
        return image * corner.color.a * clip;
    }

    var amount = 0.0;

    if corner.shape.w == 1.0 {
        amount = textureLoad(atlas, vec2<i32>(floor(corner.source)), 0).r;
    } else {
        amount = coverage(rounded_rectangle(corner.point, corner.rect, corner.radius));

        let thickness = corner.shape.x;

        // a border is the shape minus the same shape pulled in by the thickness
        if thickness > 0.0 {
            let inner = vec4<f32>(corner.rect.xy + thickness, corner.rect.zw - thickness * 2.0);
            let inner_radius = max(corner.radius - thickness, vec4<f32>(0.0));

            var hole = 0.0;

            if inner.z > 0.0 && inner.w > 0.0 {
                hole = coverage(rounded_rectangle(corner.point, inner, inner_radius));
            }

            amount = amount * (1.0 - hole);
        }
    }

    amount = amount * clip;

    let alpha = corner.color.a * amount;

    return vec4<f32>(corner.color.rgb * alpha, alpha);
}
