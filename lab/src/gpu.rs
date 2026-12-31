use wgpu::{
    Buffer, BufferDescriptor, BufferUsages, Device, LoadOp, Operations, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline, StoreOp, TextureFormat,
    TextureView,
};

use super::rectangle::{
    RECTANGLE_SIZE_IN_BYTES, Rectangle, rectangle_pipeline, rectangles_to_bytes, to_bytes,
};

fn empty_buffer(device: &Device, label: &str, size: u64, usage: BufferUsages) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some(label),
        mapped_at_creation: false,
        size,
        usage,
    })
}

// a buffer can't grow, so a bigger one takes its place when the bytes don't fit
fn fill_buffer(device: &Device, queue: &Queue, buffer: &mut Buffer, label: &str, bytes: &[u8]) {
    let size = bytes.len() as u64;

    if buffer.size() < size {
        *buffer = empty_buffer(device, label, size, buffer.usage());
    }

    queue.write_buffer(buffer, 0, bytes);
}

pub struct Gpu {
    device: Device,
    queue: Queue,

    rectangle_pipeline: RenderPipeline,
    rectangle_buffer: Buffer,
    canvas_buffer: Buffer,
}

impl Gpu {
    // runs once, and prepares what every frame reuses
    // every window shares one device, so it's handed in instead of made here
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let rectangle_pipeline = rectangle_pipeline(&device, format);

        let rectangle_buffer = empty_buffer(
            &device,
            "rectangle_buffer",
            RECTANGLE_SIZE_IN_BYTES,
            BufferUsages::VERTEX | BufferUsages::COPY_DST,
        );

        // the window's width and height
        let canvas_buffer = empty_buffer(
            &device,
            "canvas_buffer",
            size_of::<[f32; 2]>() as u64,
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );

        Self {
            device,
            queue,

            rectangle_pipeline,
            rectangle_buffer,
            canvas_buffer,
        }
    }

    // runs every frame, and draws the rectangles onto the target
    pub fn paint(&mut self, target: &TextureView, rectangles: &[Rectangle]) {
        let rectangle_count = rectangles.len() as u32;

        let rectangles_in_bytes = rectangles_to_bytes(rectangles);

        fill_buffer(
            &self.device,
            &self.queue,
            &mut self.rectangle_buffer,
            "rectangle_buffer",
            &rectangles_in_bytes,
        );

        let canvas_width = target.texture().width() as f32;
        let canvas_height = target.texture().height() as f32;

        let canvas_size_in_bytes = to_bytes(&[canvas_width, canvas_height]);

        fill_buffer(
            &self.device,
            &self.queue,
            &mut self.canvas_buffer,
            "canvas_buffer",
            &canvas_size_in_bytes,
        );

        // connect the window's size to canvas_size in the shader
        let canvas_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("canvas bind group"),
            layout: &self.rectangle_pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: self.canvas_buffer.as_entire_binding(),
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
        pass.set_vertex_buffer(0, self.rectangle_buffer.slice(..));
        pass.set_bind_group(0, &canvas_bind_group, &[]);

        // 6 corners make one rectangle. vec size grows dynamically based on item counts
        pass.draw(0..6, 0..rectangle_count);

        // the pass has to end before the encoder can be finished
        drop(pass);

        self.queue.submit([encoder.finish()]);
    }
}
