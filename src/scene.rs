//! The page as one window draws it.

use crate::bloom::{self, Bloom};
use crate::canvas::{Canvas, PAGE, Shape};
use crate::equations::EQUATIONS;
use crate::glyphs::{Atlas, Face};
use crate::gpu::Gpu;
use crate::math::{Math, Tone, up};
use crate::options::Options;
use crate::show::Show;

/// The time between frames, in seconds.
pub const STEP: f32 = 1.0 / 60.0;
/// How long an equation takes to fade in.
const FADE_IN: f32 = 1.0;
/// How long the picture takes to fade once its time is up.
const FADE_OUT: f32 = 20.0;
/// The most shapes in one frame.
const MOST: usize = 32768;
/// The color behind everything.
const NIGHT: [f32; 3] = [0.008, 0.012, 0.030];

/// 1 while the picture shows, falling to 0 once it has had `dark_after` seconds, so that nothing
/// burns into the display. None means that it never goes dark.
pub fn brightness(seconds: f32, dark_after: Option<f32>) -> f32 {
    dark_after.map_or(1.0, |end| ((end - seconds) / FADE_OUT).clamp(0.0, 1.0))
}

pub struct Scene {
    pipeline: wgpu::RenderPipeline,
    /// The same, drawing straight on the window, past the glow.
    bare: wgpu::RenderPipeline,
    view: wgpu::Buffer,
    shapes: wgpu::Buffer,
    group: wgpu::BindGroup,
    face: Face,
    atlas: Atlas,
    bloom: Bloom,
    show: Show,
    time: f32,
    captions: bool,
    /// How fast the pictures move; 1 is as designed.
    pace: f32,
    /// The turn and window size the letters in the atlas were drawn for.
    lettered: Option<(u32, (u32, u32))>,
}

impl Scene {
    pub fn new(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        seed: u64,
        options: &Options,
    ) -> Result<Self, String> {
        let device = &gpu.device;
        let atlas = Atlas::new(gpu);
        let shader = device.create_shader_module(wgpu::include_wgsl!("glow.wgsl"));
        // The brighter of old and new is kept, so that strokes join without bright knots.
        let brightest = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Max,
        };
        let layout_of = |kind, binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: kind,
            count: None,
        };
        let buffer_of = |ty| wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        // Both pipelines share one layout, and so one bind group.
        let bindings = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                layout_of(buffer_of(wgpu::BufferBindingType::Uniform), 0),
                layout_of(
                    buffer_of(wgpu::BufferBindingType::Storage { read_only: true }),
                    1,
                ),
                layout_of(
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    2,
                ),
                layout_of(
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    3,
                ),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bindings)],
            immediate_size: 0,
        });
        let pipeline_for = |target| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("glow"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: target,
                        blend: Some(wgpu::BlendState {
                            color: brightest,
                            alpha: brightest,
                        }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let buffer = |size: usize, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: size as u64,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let view = buffer(size_of::<[f32; 4]>(), wgpu::BufferUsages::UNIFORM);
        let shapes = buffer(MOST * size_of::<Shape>(), wgpu::BufferUsages::STORAGE);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bindings,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: view.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: shapes.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&atlas.view),
                },
            ],
        });
        Ok(Self {
            pipeline: pipeline_for(bloom::LIGHT),
            bare: pipeline_for(format),
            view,
            shapes,
            group,
            face: Face::load()?,
            atlas,
            bloom: Bloom::new(gpu, format),
            show: Show::new(EQUATIONS.len(), options.seconds as f32, seed),
            time: 0.0,
            captions: options.captions,
            pace: options.pace(),
            lettered: None,
        })
    }

    /// Moves on to `time` seconds from the start.
    pub fn advance(&mut self, time: f32) {
        self.time = time;
    }

    /// Puts a certain equation up, to look at it.
    pub fn force(&mut self, equation: usize) {
        self.show.force(equation);
    }

    /// Draws things as they are, on a target of `shown` pixels, at no more than `brightness`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        shown: (u32, u32),
        brightness: f32,
    ) {
        let moment = self.show.at(self.time);
        // Room is made for each new page's letters.
        if self.lettered != Some((moment.turn, shown)) {
            self.atlas.clear();
            self.lettered = Some((moment.turn, shown));
        }
        let equation = &EQUATIONS[moment.equation];
        let mut canvas = Canvas::new(gpu, &self.face, &mut self.atlas, shown, moment.shift);
        // How many of the shapes glow; the rest are the explanation.
        let mut glowing = 0;
        // Nothing is drawn in the pause after a page has gone.
        if moment.leaving < 1.0 && brightness > 0.0 {
            let age = moment.age;
            let middle = PAGE[0] / 2.0;
            // The whole page fades in, holds still and fades out.
            canvas.shows = (age / FADE_IN).min(1.0) * (1.0 - moment.leaving);
            canvas.math(&(equation.formula)(), [middle, 135.0], equation.size, 1.0);
            canvas.mono = true;
            (equation.picture)(&mut canvas, age * self.pace);
            glowing = canvas.shapes.len();
            canvas.plain = true;
            if self.captions {
                let title: Math = up(equation.title, Tone::Ink);
                canvas.math(&title, [middle, 838.0], 30.0, 0.85);
                let caption = up(equation.caption, Tone::Ink);
                canvas.math(&caption, [middle, 876.0], 24.0, 0.65);
            }
        }
        let mut shapes = canvas.shapes;
        shapes.truncate(MOST);
        let glowing = glowing.min(shapes.len()) as u32;
        gpu.queue.write_buffer(
            &self.view,
            0,
            bytemuck::cast_slice(&[shown.0 as f32, shown.1 as f32, brightness, 0.0]),
        );
        if !shapes.is_empty() {
            gpu.queue
                .write_buffer(&self.shapes, 0, bytemuck::cast_slice(&shapes));
        }
        let page = self.bloom.page(gpu, shown);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = bloom::pass(&mut encoder, &page, false);
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            if !shapes.is_empty() {
                pass.draw(0..6, 0..glowing);
            }
        }
        let night = NIGHT.map(|c| c * brightness);
        self.bloom.finish(gpu, &mut encoder, target, night);
        if glowing < shapes.len() as u32 {
            let mut pass = bloom::pass(&mut encoder, target, true);
            pass.set_pipeline(&self.bare);
            pass.set_bind_group(0, &self.group, &[]);
            pass.draw(0..6, glowing..shapes.len() as u32);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_dark_only_when_asked() {
        assert_eq!(brightness(0.0, Some(900.0)), 1.0);
        assert_eq!(brightness(890.0, Some(900.0)), 0.5);
        assert_eq!(brightness(1000.0, Some(900.0)), 0.0);
        assert_eq!(brightness(1e6, None), 1.0);
    }
}
