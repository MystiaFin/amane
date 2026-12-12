use std::collections::HashMap;

use vello::wgpu::{
    AddressMode, BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, BlendState,
    BufferBindingType, ColorTargetState, ColorWrites, Device, FilterMode, FragmentState,
    MipmapFilterMode, PipelineLayoutDescriptor, Queue, RenderPipelineDescriptor, Sampler,
    SamplerBindingType, SamplerDescriptor, ShaderStages, Texture, TextureFormat, TextureSampleType,
    TextureViewDimension, VertexState, include_wgsl,
};

use crate::graphics::gpu::atlas::Atlas;
use crate::graphics::gpu::{picture, texture};
use crate::graphics::image::Bitmap;
type Vec4f32 = [f32; 4];
use super::Quads;
struct Quad {
    // where it is on the canvas, in pixels: x, y, width, height
    rect: Vec4f32,

    // it only shows inside this rounded rectangle, and inside inner_clip too
    clip: Vec4f32,

    // not premultiplied, 0 to 1
    color: Vec4f32,

    // border thickness (0 fills it), two unused, and the kind:
    // 0 a shape, 1 a letter, 2 an image
    shape: Vec4f32,

    // where it reads from, left, top, right, bottom: a letter's texels in the atlas,
    // or the part of the image, from 0 to 1
    source: Vec4f32,

    inner_clip: Vec4f32,

    // corner radii of the quad, its clip and its inner clip, clockwise from the top left
    radius: Vec4f32,
    clip_radius: Vec4f32,
    inner_radius: Vec4f32,
}
impl Quads {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        let storage_buffers_ok = device.limits().max_storage_buffers_per_shader_stage > 0;

        let inputs = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[quads_entry(), canvas_entry(), texture_entry(2, false)],
        });
        let inputs_without_storage_buffers =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: None,
                entries: &[canvas_entry(), texture_entry(2, false)],
            });

        let picture_inputs = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[texture_entry(0, true), sampler_entry()],
        });

        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&inputs), Some(&picture_inputs)],
            immediate_size: 0,
        });
        let layout_without_storage_buffers =
            device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&inputs_without_storage_buffers), Some(&picture_inputs)],
                immediate_size: 0,
            });
        let module = device.create_shader_module(include_wgsl!("../quads.wgsl"));
        let module_no_storage =
            device.create_shader_module(include_wgsl!("../quads_no_storage.wgsl"));

        // the canvas holds premultiplied colors, so the quads land on it the same way
        let mut pipeline = |blend| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: Some(&layout_without_storage_buffers),
                vertex: VertexState {
                    module: &module_no_storage,
                    entry_point: Some("vertex"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Quad>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 0,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4]>() as wgpu::BufferAddress,
                                shader_location: 1,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4 * 2]>() as wgpu::BufferAddress,
                                shader_location: 2,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4 * 3]>() as wgpu::BufferAddress,
                                shader_location: 3,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4 * 4]>() as wgpu::BufferAddress,
                                shader_location: 4,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4 * 5]>() as wgpu::BufferAddress,
                                shader_location: 5,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4 * 6]>() as wgpu::BufferAddress,
                                shader_location: 6,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4 * 7]>() as wgpu::BufferAddress,
                                shader_location: 7,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: std::mem::size_of::<[f32; 4 * 8]>() as wgpu::BufferAddress,
                                shader_location: 8,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                        ],
                    })],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &module,
                    entry_point: Some("fragment"),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format: TextureFormat::Rgba8Unorm,
                        blend: Some(blend),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        if storage_buffers_ok {
            pipeline = |blend| {
                device.create_render_pipeline(&RenderPipelineDescriptor {
                    label: None,
                    layout: Some(&layout),
                    vertex: VertexState {
                        module: &module,
                        entry_point: Some("vertex"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(FragmentState {
                        module: &module,
                        entry_point: Some("fragment"),
                        compilation_options: Default::default(),
                        targets: &[Some(ColorTargetState {
                            format: TextureFormat::Rgba8Unorm,
                            blend: Some(blend),
                            write_mask: ColorWrites::ALL,
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            };
        }

        let erase_pipeline = pipeline(super::super::cut::erase_blend());
        let pipeline = pipeline(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let erase_pipeline_no_storage_buffers =
            pipeline_no_storage_buffers(super::super::cut::erase_blend());
        let pipeline_no_storage_buffers =
            pipeline_no_storage_buffers(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        // smooth between pixels and between the prepared sizes
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            ..Default::default()
        });

        let empty = Bitmap::empty();
        let empty = picture::upload(device, queue, &empty);

        let blank = picture_group(device, &picture_inputs, &empty, &sampler);

        Self {
            pipeline,
            pipeline_no_storage_buffers,
            erase_pipeline,
            erase_pipeline_no_storage_buffers,
            inputs,
            picture_inputs,
            storage_buffers_ok,
            sampler,
            atlas: Atlas::new(device),
            pictures: HashMap::new(),
            blank,
            waiting: Vec::new(),
            runs: Vec::new(),
        }
    }
    pub fn using_storage_buffers(&self) -> bool {
        return self.storage_buffers_ok;
    }
}

pub fn picture_group(
    device: &Device,
    layout: &BindGroupLayout,
    texture: &Texture,
    sampler: &Sampler,
) -> BindGroup {
    let view = texture::view(texture);

    device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: BindingResource::TextureView(&view),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::Sampler(sampler),
            },
        ],
    })
}

fn quads_entry() -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding: 0,
        visibility: ShaderStages::VERTEX_FRAGMENT,
        ty: BindingType::Buffer {
            ty: BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn canvas_entry() -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding: 1,
        visibility: ShaderStages::VERTEX,
        ty: BindingType::Buffer {
            ty: BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn texture_entry(binding: u32, filterable: bool) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding,
        visibility: ShaderStages::FRAGMENT,
        ty: BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable },
            view_dimension: TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn sampler_entry() -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding: 1,
        visibility: ShaderStages::FRAGMENT,
        ty: BindingType::Sampler(SamplerBindingType::Filtering),
        count: None,
    }
}
