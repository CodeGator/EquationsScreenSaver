//! What the equations and diagrams are drawn with: lines, fills and lettering on a page of
//! 1600 by 900, fitted to whatever screen there is.

use crate::glyphs::{Atlas, Face};
use crate::gpu::Gpu;
use crate::math::{Item, Math, Set, Tone, layout};
use bytemuck::{Pod, Zeroable};

pub const PAGE: [f32; 2] = [1600.0, 900.0];

/// The kinds of shape the shader knows.
pub const LINE: f32 = 0.0;
pub const LETTER: f32 = 1.0;
pub const FILL: f32 = 2.0;
pub const FRACTAL: f32 = 3.0;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Shape {
    /// The ends of a line, in the first two; else the corners, clockwise from the top left. In
    /// pixels.
    pub points: [[f32; 2]; 4],
    pub uv: [[f32; 2]; 2],
    pub colour: [f32; 4],
    /// Kind, then for a line half its width and how far its glow reaches.
    pub params: [f32; 4],
}

pub struct Canvas<'a> {
    gpu: &'a Gpu,
    face: &'a Face,
    atlas: &'a mut Atlas,
    pub shapes: Vec<Shape>,
    /// Pixels to a unit of the page, and where the page's corner is.
    scale: f32,
    corner: [f32; 2],
    /// How much of the page shows, for fading it in and out.
    pub shows: f32,
    /// Whether lettering is drawn bare, with no halo of its own.
    pub plain: bool,
    /// Whether every tone but the faint one is drawn as plain ink, so that only the formula has color.
    pub mono: bool,
}

impl<'a> Canvas<'a> {
    /// A page fitted into `shown` pixels, moved by `shift` units so that nothing sits still for
    /// long.
    pub fn new(
        gpu: &'a Gpu,
        face: &'a Face,
        atlas: &'a mut Atlas,
        shown: (u32, u32),
        shift: [f32; 2],
    ) -> Self {
        let (width, height) = (shown.0 as f32, shown.1 as f32);
        let scale = (width / PAGE[0]).min(height / PAGE[1]) * 0.96;
        let corner = [
            (width - PAGE[0] * scale) / 2.0 + shift[0] * scale,
            (height - PAGE[1] * scale) / 2.0 + shift[1] * scale,
        ];
        Self {
            gpu,
            face,
            atlas,
            shapes: Vec::new(),
            scale,
            corner,
            shows: 1.0,
            plain: false,
            mono: false,
        }
    }

    fn rgb(&self, tone: Tone) -> [f32; 3] {
        match tone {
            Tone::Faint => tone.rgb(),
            _ if self.mono => Tone::Ink.rgb(),
            _ => tone.rgb(),
        }
    }

    /// Adds a shape given in page units, of which `count` points are used.
    fn add(&mut self, mut shape: Shape, count: usize) {
        for point in shape.points.iter_mut().take(count) {
            *point = [
                self.corner[0] + point[0] * self.scale,
                self.corner[1] + point[1] * self.scale,
            ];
        }
        shape.colour[3] *= self.shows;
        if shape.colour[3] > 0.002 {
            self.shapes.push(shape);
        }
    }

    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], tone: Tone, width: f32, strength: f32) {
        let [r, g, bl] = self.rgb(tone);
        let half = (width * self.scale / 2.0).max(0.6);
        self.add(
            Shape {
                points: [a, b, a, b],
                uv: [[0.0; 2]; 2],
                colour: [r, g, bl, strength],
                params: [LINE, half, (half * 8.0).max(6.0), 0.0],
            },
            2,
        );
    }

    pub fn path(&mut self, points: &[[f32; 2]], tone: Tone, width: f32, strength: f32) {
        for pair in points.windows(2) {
            self.line(pair[0], pair[1], tone, width, strength);
        }
    }

    /// The part of a circle from the start as far as `share` of the way around.
    pub fn circle(
        &mut self,
        centre: [f32; 2],
        radius: f32,
        share: f32,
        tone: Tone,
        width: f32,
        strength: f32,
    ) {
        let sides = (radius / 3.0).clamp(32.0, 96.0) as usize;
        let points: Vec<[f32; 2]> = (0..=sides)
            .map(|i| {
                let a = i as f32 / sides as f32 * share.clamp(0.0, 1.0) * std::f32::consts::TAU;
                [centre[0] + radius * a.cos(), centre[1] - radius * a.sin()]
            })
            .collect();
        if share > 0.0 {
            self.path(&points, tone, width, strength);
        }
    }

    pub fn dot(&mut self, centre: [f32; 2], radius: f32, tone: Tone, strength: f32) {
        let [r, g, b] = self.rgb(tone);
        let half = (radius * self.scale).max(0.6);
        // A line's glow is sized for thin strokes, and would swamp a round spot.
        self.add(
            Shape {
                points: [centre; 4],
                uv: [[0.0; 2]; 2],
                colour: [r, g, b, strength],
                params: [LINE, half, (half * 2.8).max(5.0), 0.0],
            },
            2,
        );
    }

    /// A small point with little glow, for pictures made of thousands of them.
    pub fn speck(&mut self, at: [f32; 2], radius: f32, tone: Tone, strength: f32) {
        let [r, g, b] = self.rgb(tone);
        let half = (radius * self.scale).max(0.6);
        self.add(
            Shape {
                points: [at; 4],
                uv: [[0.0; 2]; 2],
                colour: [r, g, b, strength],
                params: [LINE, half, half * 1.5, 0.0],
            },
            2,
        );
    }

    /// The Mandelbrot set between two corners of the page, showing the plane from `from` at the
    /// top left to `to` at the bottom right, as far as `steps` iterations can tell.
    pub fn mandelbrot(
        &mut self,
        [left, top]: [f32; 2],
        [right, bottom]: [f32; 2],
        from: [f32; 2],
        to: [f32; 2],
        steps: f32,
        tone: Tone,
    ) {
        let [r, g, b] = self.rgb(tone);
        self.add(
            Shape {
                points: [[left, top], [right, top], [right, bottom], [left, bottom]],
                uv: [from, to],
                colour: [r, g, b, 1.0],
                params: [FRACTAL, steps, 0.0, 0.0],
            },
            4,
        );
    }

    /// A flat wash over four corners; a triangle repeats one.
    pub fn fill(&mut self, corners: [[f32; 2]; 4], tone: Tone, strength: f32) {
        let [r, g, b] = self.rgb(tone);
        self.add(
            Shape {
                points: corners,
                uv: [[0.0; 2]; 2],
                colour: [r, g, b, strength],
                params: [FILL, 0.0, 0.0, 0.0],
            },
            4,
        );
    }

    pub fn measure(&self, math: &Math, size: f32) -> Set {
        layout(math, size, self.face)
    }

    /// Writes mathematics centered on `at`.
    pub fn math(&mut self, math: &Math, at: [f32; 2], size: f32, strength: f32) {
        let set = self.measure(math, size);
        let left = at[0] - set.width / 2.0;
        let base = at[1] + (set.ascent - set.descent) / 2.0;
        for item in &set.items {
            match *item {
                Item::Glyph {
                    letter,
                    at,
                    size,
                    tone,
                } => self.letter(letter, [left + at[0], base + at[1]], size, tone, strength),
                Item::Rule { from, to, tone } => self.line(
                    [left + from[0], base + from[1]],
                    [left + to[0], base + to[1]],
                    tone,
                    size * 0.04,
                    strength,
                ),
            }
        }
    }

    fn letter(&mut self, letter: char, at: [f32; 2], size: f32, tone: Tone, strength: f32) {
        let px = size * self.scale;
        let Some(glyph) = self.atlas.glyph(self.gpu, self.face, letter, px) else {
            return;
        };
        // Page units to one pixel of the drawn letter.
        let unit = size / glyph.px;
        let left = at[0] + glyph.offset[0] * unit;
        let top = at[1] + glyph.offset[1] * unit;
        let (right, bottom) = (left + glyph.size[0] * unit, top + glyph.size[1] * unit);
        let [r, g, b] = self.rgb(tone);
        self.add(
            Shape {
                points: [[left, top], [right, top], [right, bottom], [left, bottom]],
                uv: [glyph.uv0, glyph.uv1],
                colour: [r, g, b, strength],
                params: [LETTER, f32::from(u8::from(self.plain)), 0.0, 0.0],
            },
            4,
        );
    }
}
