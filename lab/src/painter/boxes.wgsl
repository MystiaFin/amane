// runs once per corner, and says where that corner goes
struct PlacedCorner {
    @builtin(position) position: vec4<f32>,
    @location(0) box_color: vec4<f32>,
}

@vertex
fn place(@location(0) box_color: vec4<f32>, @location(1) box_corner: vec2<f32>) -> PlacedCorner {
    let corner = box_corner;

    return PlacedCorner(vec4(corner, 0.0, 1.0), box_color);
}

// runs once per pixel inside the box, and says its color
@fragment
fn color(corner: PlacedCorner) -> @location(0) vec4<f32> {
    return corner.box_color;
}
