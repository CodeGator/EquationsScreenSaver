//! The glow. The page is drawn off screen, shrunk and spread step by step into a soft light, and
//! the two are laid over the night.

use crate::gpu::Gpu;

/// What the page and its glow are drawn in, fine enough that faint light does not band.
pub const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// How many times the glow is halved. Each step reaches twice as far.
const STEPS: usize = 6;

/// The off-screen pictures for one window size.
struct Pictures {
    size: (u32, u32),
    page: wgpu::TextureView,
    /// Each half the size of the one before, the first half the page.
    steps: Vec<wgpu::TextureView>,
    /// Draws the first step from the page, and each later one from the one before.
    down: Vec<wgpu::BindGroup>,
    /// Adds each step after the first to the one before.
    up: Vec<wgpu::BindGroup>,
    last: wgpu::BindGroup,
}

pub struct Bloom {
    shrink: wgpu::RenderPipeline,
    spread: wgpu::RenderPipeline,
    finish: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    night: wgpu::Buffer,
    pictures: Option<Pictures>,
}

fn pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    fragment: &str,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("bloom"),
            layout: None,
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fragment),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
}

/// A pass over the whole of `target`, keeping what is there only if `keep`.
pub fn pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    keep: bool,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: if keep {
                    wgpu::LoadOp::Load
                } else {
                    wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                },
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

impl Bloom {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let bloom = gpu
            .device
            .create_shader_module(wgpu::include_wgsl!("bloom.wgsl"));
        let finish = gpu
            .device
            .create_shader_module(wgpu::include_wgsl!("finish.wgsl"));
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let add = wgpu::BlendState {
            color: add,
            alpha: add,
        };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let night = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: size_of::<[f32; 4]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            shrink: pipeline(gpu, &bloom, "shrink", LIGHT, None),
            spread: pipeline(gpu, &bloom, "spread", LIGHT, Some(add)),
            finish: pipeline(gpu, &finish, "fs", format, None),
            sampler,
            night,
            pictures: None,
        }
    }

    fn pictures(&self, gpu: &Gpu, size: (u32, u32)) -> Pictures {
        let picture = |halvings: usize| {
            gpu.device
                .create_texture(&wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d {
                        width: (size.0 >> halvings).max(1),
                        height: (size.1 >> halvings).max(1),
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: LIGHT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&Default::default())
        };
        let page = picture(0);
        let steps: Vec<wgpu::TextureView> = (1..=STEPS).map(picture).collect();
        let from = |pipeline: &wgpu::RenderPipeline, view: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                ],
            })
        };
        let down = std::iter::once(&page)
            .chain(&steps[..STEPS - 1])
            .map(|view| from(&self.shrink, view))
            .collect();
        let up = steps[1..]
            .iter()
            .map(|view| from(&self.spread, view))
            .collect();
        let last = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.finish.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&page),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&steps[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.night.as_entire_binding(),
                },
            ],
        });
        Pictures {
            size,
            page,
            steps,
            down,
            up,
            last,
        }
    }

    /// Where to draw the page for a window of `size`.
    pub fn page(&mut self, gpu: &Gpu, size: (u32, u32)) -> wgpu::TextureView {
        if self.pictures.as_ref().is_none_or(|p| p.size != size) {
            self.pictures = Some(self.pictures(gpu, size));
        }
        self.pictures
            .as_ref()
            .map(|p| p.page.clone())
            .expect("the pictures were just made")
    }

    /// Once the page is drawn, lays it and its glow over `night` on `target`.
    pub fn finish(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        night: [f32; 3],
    ) {
        let Some(pictures) = &self.pictures else {
            return;
        };
        let [r, g, b] = night;
        gpu.queue
            .write_buffer(&self.night, 0, bytemuck::cast_slice(&[r, g, b, 0.0]));
        let mut draw = |view: &wgpu::TextureView, keep, pipeline, group| {
            let mut pass = pass(encoder, view, keep);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        };
        for (step, group) in pictures.steps.iter().zip(&pictures.down) {
            draw(step, false, &self.shrink, group);
        }
        for (step, group) in pictures.steps.iter().zip(&pictures.up).rev() {
            draw(step, true, &self.spread, group);
        }
        draw(target, false, &self.finish, &pictures.last);
    }
}
