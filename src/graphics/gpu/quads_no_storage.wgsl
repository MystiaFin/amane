// rounded rectangles, borders, letters and images, each drawn as one quad of two triangles

// what kind of quad it is, the same numbers as SHAPE, LETTER and PICTURE in quads.rs
const KIND_SHAPE: f32 = 0.0;
const KIND_LETTER: f32 = 1.0;
const KIND_PICTURE: f32 = 2.0;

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

@group(0) @binding(1) var<uniform> canvas_size: vec4<f32>;
@group(0) @binding(2) var atlas: texture_2d<f32>;

@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var picture_sampler: sampler;

// what the vertex step hands on to every pixel of the quad
struct Pixel {
    // where the gpu puts it, -1 to 1 across the canvas
    @builtin(position) gpu_position: vec4<f32>,

    // where it is on the canvas, in pixels
    @location(0) canvas_point: vec2<f32>,

    // where it reads from in the atlas or the image
    @location(1) source_point: vec2<f32>,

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
fn vertex(@builtin(vertex_index) vertex: u32, quad: Quad) -> Pixel {
    // the two triangles' corners, from 0 to 1 across the quad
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
    var margin = 1.0;

    if quad.shape.w != KIND_SHAPE {
        margin = 0.0;
    }

    let grown_position = quad.rect.xy - margin;
    let grown_size = quad.rect.zw + margin * 2.0;

    let canvas_point = grown_position + corner * grown_size;

    // the gpu wants -1 to 1 from left to right, and 1 to -1 from top to bottom
    let gpu_x = canvas_point.x / canvas_size.x * 2.0 - 1.0;
    let gpu_y = 1.0 - canvas_point.y / canvas_size.y * 2.0;

    var pixel: Pixel;

    pixel.gpu_position = vec4<f32>(gpu_x, gpu_y, 0.0, 1.0);
    pixel.canvas_point = canvas_point;
    pixel.source_point = mix(quad.source.xy, quad.source.zw, corner);
    pixel.rect = quad.rect;
    pixel.clip = quad.clip;
    pixel.color = quad.color;
    pixel.shape = quad.shape;
    pixel.inner_clip = quad.inner_clip;
    pixel.radius = quad.radius;
    pixel.clip_radius = quad.clip_radius;
    pixel.inner_radius = quad.inner_radius;

    return pixel;
}

// how far point is from the rounded rectangle's edge, below zero inside
fn distance_to_rounded_rectangle(
    point: vec2<f32>,
    position: vec2<f32>,
    size: vec2<f32>,
    radius: vec4<f32>,
) -> f32 {
    let half_size = size * 0.5;
    let middle = position + half_size;

    let from_middle = point - middle;

    // the corner of the quarter the point is in, y grows downward
    let on_right = from_middle.x > 0.0;
    let on_bottom = from_middle.y > 0.0;

    let top_radius = select(radius.x, radius.y, on_right);
    let bottom_radius = select(radius.w, radius.z, on_right);
    let corner_radius = select(top_radius, bottom_radius, on_bottom);

    // a corner can't be rounder than half the shorter side
    let safe_radius = clamp(corner_radius, 0.0, min(half_size.x, half_size.y));

    // how far past the edge on each side, with the edge pulled in by the corner
    let past_edge = abs(from_middle) - half_size + safe_radius;

    let inside = min(max(past_edge.x, past_edge.y), 0.0);
    let outside = length(max(past_edge, vec2<f32>(0.0)));

    return inside + outside - safe_radius;
}

// how much of the pixel the shape covers, 0 to 1
fn coverage(distance: f32) -> f32 {
    return clamp(0.5 - distance, 0.0, 1.0);
}

@fragment
fn fragment(pixel: Pixel) -> @location(0) vec4<f32> {
    // sampled for every quad, since sampling has to happen outside of branches
    let picture_color = textureSample(picture, picture_sampler, pixel.source_point);

    // how much each clip lets the pixel show, 0 to 1
    let outer_clip_distance = distance_to_rounded_rectangle(
        pixel.canvas_point,
        pixel.clip.xy,
        pixel.clip.zw,
        pixel.clip_radius,
    );

    let inner_clip_distance = distance_to_rounded_rectangle(
        pixel.canvas_point,
        pixel.inner_clip.xy,
        pixel.inner_clip.zw,
        pixel.inner_radius,
    );

    let clip_shows = coverage(outer_clip_distance) * coverage(inner_clip_distance);

    // images hold premultiplied colors already, the color's alpha fades them
    if pixel.shape.w == KIND_PICTURE {
        return picture_color * pixel.color.a * clip_shows;
    }

    // how much of the pixel the letter or shape covers, 0 to 1
    var covered = 0.0;

    if pixel.shape.w == KIND_LETTER {
        let atlas_texel = vec2<i32>(floor(pixel.source_point));

        covered = textureLoad(atlas, atlas_texel, 0).r;
    } else {
        let distance = distance_to_rounded_rectangle(
            pixel.canvas_point,
            pixel.rect.xy,
            pixel.rect.zw,
            pixel.radius,
        );

        covered = coverage(distance);

        let thickness = pixel.shape.x;

        // a border is the shape minus the same shape pulled in by the thickness
        if thickness > 0.0 {
            let hole_position = pixel.rect.xy + thickness;
            let hole_size = pixel.rect.zw - thickness * 2.0;
            let hole_radius = max(pixel.radius - thickness, vec4<f32>(0.0));

            var hole = 0.0;

            if hole_size.x > 0.0 && hole_size.y > 0.0 {
                let hole_distance = distance_to_rounded_rectangle(
                    pixel.canvas_point,
                    hole_position,
                    hole_size,
                    hole_radius,
                );

                hole = coverage(hole_distance);
            }

            covered = covered * (1.0 - hole);
        }
    }

    covered = covered * clip_shows;

    let alpha = pixel.color.a * covered;

    return vec4<f32>(pixel.color.rgb * alpha, alpha);
}
