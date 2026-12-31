use wgpu::{
    ColorTargetState, Device, FragmentState, RenderPipeline, RenderPipelineDescriptor,
    TextureFormat, VertexBufferLayout, VertexState,
};

// turns numbers into bytes, since the gpu only reads bytes
pub fn to_bytes(values: &[f32]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for value in values {
        let bytes = value.to_ne_bytes();

        values_in_bytes.extend_from_slice(&bytes);
    }

    values_in_bytes
}

#[derive(Default, Clone, Copy)]
pub enum Corner {
    #[default]
    Round,
    Squircle,
    Bevel,
    Power(f32),
}

impl Corner {
    // the shader draws every shape with one formula, only this number changes
    fn power(self) -> f32 {
        match self {
            Corner::Round => 2.0,
            Corner::Squircle => 4.0,
            Corner::Bevel => 1.0,
            Corner::Power(power) => power,
        }
    }
}

// in pixels, from the window's top left
#[derive(Default)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    // top left, top right, bottom right, bottom left
    // each one is [along the top or bottom edge, along the side edge]
    pub radii: [[f32; 2]; 4],
    pub corner: Corner,
    pub color: [f32; 4], // rgba. pretty self explanatory
    pub border_thickness: f32,
    pub border_color: [f32; 4],
}

// exactly what the gpu receives for one rectangle
// repr(C) keeps the fields in this order
#[repr(C)]
struct SentRectangle {
    position_and_size: [f32; 4],
    color: [f32; 4],
    radii: [[f32; 2]; 4],
    corner_power: f32,
    border_thickness: f32,
    border_color: [f32; 4],
}

pub const RECTANGLE_SIZE_IN_BYTES: u64 = size_of::<SentRectangle>() as u64;

// turns every rectangle into bytes, one after another, in the order of SentRectangle
pub fn rectangles_to_bytes(rectangles: &[Rectangle]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for rectangle in rectangles {
        let sent = SentRectangle {
            position_and_size: [rectangle.x, rectangle.y, rectangle.width, rectangle.height],
            color: rectangle.color,
            radii: rectangle.radii,
            corner_power: rectangle.corner.power(),
            border_thickness: rectangle.border_thickness,
            border_color: rectangle.border_color,
        };

        values_in_bytes.extend(to_bytes(&sent.position_and_size));
        values_in_bytes.extend(to_bytes(&sent.color));
        values_in_bytes.extend(to_bytes(sent.radii.as_flattened()));
        values_in_bytes.extend(to_bytes(&[sent.corner_power]));
        values_in_bytes.extend(to_bytes(&[sent.border_thickness]));
        values_in_bytes.extend(to_bytes(&sent.border_color));
    }

    values_in_bytes
}

pub fn rectangle_pipeline(device: &Device, format: TextureFormat) -> RenderPipeline {
    // here's where the shader file location is specified
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/rectangle.wgsl"));

    // broilerplates
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("rectangle pipeline"),
        layout: None,
        vertex: VertexState {
            module: &shader,
            entry_point: Some("place"),
            compilation_options: Default::default(),
            buffers: &[Some(VertexBufferLayout {
                array_stride: RECTANGLE_SIZE_IN_BYTES,
                // move to the next rectangle's bytes once per rectangle, not once per corner
                step_mode: (wgpu::VertexStepMode::Instance),
                // shader location => format, in the order of SentRectangle
                attributes: &wgpu::vertex_attr_array![
                    1 => Float32x4, // position and size
                    0 => Float32x4, // color
                    2 => Float32x4, // top radii
                    4 => Float32x4, // bottom radii
                    3 => Float32,   // corner power
                    5 => Float32,   // border thickness
                    6 => Float32x4, // border color
                ],
            })],
        },
        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some("color"),
            compilation_options: Default::default(),
            targets: &[Some(ColorTargetState {
                // mix see-through pixels with what is already behind them
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                ..ColorTargetState::from(format)
            })],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}
