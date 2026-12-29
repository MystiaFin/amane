use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BufferUsages, Device, LoadOp, Operations, Queue, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, StoreOp, TextureFormat, TextureView,
};

use super::rectangle::{Rectangle, rectangle_pipeline, rectangles_to_bytes, to_bytes};

pub struct Gpu {
    device: Device,
    queue: Queue,

    rectangle_pipeline: RenderPipeline,
}

impl Gpu {
    // runs once, and prepares what every frame reuses
    // every window shares one device, so it's handed in instead of made here
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let rectangle_pipeline = rectangle_pipeline(&device, format);

        Self {
            device,
            queue,

            rectangle_pipeline,
        }
    }

    // runs every frame, and draws the rectangles onto the target
    pub fn paint(&self, target: &TextureView) {
        // later ones cover earlier ones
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
                color: [0.0, 0.0, 1.0, 1.0], // blue
                ..Default::default()
            },
        ];

        let rectangle_count = rectangles.len() as u32;

        let rectangles_in_bytes = rectangles_to_bytes(&rectangles);

        let rectangle_buffer = self.device.create_buffer_init(&BufferInitDescriptor {
            label: Some("rectangle buffer"),
            contents: &rectangles_in_bytes,
            usage: BufferUsages::VERTEX,
        });

        let canvas_width = target.texture().width() as f32;
        let canvas_height = target.texture().height() as f32;

        let canvas_size_in_bytes = to_bytes(&[canvas_width, canvas_height]);

        let canvas_buffer = self.device.create_buffer_init(&BufferInitDescriptor {
            label: Some("canvas buffer"),
            contents: &canvas_size_in_bytes,
            usage: BufferUsages::UNIFORM,
        });

        // connect the window's size to canvas_size in the shader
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

        // only a list of steps, nothing is drawn until submit
        let mut encoder = self.device.create_command_encoder(&Default::default());

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(attachment)],
            ..Default::default()
        });

        pass.set_pipeline(&self.rectangle_pipeline);
        pass.set_vertex_buffer(0, rectangle_buffer.slice(..));
        pass.set_bind_group(0, &canvas_bind_group, &[]);

        // 6 corners make one rectangle. vec size grows dynamically based on item counts
        pass.draw(0..6, 0..rectangle_count);

        // the pass has to end before the encoder can be finished
        drop(pass);

        self.queue.submit([encoder.finish()]);
    }
}
