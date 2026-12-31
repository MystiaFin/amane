use wgpu::{
    ColorTargetState, Device, FragmentState, RenderPipeline, RenderPipelineDescriptor,
    TextureFormat, VertexAttribute, VertexBufferLayout, VertexState,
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
}

// 17 numbers: position and size, color, radii, corner power
pub const RECTANGLE_SIZE_IN_BYTES: u64 = size_of::<[f32; 17]>() as u64;

// turns every rectangle into bytes, one after another, in the order above
pub fn rectangles_to_bytes(rectangles: &[Rectangle]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for rectangle in rectangles {
        let position_and_size_in_bytes =
            to_bytes(&[rectangle.x, rectangle.y, rectangle.width, rectangle.height]);
        let color_in_bytes = to_bytes(&rectangle.color);
        let radii_in_bytes = to_bytes(rectangle.radii.as_flattened());
        let corner_power_in_bytes = to_bytes(&[rectangle.corner.power()]);

        values_in_bytes.extend_from_slice(&position_and_size_in_bytes);
        values_in_bytes.extend_from_slice(&color_in_bytes);
        values_in_bytes.extend_from_slice(&radii_in_bytes);
        values_in_bytes.extend_from_slice(&corner_power_in_bytes);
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
                attributes: &[
                    VertexAttribute {
                        format: wgpu::VertexFormat::Float32x4,
                        offset: 0,
                        shader_location: 1,
                    },
                    VertexAttribute {
                        format: wgpu::VertexFormat::Float32,
                        offset: 64,
                        shader_location: 3,
                    },
                    VertexAttribute {
                        format: wgpu::VertexFormat::Float32x4,
                        offset: 16,
                        shader_location: 0,
                    },
                    VertexAttribute {
                        format: wgpu::VertexFormat::Float32x4,
                        offset: 32,
                        shader_location: 2,
                    },
                    VertexAttribute {
                        format: wgpu::VertexFormat::Float32x4,
                        offset: 48,
                        shader_location: 4,
                    },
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
