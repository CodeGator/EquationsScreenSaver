//! Letters from Cambria Math, which comes with Windows, drawn into one texture as they are asked
//! for: the sharp shape in one channel and a soft halo of it in the other.

use crate::gpu::Gpu;
use crate::math::{Extent, Measure};
use fontdue::{Font, FontSettings};
use std::collections::HashMap;

const SIDE: usize = 2048;
/// The largest letter drawn, in pixels; anything bigger is stretched.
const LARGEST: f32 = 320.0;

pub struct Face(Font);

impl Face {
    pub fn load() -> Result<Self, String> {
        let windows = std::env::var_os("WINDIR").ok_or("WINDIR is not set")?;
        let path = std::path::Path::new(&windows)
            .join("Fonts")
            .join("cambria.ttc");
        let bytes =
            std::fs::read(path).map_err(|e| format!("Cambria Math could not be read: {e}"))?;
        // The file holds Cambria and, after it, Cambria Math.
        let settings = FontSettings {
            collection_index: 1,
            scale: 160.0,
            ..Default::default()
        };
        Font::from_bytes(bytes, settings)
            .map(Self)
            .map_err(str::to_string)
    }
}

impl Measure for Face {
    fn measure(&self, letter: char, size: f32) -> Extent {
        let m = self.0.metrics(letter, size);
        Extent {
            advance: m.advance_width,
            above: (m.height as i32 + m.ymin) as f32,
            below: -m.ymin as f32,
        }
    }
}

/// One letter in the texture, halo and all.
#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
    /// From the baseline's start to the top left corner, and the size, in pixels of `px`.
    pub offset: [f32; 2],
    pub size: [f32; 2],
    /// The size the letter was drawn at.
    pub px: f32,
}

pub struct Atlas {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    known: HashMap<(char, u32), Option<Glyph>>,
    /// Where the next letter goes, and the height of its shelf.
    pen: (usize, usize),
    shelf: usize,
}

impl Atlas {
    pub fn new(gpu: &Gpu) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("letters"),
            size: wgpu::Extent3d {
                width: SIDE as u32,
                height: SIDE as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            known: HashMap::new(),
            pen: (0, 0),
            shelf: 0,
        }
    }

    /// Forgets every letter, to make room for others.
    pub fn clear(&mut self) {
        self.known.clear();
        self.pen = (0, 0);
        self.shelf = 0;
    }

    /// The letter at about `px` pixels, or None if it has no shape or there is no room.
    pub fn glyph(&mut self, gpu: &Gpu, face: &Face, letter: char, px: f32) -> Option<Glyph> {
        let px = px.clamp(6.0, LARGEST).round() as u32;
        if let Some(&known) = self.known.get(&(letter, px)) {
            return known;
        }
        let glyph = self.draw(gpu, face, letter, px as f32);
        self.known.insert((letter, px), glyph);
        glyph
    }

    fn draw(&mut self, gpu: &Gpu, face: &Face, letter: char, px: f32) -> Option<Glyph> {
        let (m, coverage) = face.0.rasterize(letter, px);
        if m.width == 0 || m.height == 0 {
            return None;
        }
        let pad = (px * 0.3).ceil().max(4.0) as usize;
        let (width, height) = (m.width + 2 * pad, m.height + 2 * pad);
        if self.pen.0 + width > SIDE {
            self.pen = (0, self.pen.1 + self.shelf);
            self.shelf = 0;
        }
        if width > SIDE || self.pen.1 + height > SIDE {
            return None;
        }
        let mut sharp = vec![0.0; width * height];
        for y in 0..m.height {
            for x in 0..m.width {
                sharp[(y + pad) * width + x + pad] = f32::from(coverage[y * m.width + x]) / 255.0;
            }
        }
        let mut soft = sharp.clone();
        let radius = (pad / 3).max(1);
        for _ in 0..3 {
            soft = blur(&soft, width, height, radius, 1, width);
            soft = blur(&soft, height, width, radius, width, 1);
        }
        let bytes: Vec<u8> = sharp
            .iter()
            .zip(&soft)
            .flat_map(|(&a, &b)| [(a * 255.0) as u8, ((b * 1.8).min(1.0) * 255.0) as u8])
            .collect();
        let (left, top) = self.pen;
        let mut destination = self.texture.as_image_copy();
        destination.origin = wgpu::Origin3d {
            x: left as u32,
            y: top as u32,
            z: 0,
        };
        gpu.queue.write_texture(
            destination,
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width as u32 * 2),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: width as u32,
                height: height as u32,
                depth_or_array_layers: 1,
            },
        );
        self.pen.0 += width;
        self.shelf = self.shelf.max(height);
        let side = SIDE as f32;
        Some(Glyph {
            uv0: [left as f32 / side, top as f32 / side],
            uv1: [(left + width) as f32 / side, (top + height) as f32 / side],
            offset: [
                m.xmin as f32 - pad as f32,
                -(m.height as i32 + m.ymin) as f32 - pad as f32,
            ],
            size: [width as f32, height as f32],
            px,
        })
    }
}

/// A box blur along one direction: `count` lines of `length` pixels, `step` apart within a line
/// and `stride` from one line to the next.
fn blur(
    from: &[f32],
    length: usize,
    count: usize,
    radius: usize,
    step: usize,
    stride: usize,
) -> Vec<f32> {
    let mut to = vec![0.0; from.len()];
    let share = 1.0 / (2 * radius + 1) as f32;
    for line in 0..count {
        let at = |i: usize| line * stride + i * step;
        let mut sum: f32 = (0..=radius.min(length - 1)).map(|i| from[at(i)]).sum();
        for i in 0..length {
            to[at(i)] = sum * share;
            if i + radius + 1 < length {
                sum += from[at(i + radius + 1)];
            }
            if i >= radius {
                sum -= from[at(i - radius)];
            }
        }
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blur_spreads_without_adding() {
        let mut row = vec![0.0; 9];
        row[4] = 1.0;
        let soft = blur(&row, 9, 1, 2, 1, 9);
        assert!((soft.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!(soft[2] > 0.0 && soft[1] == 0.0);
    }

    #[test]
    fn the_font_has_the_letters_the_equations_need() {
        let face = Face::load().unwrap();
        for letter in [
            '𝑎', '𝜃', '𝜋', '𝜓', '𝜇', '𝜎', '𝜑', '∑', '∞', '∫', '∂', 'ℏ', 'ℓ', 'Δ', '→', '≈', '=',
            '−',
        ] {
            assert!(face.0.lookup_glyph_index(letter) != 0, "{letter}");
        }
    }
}
