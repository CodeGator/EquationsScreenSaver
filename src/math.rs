//! A small layout of mathematics: rows, fractions, superscripts and the big operators, turned into
//! glyphs and rules that can each be colored and moved.

/// What a part of an equation or a diagram means, which decides its color. A term and the part of
/// the picture it stands for share one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Plain signs and lettering.
    Ink,
    /// Axes, captions and other quiet things.
    Faint,
    Cyan,
    Amber,
    Pink,
    Green,
}

impl Tone {
    pub fn rgb(self) -> [f32; 3] {
        match self {
            Self::Ink => [0.86, 0.91, 1.0],
            Self::Faint => [0.30, 0.38, 0.55],
            Self::Cyan => [0.20, 0.85, 1.0],
            Self::Amber => [1.0, 0.72, 0.22],
            Self::Pink => [1.0, 0.35, 0.68],
            Self::Green => [0.45, 1.0, 0.55],
        }
    }
}

/// The size of one glyph's ink, for layout.
#[derive(Debug, Clone, Copy)]
pub struct Extent {
    pub advance: f32,
    /// How far the ink rises above the baseline, and falls below it.
    pub above: f32,
    pub below: f32,
}

pub trait Measure {
    fn measure(&self, letter: char, size: f32) -> Extent;
}

pub enum Math {
    Text(String, Tone),
    Row(Vec<Math>),
    Frac(Box<Math>, Box<Math>),
    /// A base and what is raised against it.
    Sup(Box<Math>, Box<Math>),
    /// A big operator, such as a sum, with what goes under and over it.
    Big(char, Box<Math>, Box<Math>),
    /// A base and what is lowered against it.
    Sub(Box<Math>, Box<Math>),
    /// A base with something lowered and something raised, one over the other.
    Scripts(Box<Math>, Box<Math>, Box<Math>),
    /// An integral sign with its lower and upper limits beside it.
    Integral(Box<Math>, Box<Math>),
    Root(Box<Math>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Item {
    /// A letter whose baseline starts at `at`.
    Glyph {
        letter: char,
        at: [f32; 2],
        size: f32,
        tone: Tone,
    },
    Rule {
        from: [f32; 2],
        to: [f32; 2],
        tone: Tone,
    },
}

impl Item {
    fn shifted(self, dx: f32, dy: f32) -> Self {
        let by = |p: [f32; 2]| [p[0] + dx, p[1] + dy];
        match self {
            Self::Glyph {
                letter,
                at,
                size,
                tone,
            } => Self::Glyph {
                letter,
                at: by(at),
                size,
                tone,
            },
            Self::Rule { from, to, tone } => Self::Rule {
                from: by(from),
                to: by(to),
                tone,
            },
        }
    }
}

/// Something laid out, with its baseline at 0 and y growing downward.
#[derive(Debug, Default)]
pub struct Set {
    pub items: Vec<Item>,
    pub width: f32,
    pub ascent: f32,
    pub descent: f32,
}

impl Set {
    /// Takes in another, moved right by `dx` and down by `dy`.
    fn place(&mut self, other: Set, dx: f32, dy: f32) {
        self.items
            .extend(other.items.into_iter().map(|i| i.shifted(dx, dy)));
        self.width = self.width.max(dx + other.width);
        self.ascent = self.ascent.max(other.ascent - dy);
        self.descent = self.descent.max(other.descent + dy);
    }
}

/// How small raised and stacked parts are, and how high the middle of a line of mathematics is,
/// both as shares of the size.
const SMALL: f32 = 0.62;
const AXIS: f32 = 0.28;

pub fn layout(math: &Math, size: f32, font: &impl Measure) -> Set {
    let mut set = Set::default();
    match math {
        Math::Text(text, tone) => {
            for letter in text.chars() {
                let extent = font.measure(letter, size);
                if letter != ' ' {
                    set.items.push(Item::Glyph {
                        letter,
                        at: [set.width, 0.0],
                        size,
                        tone: *tone,
                    });
                    set.ascent = set.ascent.max(extent.above);
                    set.descent = set.descent.max(extent.below);
                }
                set.width += extent.advance;
            }
        }
        Math::Row(parts) => {
            for part in parts {
                let next = layout(part, size, font);
                let x = set.width;
                set.place(next, x, 0.0);
            }
        }
        Math::Frac(over, under) => {
            let over = layout(over, size * 0.8, font);
            let under = layout(under, size * 0.8, font);
            let width = over.width.max(under.width) + size * 0.2;
            let bar = -size * AXIS;
            let gap = size * 0.12;
            let (up, down) = (bar - gap - over.descent, bar + gap + under.ascent);
            let (left, right) = ((width - over.width) / 2.0, (width - under.width) / 2.0);
            set.place(over, left, up);
            set.place(under, right, down);
            set.items.push(Item::Rule {
                from: [size * 0.04, bar],
                to: [width - size * 0.04, bar],
                tone: Tone::Ink,
            });
            set.width = width;
        }
        Math::Sup(base, raised) => {
            let base = layout(base, size, font);
            let raised = layout(raised, size * SMALL, font);
            let x = base.width + size * 0.02;
            let y = -(base.ascent - size * 0.22).max(size * 0.38);
            set.place(base, 0.0, 0.0);
            set.place(raised, x, y);
        }
        Math::Big(symbol, under, over) => {
            let tall = size * 1.45;
            let extent = font.measure(*symbol, tall);
            let under = layout(under, size * SMALL * 0.85, font);
            let over = layout(over, size * SMALL * 0.85, font);
            let width = extent.advance.max(under.width).max(over.width);
            // The operator's ink is centered on the middle of the line.
            let drop = (extent.above - extent.below) / 2.0 - size * AXIS;
            let (top, bottom) = (drop - extent.above, drop + extent.below);
            let gap = size * 0.08;
            let (up, down) = (top - gap - over.descent, bottom + gap + under.ascent);
            let (a, b) = ((width - over.width) / 2.0, (width - under.width) / 2.0);
            set.items.push(Item::Glyph {
                letter: *symbol,
                at: [(width - extent.advance) / 2.0, drop],
                size: tall,
                tone: Tone::Ink,
            });
            set.ascent = -top;
            set.descent = bottom;
            set.place(over, a, up);
            set.place(under, b, down);
            set.width = width + size * 0.12;
        }
        Math::Sub(base, lowered) => {
            let base = layout(base, size, font);
            let lowered = layout(lowered, size * SMALL, font);
            let x = base.width + size * 0.02;
            set.place(base, 0.0, 0.0);
            set.place(lowered, x, size * 0.2);
        }
        Math::Scripts(base, lowered, raised) => {
            let base = layout(base, size, font);
            let lowered = layout(lowered, size * SMALL, font);
            let raised = layout(raised, size * SMALL, font);
            let x = base.width + size * 0.02;
            let y = -(base.ascent - size * 0.12).max(size * 0.44);
            set.place(base, 0.0, 0.0);
            set.place(lowered, x, size * 0.2);
            set.place(raised, x, y);
        }
        Math::Integral(from, to) => {
            let tall = size * 1.6;
            let extent = font.measure('∫', tall);
            let from = layout(from, size * SMALL * 0.85, font);
            let to = layout(to, size * SMALL * 0.85, font);
            let drop = (extent.above - extent.below) / 2.0 - size * AXIS;
            let (top, bottom) = (drop - extent.above, drop + extent.below);
            set.items.push(Item::Glyph {
                letter: '∫',
                at: [0.0, drop],
                size: tall,
                tone: Tone::Ink,
            });
            set.ascent = -top;
            set.descent = bottom;
            set.width = extent.advance;
            let (up, down) = (top + to.ascent, bottom);
            set.place(to, extent.advance + size * 0.12, up);
            set.place(from, extent.advance * 0.8, down);
            set.width += size * 0.1;
        }
        Math::Root(inside) => {
            let inside = layout(inside, size, font);
            let lead = size * 0.5;
            let top = -inside.ascent - size * 0.14;
            let bottom = inside.descent;
            let width = lead + inside.width + size * 0.08;
            // The sign is drawn in strokes, to fit whatever is under it.
            let corners = [
                [0.0, -size * 0.28],
                [size * 0.12, -size * 0.34],
                [size * 0.27, bottom],
                [lead * 0.92, top],
                [width, top],
            ];
            for pair in corners.windows(2) {
                set.items.push(Item::Rule {
                    from: pair[0],
                    to: pair[1],
                    tone: Tone::Ink,
                });
            }
            set.ascent = -top;
            set.descent = bottom;
            set.place(inside, lead, 0.0);
            set.width = width;
        }
    }
    set
}

/// The mathematical italic form of a letter, where there is one.
fn slanted(letter: char) -> char {
    let at = |base: u32, offset: u32| char::from_u32(base + offset).unwrap_or(letter);
    match letter {
        // Unicode keeps this one with the older letter-like symbols.
        'h' => '\u{210e}',
        'a'..='z' => at(0x1d44e, letter as u32 - 'a' as u32),
        'A'..='Z' => at(0x1d434, letter as u32 - 'A' as u32),
        // The Greek small letters run in the same order as their italics.
        'α'..='ω' => at(0x1d6fc, letter as u32 - 'α' as u32),
        _ => letter,
    }
}

pub fn sub(base: Math, lowered: Math) -> Math {
    Math::Sub(Box::new(base), Box::new(lowered))
}

pub fn scripts(base: Math, lowered: Math, raised: Math) -> Math {
    Math::Scripts(Box::new(base), Box::new(lowered), Box::new(raised))
}

pub fn integral(from: Math, to: Math) -> Math {
    Math::Integral(Box::new(from), Box::new(to))
}

pub fn root(inside: Math) -> Math {
    Math::Root(Box::new(inside))
}

/// Upright text: signs, numbers and the names of functions.
pub fn up(text: &str, tone: Tone) -> Math {
    Math::Text(text.to_string(), tone)
}

/// Variables, in italic.
pub fn var(text: &str, tone: Tone) -> Math {
    Math::Text(text.chars().map(slanted).collect(), tone)
}

pub fn row(parts: impl Into<Vec<Math>>) -> Math {
    Math::Row(parts.into())
}

pub fn frac(over: Math, under: Math) -> Math {
    Math::Frac(Box::new(over), Box::new(under))
}

pub fn sup(base: Math, raised: Math) -> Math {
    Math::Sup(Box::new(base), Box::new(raised))
}

pub fn big(symbol: char, under: Math, over: Math) -> Math {
    Math::Big(symbol, Box::new(under), Box::new(over))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter is a box, half as wide as the size.
    struct Boxes;

    impl Measure for Boxes {
        fn measure(&self, _: char, size: f32) -> Extent {
            Extent {
                advance: size * 0.5,
                above: size * 0.7,
                below: size * 0.2,
            }
        }
    }

    #[test]
    fn a_fraction_sits_above_and_below_its_bar() {
        let set = layout(
            &frac(up("1", Tone::Ink), up("234", Tone::Ink)),
            100.0,
            &Boxes,
        );
        let bar = set.items.iter().find_map(|i| match i {
            Item::Rule { from, .. } => Some(from[1]),
            _ => None,
        });
        let bar = bar.unwrap();
        for item in &set.items {
            if let Item::Glyph {
                letter, at, size, ..
            } = item
            {
                let extent = Boxes.measure(*letter, *size);
                if *letter == '1' {
                    assert!(at[1] + extent.below < bar);
                } else {
                    assert!(at[1] - extent.above > bar);
                }
            }
        }
        assert_eq!(set.width, 140.0);
    }

    #[test]
    fn a_row_runs_left_to_right() {
        let set = layout(
            &row([
                up("ab", Tone::Ink),
                sup(up("c", Tone::Ink), up("2", Tone::Ink)),
            ]),
            10.0,
            &Boxes,
        );
        let places: Vec<[f32; 2]> = set
            .items
            .iter()
            .map(|i| match i {
                Item::Glyph { at, .. } => *at,
                Item::Rule { from, .. } => *from,
            })
            .collect();
        assert!(places.windows(2).all(|w| w[0][0] < w[1][0]));
        assert!(places[3][1] < 0.0);
    }

    #[test]
    fn a_root_covers_what_is_under_it() {
        let set = layout(&root(up("12", Tone::Ink)), 10.0, &Boxes);
        let right = set.items.iter().fold(0.0f32, |most, i| match i {
            Item::Rule { to, .. } => most.max(to[0]),
            Item::Glyph { at, size, .. } => most.max(at[0] + size * 0.5),
        });
        assert_eq!(right, set.width);
        assert!(set.ascent > Boxes.measure('1', 10.0).above);
    }

    #[test]
    fn variables_are_slanted() {
        assert_eq!(slanted('a'), '𝑎');
        assert_eq!(slanted('h'), 'ℎ');
        assert_eq!(slanted('2'), '2');
        assert_eq!((slanted('θ'), slanted('π')), ('𝜃', '𝜋'));
    }
}
