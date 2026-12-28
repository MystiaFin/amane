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
}

fn to_bytes(values: &[f32]) -> Vec<u8> {
    let mut values_in_bytes: Vec<u8> = Vec::new();

    for value in values {
        let bytes = value.to_ne_bytes();

        values_in_bytes.extend_from_slice(&bytes);
    }

    values_in_bytes
}

impl Painter {
    // every window shares one device, so it's handed in instead of made here
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let corners: [[f32; 2]; 6] = [
            [-0.5, -0.5],
            [0.5, -0.5],
            [-0.5, 0.5],
            [-0.5, 0.5],
            [0.5, -0.5],
            [0.5, 0.5],
        ];

        let color: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

        let color_in_bytes = to_bytes(&color);

        // the shader reads each corner's x and y, then its color, then the next corner
        let mut corner_and_color_in_bytes: Vec<u8> = Vec::new();

        for corner in corners {
            let corner_in_bytes = to_bytes(&corner);

            corner_and_color_in_bytes.extend_from_slice(&corner_in_bytes);
            corner_and_color_in_bytes.extend_from_slice(&color_in_bytes);
        }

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
        pass.draw(0..6, 0..1);

        // the pass has to end before the encoder can be finished
        drop(pass);

        self.queue.submit([encoder.finish()]);
    }
}
