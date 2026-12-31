@group(0) @binding(0) var<uniform> canvas_size: vec2<f32>;

// what place hands over to color
struct PlacedCorner {
    @builtin(position) position: vec4<f32>,
    @location(0) rectangle_color: vec4<f32>,
    @location(2) radii: vec4<f32>,
    @location(1) position_and_size: vec4<f32>,
    @location(3) corner_power: f32,
}

// runs once per corner, and says where that corner goes
@vertex
fn place(
    @location(0) rectangle_color: vec4<f32>,
    @location(1) position_and_size: vec4<f32>,
    @location(2) radii: vec4<f32>,
    @location(3) corner_power: f32,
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

    return PlacedCorner(vec4(placed_x, placed_y, 0.0, 1.0), rectangle_color, radii, position_and_size, corner_power);
}

// runs once per pixel inside the rectangle, and says its color
@fragment
fn color(corner: PlacedCorner) -> @location(0) vec4<f32> {
    let middle = corner.position_and_size.xy + corner.position_and_size.zw * 0.5;
    let from_middle = abs(corner.position.xy - middle);

    // the radius of the corner closest to the pixel
    let side = select(corner.radii.xw, corner.radii.yz, corner.position.x > middle.x);
    let radius = select(side.x, side.y, corner.position.y > middle.y);

    // how far the pixel is from the middle of that corner's circle
    let center = corner.position_and_size.zw * 0.5 - radius;

    let power = corner.corner_power;
    let offset = from_middle - center;
    let from_center = pow(pow(offset.x, power) + pow(offset.y, power), 1.0 / power);

    // 1 inside the circle, 0 outside, in between on the edge so it looks smooth
    let opacity = clamp(radius - from_center + 0.5, 0.0, 1.0);

    // only the corners get rounded
    if from_middle.x > center.x && from_middle.y > center.y {
        return corner.rectangle_color * opacity;
    } else {
        return corner.rectangle_color;
    }
}
