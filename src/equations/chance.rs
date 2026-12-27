//! Sums, chance and proportion: the integral, the normal distribution, Buffon's needle and the
//! golden ratio.

use super::ease;
use crate::canvas::Canvas;
use crate::math::Tone::{Amber, Cyan, Faint, Green, Ink, Pink};
use crate::math::{Math, big, frac, integral as sign, root, row, sub, sup, up, var};
use std::f32::consts::{PI, TAU};

/// A number from 0 to 1 that is always the same for the same pair.
pub(super) fn chance(a: usize, b: usize) -> f32 {
    let mut x = (a as u32)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add((b as u32).wrapping_mul(0x85eb_ca6b))
        ^ 0x5bd1_e995;
    x ^= x >> 16;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 13;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    (x % 100_000) as f32 / 100_000.0
}

pub(super) fn integral_formula() -> Math {
    let fx = || row([var("f", Cyan), up("(", Cyan), var("x", Cyan), up(")", Cyan)]);
    row([
        sign(var("a", Pink), var("b", Pink)),
        fx(),
        up(" ", Ink),
        var("dx", Ink),
        up(" = ", Ink),
        sub(up("lim", Ink), row([var("n", Green), up("→∞", Green)])),
        up(" ", Ink),
        big('∑', row([var("i", Ink), up(" = 1", Ink)]), var("n", Green)),
        var("f", Amber),
        up("(", Amber),
        sub(var("x", Amber), var("i", Amber)),
        up(")", Amber),
        up(" Δ", Amber),
        var("x", Amber),
    ])
}

fn curve(x: f32) -> f32 {
    1.6 + x.sin() + 0.3 * x
}

/// The ends of the area.
const FROM: f32 = 0.5;
const TO: f32 = 5.5;

fn area() -> f32 {
    let whole = |x: f32| 1.6 * x - x.cos() + 0.15 * x * x;
    whole(TO) - whole(FROM)
}

fn sum(count: usize) -> f32 {
    let wide = (TO - FROM) / count as f32;
    (0..count)
        .map(|i| curve(FROM + i as f32 * wide) * wide)
        .sum()
}

pub(super) fn integral(c: &mut Canvas, t: f32) {
    const LEFT: f32 = 360.0;
    const FLOOR: f32 = 750.0;
    const ACROSS: f32 = 147.0;
    const UP: f32 = 125.0;
    let place = |x: f32, y: f32| [LEFT + x * ACROSS, FLOOR - y * UP];
    let drawn = ease(0.0, 2.0, t);
    c.line(place(0.0, 0.0), place(6.0 * drawn, 0.0), Faint, 2.0, 1.0);
    c.line(place(0.0, 0.0), place(0.0, 3.9 * drawn), Faint, 2.0, 1.0);

    let step = (((t - 2.0).max(0.0) / 3.2) as usize).min(5);
    let count = 4 << step;
    let wide = (TO - FROM) / count as f32;
    let shows = ease(1.5, 2.5, t);
    for i in 0..count {
        let x = FROM + i as f32 * wide;
        let top = curve(x);
        let corners = [
            place(x, top),
            place(x + wide, top),
            place(x + wide, 0.0),
            place(x, 0.0),
        ];
        c.fill(corners, Amber, 0.16 * shows);
        let edge = if count > 40 { 1.0 } else { 2.5 };
        c.path(&corners, Amber, edge, 0.85 * shows);
    }
    let points: Vec<[f32; 2]> = (0..=200)
        .map(|i| {
            let x = i as f32 / 200.0 * 6.0 * drawn;
            place(x, curve(x))
        })
        .collect();
    c.path(&points, Cyan, 4.0, 1.0);
    for (name, x) in [("a", FROM), ("b", TO)] {
        c.line(place(x, 0.0), place(x, curve(x)), Pink, 3.0, shows);
        c.math(
            &var(name, Pink),
            [place(x, 0.0)[0], FLOOR + 28.0],
            34.0,
            drawn,
        );
    }
    c.math(
        &row([var("n", Green), up(&format!(" = {count}"), Green)]),
        [1340.0, 380.0],
        40.0,
        shows,
    );
    c.math(
        &up(&format!("sum {:.3}", sum(count)), Amber),
        [1340.0, 440.0],
        34.0,
        shows,
    );
    c.math(
        &up(&format!("area {:.3}", area()), Cyan),
        [1340.0, 488.0],
        34.0,
        shows,
    );
}

pub(super) fn normal_formula() -> Math {
    let two = || up("2", Ink);
    row([
        var("f", Cyan),
        up("(", Cyan),
        var("x", Cyan),
        up(")", Cyan),
        up(" = ", Ink),
        frac(
            up("1", Ink),
            row([var("σ", Green), root(row([two(), var("π", Ink)]))]),
        ),
        up(" ", Ink),
        sup(
            var("e", Ink),
            row([
                up("−", Ink),
                frac(
                    sup(
                        row([
                            up("(", Ink),
                            var("x", Cyan),
                            up("−", Ink),
                            var("μ", Pink),
                            up(")", Ink),
                        ]),
                        two(),
                    ),
                    row([two(), sup(var("σ", Green), two())]),
                ),
            ]),
        ),
    ])
}

/// Rows of pegs, and so one fewer than the number of slots the balls can end in.
const ROWS: usize = 10;
const BALLS: usize = 260;
/// Seconds from one ball to the next, and from one row of pegs to the next.
const EVERY: f32 = 0.08;
const HOP: f32 = 0.16;

/// Which way ball `ball` goes at peg row `row`: 0 to the left, 1 to the right.
fn turn(ball: usize, row: usize) -> usize {
    usize::from(chance(ball, row) >= 0.5)
}

pub(super) fn normal(c: &mut Canvas, t: f32) {
    const MIDDLE: f32 = 800.0;
    const APART: f32 = 56.0;
    const TOP: f32 = 270.0;
    const DOWN: f32 = 24.0;
    const FLOOR: f32 = 790.0;
    const PILE: f32 = 11.0;
    let across = |rights: f32, row: f32| MIDDLE + (rights - row / 2.0) * APART;
    let drawn = ease(0.0, 1.5, t);
    for row in 0..ROWS {
        for peg in 0..=row {
            let at = [across(peg as f32, row as f32), TOP + row as f32 * DOWN];
            c.speck(at, 3.0, Ink, 0.6 * drawn);
        }
    }
    for edge in 0..=ROWS + 1 {
        let x = across(edge as f32 - 0.5, ROWS as f32);
        c.line([x, 600.0], [x, FLOOR + 6.0], Faint, 1.5, 0.7 * drawn);
    }

    let mut piles = [0usize; ROWS + 1];
    let fall = ROWS as f32 * HOP;
    for ball in 0..BALLS {
        let age = t - 1.0 - ball as f32 * EVERY;
        if age < 0.0 {
            break;
        }
        let slot: usize = (0..ROWS).map(|row| turn(ball, row)).sum();
        let held = piles[slot];
        let rest = [
            across(slot as f32, ROWS as f32) + ((held % 4) as f32 - 1.5) * PILE,
            FLOOR - (held / 4) as f32 * PILE,
        ];
        if age < fall {
            let step = age / HOP;
            let row = step as usize;
            let part = step - row as f32;
            let rights: usize = (0..row).map(|r| turn(ball, r)).sum();
            let next = turn(ball, row) as f32;
            let from = across(rights as f32, row as f32);
            let to = across(rights as f32 + next, row as f32 + 1.0);
            // A little hop from each peg.
            let y = TOP + (row as f32 + part * part) * DOWN - 8.0;
            c.dot([from + (to - from) * part, y], 5.0, Amber, 1.0);
        } else {
            piles[slot] += 1;
            let settling = ((age - fall) / 0.4).min(1.0);
            let from = TOP + fall / HOP * DOWN;
            let y = from + (rest[1] - from) * settling * settling;
            c.speck([rest[0], y], 4.5, Amber, 0.9);
        }
    }

    // The bell that the piles are heading for.
    let landed: usize = piles.iter().sum();
    let spread = (ROWS as f32 / 4.0).sqrt();
    let points: Vec<[f32; 2]> = (0..=160)
        .map(|i| {
            let slot = i as f32 / 160.0 * (ROWS as f32 + 1.0) - 0.5;
            let away = (slot - ROWS as f32 / 2.0) / spread;
            let share = (-away * away / 2.0).exp() / (spread * TAU.sqrt());
            let high = landed as f32 * share / 4.0 * PILE;
            [across(slot, ROWS as f32), FLOOR + 4.0 - high]
        })
        .collect();
    c.path(&points, Cyan, 3.5, ease(3.0, 5.0, t));
    let middle = across(ROWS as f32 / 2.0, ROWS as f32);
    c.line(
        [middle, 540.0],
        [middle, FLOOR + 6.0],
        Pink,
        2.0,
        0.6 * ease(3.0, 5.0, t),
    );
    c.math(
        &var("μ", Pink),
        [middle + 24.0, 540.0],
        36.0,
        ease(3.0, 5.0, t),
    );
    c.math(
        &up(&format!("{landed} balls"), Amber),
        [1300.0, 520.0],
        34.0,
        drawn,
    );
}

pub(super) fn buffon_formula() -> Math {
    row([
        var("π", Pink),
        up(" ≈ ", Ink),
        frac(
            row([up("2", Ink), var("ℓ", Ink), up(" ", Ink), var("n", Cyan)]),
            row([var("d", Green), up(" ", Ink), var("h", Pink)]),
        ),
    ])
}

/// The space between the ruled lines, which is also the length of a needle.
const SPACE: f32 = 96.0;
const RULED: [f32; 2] = [300.0, 280.0];
const WIDE: f32 = 760.0;
const SPACES: usize = 5;
const NEEDLES: usize = 700;

/// The ends of needle `i`, and whether it lies across a line.
fn needle(i: usize) -> ([f32; 2], [f32; 2], bool) {
    let x = RULED[0] + chance(i, 1) * WIDE;
    let y = chance(i, 2) * SPACE * SPACES as f32;
    let (s, c) = (chance(i, 3) * PI).sin_cos();
    let (dx, dy) = (c * SPACE / 2.0, s * SPACE / 2.0);
    let across = ((y - dy) / SPACE).floor() != ((y + dy) / SPACE).floor();
    let y = RULED[1] + y;
    ([x - dx, y - dy], [x + dx, y + dy], across)
}

pub(super) fn buffon(c: &mut Canvas, t: f32) {
    let drawn = ease(0.0, 1.5, t);
    for line in 0..=SPACES {
        let y = RULED[1] + line as f32 * SPACE;
        c.line(
            [RULED[0] - 60.0, y],
            [RULED[0] - 60.0 + (WIDE + 120.0) * drawn, y],
            Green,
            2.0,
            0.55,
        );
    }
    let count = (((t - 1.5).max(0.0) * 30.0) as usize).min(NEEDLES);
    let mut crossing = 0;
    for i in 0..count {
        let (from, to, across) = needle(i);
        crossing += usize::from(across);
        // The newest shine.
        let fresh = if i + 12 > count { 1.0 } else { 0.55 };
        let tone = if across { Pink } else { Cyan };
        c.line(from, to, tone, 2.0, fresh);
    }
    let guess = if crossing > 0 {
        format!(" ≈ {:.3}", 2.0 * count as f32 / crossing as f32)
    } else {
        String::new()
    };
    let x = 1320.0;
    c.math(
        &row([var("n", Cyan), up(&format!(" = {count}"), Cyan)]),
        [x, 420.0],
        40.0,
        drawn,
    );
    c.math(
        &row([var("h", Pink), up(&format!(" = {crossing}"), Pink)]),
        [x, 480.0],
        40.0,
        drawn,
    );
    c.math(
        &row([var("π", Pink), up(&guess, Ink)]),
        [x, 570.0],
        52.0,
        drawn,
    );
    c.math(
        &row([var("ℓ", Ink), up(" = ", Ink), var("d", Green)]),
        [x, 650.0],
        34.0,
        drawn,
    );
}

pub(super) fn golden_formula() -> Math {
    row([
        var("φ", Pink),
        up(" = ", Ink),
        frac(row([up("1 + ", Ink), root(up("5", Amber))]), up("2", Ink)),
        up(" ≈ 1.618…", Pink),
    ])
}

const FIBONACCI: [f32; 8] = [1.0, 1.0, 2.0, 3.0, 5.0, 8.0, 13.0, 21.0];

/// Each square's centre of turning, its side, and the angle its arc starts at, in units, with y
/// upward.
fn spiral() -> [([f32; 2], f32, f32); 8] {
    let mut at = [0.0f32, 1.0];
    std::array::from_fn(|i| {
        let side = FIBONACCI[i];
        let angle = PI + i as f32 * PI / 2.0;
        let centre = [at[0] - side * angle.cos(), at[1] - side * angle.sin()];
        let end = angle + PI / 2.0;
        at = [centre[0] + side * end.cos(), centre[1] + side * end.sin()];
        (centre, side, angle)
    })
}

pub(super) fn golden(c: &mut Canvas, t: f32) {
    const UNIT: f32 = 23.0;
    let squares = spiral();
    let reach = |centre: [f32; 2], side: f32, angle: f32| {
        [
            centre[0] + side * angle.cos(),
            centre[1] + side * angle.sin(),
        ]
    };
    // The middle of the whole tiling is put in the middle of the page.
    let mut low = [f32::MAX; 2];
    let mut high = [f32::MIN; 2];
    for (centre, side, angle) in squares {
        for p in [
            reach(centre, side, angle),
            reach(centre, side, angle + PI / 2.0),
        ] {
            for axis in 0..2 {
                low[axis] = low[axis].min(p[axis]);
                high[axis] = high[axis].max(p[axis]);
            }
        }
    }
    let place = |p: [f32; 2]| {
        [
            800.0 + (p[0] - (low[0] + high[0]) / 2.0) * UNIT,
            535.0 - (p[1] - (low[1] + high[1]) / 2.0) * UNIT,
        ]
    };
    for (i, (centre, side, angle)) in squares.into_iter().enumerate() {
        let begins = 0.5 + i as f32 * 1.6;
        let shows = ease(begins, begins + 0.6, t);
        if shows <= 0.0 {
            break;
        }
        let a = reach(centre, side, angle);
        let b = reach(centre, side, angle + PI / 2.0);
        let far = [a[0] + b[0] - centre[0], a[1] + b[1] - centre[1]];
        let corners = [centre, a, far, b].map(place);
        let tone = if i % 2 == 0 { Amber } else { Cyan };
        c.fill(corners, tone, 0.07 * shows);
        c.path(&corners, tone, 2.0, 0.7 * shows);
        c.line(corners[3], corners[0], tone, 2.0, 0.7 * shows);
        if side >= 3.0 {
            let middle = place([(centre[0] + far[0]) / 2.0, (centre[1] + far[1]) / 2.0]);
            c.math(&up(&format!("{side}"), tone), middle, 34.0, 0.8 * shows);
        }
        let swept = ease(begins + 0.3, begins + 1.6, t);
        let arc: Vec<[f32; 2]> = (0..=40)
            .map(|k| {
                let turned = angle + PI / 2.0 * swept * k as f32 / 40.0;
                place(reach(centre, side, turned))
            })
            .collect();
        if swept > 0.0 {
            c.path(&arc, Pink, 5.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinner_rectangles_come_closer() {
        let miss = |n| (sum(n) - area()).abs();
        assert!(miss(128) < miss(16) && miss(16) < miss(4));
    }

    #[test]
    fn the_needles_find_pi() {
        let n = 200_000;
        let crossing = (0..n).filter(|&i| needle(i).2).count();
        let guess = 2.0 * n as f32 / crossing as f32;
        assert!((guess - PI).abs() < 0.03, "{guess}");
    }

    #[test]
    fn the_spiral_is_unbroken() {
        let squares = spiral();
        for pair in squares.windows(2) {
            let (centre, side, angle) = pair[0];
            let end = angle + PI / 2.0;
            let (next, further, start) = pair[1];
            assert!((centre[0] + side * end.cos() - next[0] - further * start.cos()).abs() < 1e-3);
            assert!((centre[1] + side * end.sin() - next[1] - further * start.sin()).abs() < 1e-3);
        }
    }
}
