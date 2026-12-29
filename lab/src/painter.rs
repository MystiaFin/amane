use wgpu::{
    Buffer, BufferUsages, ColorTargetState, Device, FragmentState, LoadOp, Operations, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor,
    StoreOp, TextureFormat, TextureView, VertexAttribute, VertexBufferLayout, VertexState,
};

use wgpu::util::{BufferInitDescriptor, DeviceExt};

pub struct Painter {
    device: Device,
    queue: Queue,

    boxes: RenderPipeline,
    box_buffer: Buffer,
    box_count: u32,
}

fn to_bytes(values: &[f32]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for value in values {
        let bytes = value.to_ne_bytes();

        values_in_bytes.extend_from_slice(&bytes);
    }

    values_in_bytes
}

#[derive(Default)]
struct Rectangle {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    color: [f32; 4],
}

fn rectangles_to_bytes(rectangles: &[Rectangle]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for rectangle in rectangles {
        let position_and_size_in_bytes =
            to_bytes(&[rectangle.x, rectangle.y, rectangle.width, rectangle.height]);
        let color_in_bytes = to_bytes(&rectangle.color);
        let radius_in_bytes = to_bytes(&[rectangle.radius]);


        values_in_bytes.extend_from_slice(&position_and_size_in_bytes);
        values_in_bytes.extend_from_slice(&color_in_bytes);
        values_in_bytes.extend_from_slice(&radius_in_bytes);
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
                color: [0.0, 1.0, 0.0, 1.0], // green
                radius: 0.2,
            },
            Rectangle {
                x: 0.2,
                y: -0.5,
                width: 0.5,
                height: 0.5,
                color: [0.0, 0.0, 1.0, 1.0],
                ..Default::default()
            },
        ];

        let box_count = rectangles.len() as u32;

        // the shader reads each box's position and size, then its color, then the next box
        let rectangles_in_bytes = rectangles_to_bytes(&rectangles);

        let box_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("box buffer"),
            contents: &rectangles_in_bytes,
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
                    array_stride: size_of::<Rectangle>() as u64,
                    step_mode: (wgpu::VertexStepMode::Instance),
                    attributes: &[
                        VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 0,
                            shader_location: 1,
                        },
                        VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 16,
                            shader_location: 0,
                        },
                        VertexAttribute {
                            format: wgpu::VertexFormat::Float32,
                            offset: 32,
                            shader_location: 2,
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
            box_buffer,
            box_count,
        }
    }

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
        pass.set_vertex_buffer(0, self.box_buffer.slice(..));

        // 6 corners make one box
        pass.draw(0..6, 0..self.box_count);

        // the pass has to end before the encoder can be finished
        drop(pass);

        self.queue.submit([encoder.finish()]);
    }
}
