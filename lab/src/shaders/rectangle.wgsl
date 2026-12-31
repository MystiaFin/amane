@group(0) @binding(0) var<uniform> canvas_size: vec2<f32>;

// what place hands over to color
struct PlacedCorner {
    @builtin(position) position: vec4<f32>,
    @location(0) rectangle_color: vec4<f32>,
    @location(2) top_radii: vec4<f32>,    // left corner, then right corner
    @location(4) bottom_radii: vec4<f32>, // right corner, then left corner
    @location(1) position_and_size: vec4<f32>,
    @location(3) corner_power: f32,
    @location(5) border_thickness: f32,
    @location(6) border_color: vec4<f32>,
}

// runs once per corner, and says where that corner goes
@vertex
fn place(
    @location(0) rectangle_color: vec4<f32>,
    @location(1) position_and_size: vec4<f32>,
    @location(2) top_radii: vec4<f32>,
    @location(4) bottom_radii: vec4<f32>,
    @location(3) corner_power: f32,
    @location(5) border_thickness: f32,
    @location(6) border_color: vec4<f32>,
    @builtin(vertex_index) corner_number: u32,
) -> PlacedCorner {
    let x = position_and_size.x;
    let y = position_and_size.y;
    let width = position_and_size.z;
    let height = position_and_size.w;

    // the gpu only draws triangles, so a rectangle is two of them
    var corners = array<vec2<f32>, 6>(
        // first triangle
        vec2(x, y),                  // top left
        vec2(x + width, y),          // top right
        vec2(x, y + height),         // bottom left

        // second triangle
        vec2(x, y + height),         // bottom left
        vec2(x + width, y),          // top right
        vec2(x + width, y + height), // bottom right
    );

    let corner = corners[corner_number];

    // turn pixels into the gpu's own range, -1 to 1
    let placed_x = corner.x / canvas_size.x * 2.0 - 1.0;
    let placed_y = 1.0 - corner.y / canvas_size.y * 2.0;

    return PlacedCorner(
        vec4(placed_x, placed_y, 0.0, 1.0),
        rectangle_color,
        top_radii,
        bottom_radii,
        position_and_size,
        corner_power,
        border_thickness,
        border_color,
    );
}

// runs once per pixel inside the rectangle, and says its color
@fragment
fn color(corner: PlacedCorner) -> @location(0) vec4<f32> {
    let middle = corner.position_and_size.xy + corner.position_and_size.zw * 0.5;
    let from_middle = abs(corner.position.xy - middle);

    // the radius of the corner closest to the pixel: x along the top or bottom edge, y along the side
    let on_the_right = corner.position.x > middle.x;
    let top_radius = select(corner.top_radii.xy, corner.top_radii.zw, on_the_right);
    let bottom_radius = select(corner.bottom_radii.zw, corner.bottom_radii.xy, on_the_right);
    let radius = select(top_radius, bottom_radius, corner.position.y > middle.y);

    // where that corner's curve is measured from
    let center = corner.position_and_size.zw * 0.5 - radius;

    let power = corner.corner_power;

    // dividing by the radius lets both edges have their own length, and puts the curve at exactly 1
    let offset = (from_middle - center) / radius;
    let from_center = pow(pow(offset.x, power) + pow(offset.y, power), 1.0 / power);

    // how much from_center changes over one pixel, so the smooth edge stays one pixel wide
    let change_per_pixel = pow(from_center, 1.0 - power) * length(pow(offset, vec2(power - 1.0)) / radius);

    // how many pixels the pixel is from the closest edge
    let from_edges = corner.position_and_size.zw * 0.5 - from_middle;
    var from_edge = min(from_edges.x, from_edges.y);

    // in a corner, the closest edge is the curve
    if from_middle.x > center.x && from_middle.y > center.y {
        from_edge = (1.0 - from_center) / change_per_pixel;
    }

    // 1 inside the rectangle, 0 outside, in between on the edge so it looks smooth
    let opacity = clamp(from_edge + 0.5, 0.0, 1.0);

    var pixel_color = corner.rectangle_color;

    if corner.border_thickness > 0.0 {
        // 1 in the border, 0 past it
        let in_border = clamp(corner.border_thickness - from_edge + 0.5, 0.0, 1.0);
        let border = corner.border_color * in_border;

        // a see-through border lets the rectangle's color show under it
        pixel_color = border + pixel_color * (1.0 - border.a);
    }

    return pixel_color * opacity;
}
