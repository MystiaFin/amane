// the screen goes from -1 to 1 both ways, with 0 in the middle
const CORNERS = array(
    vec2(-0.5, -0.5),
    vec2(0.5, -0.5),
    vec2(-0.5, 0.5),
    vec2(-0.5, 0.5),
    vec2(0.5, -0.5),
    vec2(0.5, 0.5),
);

// runs once per corner, and says where that corner goes
struct PlacedCorner {
    @builtin(position) position: vec4<f32>,
    @location(0) box_color: vec4<f32>,
}

@vertex
fn place(@builtin(vertex_index) index: u32, @location(0) box_color: vec4<f32>) -> PlacedCorner {
    let corner = CORNERS[index];

    return PlacedCorner(vec4(corner, 0.0, 1.0), box_color);
}

// runs once per pixel inside the box, and says its color
@fragment
fn color(corner: PlacedCorner) -> @location(0) vec4<f32> {
    return corner.box_color;
}
