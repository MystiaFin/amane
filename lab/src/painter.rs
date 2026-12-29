use wgpu::{
    Buffer, BufferUsages, ColorTargetState, Device, FragmentState, LoadOp, Operations, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor,
    StoreOp, TextureFormat, TextureView, VertexAttribute, VertexBufferLayout, VertexState,
};

use wgpu::util::{BufferInitDescriptor, DeviceExt};

// draws a window's commands with wgpu
pub struct Painter {
    device: Device,
    queue: Queue,

    boxes: RenderPipeline,
    color_buffer: Buffer,
    corner_count: u32,
}

fn to_bytes(values: &[f32]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for value in values {
        let bytes = value.to_ne_bytes();

        values_in_bytes.extend_from_slice(&bytes);
    }

    values_in_bytes
}

struct Rectangle {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// the 6 corners of a box, as 2 triangles. `x` and `y` are its bottom left corner
fn box_corners(x: f32, y: f32, width: f32, height: f32) -> Vec<[f32; 2]> {
    let first_triangle: [[f32; 2]; 3] = [
        [x, y],          // bottom left
        [x + width, y],  // bottom right
        [x, y + height], // top left
    ];

    let second_triangle: [[f32; 2]; 3] = [
        [x, y + height],         // top left
        [x + width, y],          // bottom right
        [x + width, y + height], // top right
    ];

    let mut corners: Vec<[f32; 2]> = Vec::new();

    corners.extend_from_slice(&first_triangle);
    corners.extend_from_slice(&second_triangle);

    corners
}

fn rectangles_to_bytes(rectangles: &[Rectangle]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    let color: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

    let color_in_bytes = to_bytes(&color);

    for rectangle in rectangles {
        let corners: Vec<[f32; 2]> =
            box_corners(rectangle.x, rectangle.y, rectangle.width, rectangle.height);

        for corner in corners {
            let corner_in_bytes = to_bytes(&corner);

            values_in_bytes.extend_from_slice(&corner_in_bytes);
            values_in_bytes.extend_from_slice(&color_in_bytes);
        }
    }

    values_in_bytes
}

impl Painter {
    // every window shares one device, so it's handed in instead of made here
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let rectangles = [
            Rectangle {
                x: -0.5,
                y: -0.5,
                width: 0.5,
                height: 0.5,
            },
            Rectangle {
                x: 0.2,
                y: -0.5,
                width: 0.5,
                height: 0.5,
            },
            Rectangle {
                x: 0.5,
                y: -0.5,
                width: 0.5,
                height: 0.5,
            },
        ];

        let corner_count = rectangles.len() as u32 * 6;

        // the shader reads each corner's x and y, then its color, then the next corner
        let corner_and_color_in_bytes = rectangles_to_bytes(&rectangles);

        let color_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("colors"),
            contents: &corner_and_color_in_bytes,
            usage: BufferUsages::VERTEX,
        });

        let shader = device.create_shader_module(wgpu::include_wgsl!("painter/boxes.wgsl"));

        // the shader and its settings, built once so every frame can reuse it
        let boxes = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("boxes"),
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: Some("place"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: (24),
                    step_mode: (wgpu::VertexStepMode::Vertex),
                    // vertex coords
                    attributes: &[
                        VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 1,
                        },
                        VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 8,
                            shader_location: 0,
                        },
                    ],
                })],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("color"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState::from(format))],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        Self {
            device,
            queue,

            boxes,
            color_buffer,
            corner_count,
        }
    }

    // the target is the window's next picture
    pub fn paint(&self, target: &TextureView) {
        let attachment = RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(wgpu::Color::RED),
                store: StoreOp::Store,
            },
        };

        let mut encoder = self.device.create_command_encoder(&Default::default());

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(attachment)],
            ..Default::default()
        });

        pass.set_pipeline(&self.boxes);
        pass.set_vertex_buffer(0, self.color_buffer.slice(..));

        // 6 corners make one box
        pass.draw(0..self.corner_count, 0..1);

        // the pass has to end before the encoder can be finished
        drop(pass);

        self.queue.submit([encoder.finish()]);
    }
}
