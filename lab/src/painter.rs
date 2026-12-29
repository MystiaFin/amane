use wgpu::{
    Buffer, BufferUsages, ColorTargetState, Device, FragmentState, LoadOp, Operations, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor,
    StoreOp, TextureFormat, TextureView, VertexAttribute, VertexBufferLayout, VertexState,
};

use wgpu::util::{BufferInitDescriptor, DeviceExt};

pub struct Painter {
    device: Device,
    queue: Queue,

    rectangle_pipeline: RenderPipeline,
    rectangle_buffer: Buffer,
    rectangle_count: u32,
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
    radii: [f32; 4], // top left, top right, bottom right, bottom left
    color: [f32; 4],
}

fn rectangles_to_bytes(rectangles: &[Rectangle]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for rectangle in rectangles {
        let position_and_size_in_bytes =
            to_bytes(&[rectangle.x, rectangle.y, rectangle.width, rectangle.height]);
        let color_in_bytes = to_bytes(&rectangle.color);
        let radii_in_bytes = to_bytes(&rectangle.radii);

        values_in_bytes.extend_from_slice(&position_and_size_in_bytes);
        values_in_bytes.extend_from_slice(&color_in_bytes);
        values_in_bytes.extend_from_slice(&radii_in_bytes);
    }

    values_in_bytes
}

impl Painter {
    // every window shares one device, so it's handed in instead of made here
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let rectangles = [
            Rectangle {
                x: 300.0,
                y: 500.0,
                width: 400.0,
                height: 500.0,
                color: [0.0, 1.0, 0.0, 1.0], // green
                radii: [60.0, 60.0, 0.0, 0.0],
            },
            Rectangle {
                x: 600.0,
                y: 600.0,
                width: 400.0,
                height: 350.0,
                color: [0.0, 0.0, 1.0, 1.0],
                ..Default::default()
            },
        ];

        let rectangle_count = rectangles.len() as u32;

        // the shader reads each rectangle's position and size, then its color, then the next rectangle
        let rectangles_in_bytes = rectangles_to_bytes(&rectangles);

        let rectangle_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("rectangle buffer"),
            contents: &rectangles_in_bytes,
            usage: BufferUsages::VERTEX,
        });

        let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/rectangle.wgsl"));

        // the shader and its settings, built once so every frame can reuse it
        let rectangle_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("rectangle pipeline"),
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
                            format: wgpu::VertexFormat::Float32x4,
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
                targets: &[Some(ColorTargetState {
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    ..ColorTargetState::from(format)
                })],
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

            rectangle_pipeline,
            rectangle_buffer,
            rectangle_count,
        }
    }

    pub fn paint(&self, target: &TextureView) {
        let canvas_width = target.texture().width() as f32;
        let canvas_height = target.texture().height() as f32;

        let canvas_size_in_bytes = to_bytes(&[canvas_width, canvas_height]);

        let canvas_buffer = self.device.create_buffer_init(&BufferInitDescriptor {
            label: Some("canvas buffer"),
            contents: &canvas_size_in_bytes,
            usage: BufferUsages::UNIFORM,
        });

        let canvas_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("canvas bind group"),
            layout: &self.rectangle_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: canvas_buffer.as_entire_binding(),
            }],
        });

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

        pass.set_pipeline(&self.rectangle_pipeline);
        pass.set_vertex_buffer(0, self.rectangle_buffer.slice(..));
        pass.set_bind_group(0, &canvas_bind_group, &[]);

        // 6 corners make one rectangle
        pass.draw(0..6, 0..self.rectangle_count);

        // the pass has to end before the encoder can be finished
        drop(pass);

        self.queue.submit([encoder.finish()]);
    }
}
