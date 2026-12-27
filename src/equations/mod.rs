//! The equations, and the moving picture that goes with each. Colors tie the two together.

mod chance;
mod chaos;
mod motion;

use crate::canvas::Canvas;
use crate::math::{Math, Tone, big, frac, row, sup, up, var};
use Tone::{Amber, Cyan, Faint, Green, Ink, Pink};
use std::f32::consts::{PI, TAU};

pub struct Equation {
    /// The name `/shot` knows it by.
    pub key: &'static str,
    pub title: &'static str,
    pub caption: &'static str,
    pub formula: fn() -> Math,
    /// How large the formula is written.
    pub size: f32,
    /// Draws the picture, `t` seconds after it began.
    pub picture: fn(&mut Canvas, f32),
}

pub const EQUATIONS: [Equation; 13] = [
    Equation {
        key: "euler",
        title: "Euler\u{2019}s formula",
        caption: "A point going round a circle draws the cosine and the sine",
        formula: euler_formula,
        size: 80.0,
        picture: euler,
    },
    Equation {
        key: "fourier",
        title: "Fourier series of a square wave",
        caption: "Add ever faster, ever smaller circles, and corners appear",
        formula: fourier_formula,
        size: 80.0,
        picture: fourier,
    },
    Equation {
        key: "pythagoras",
        title: "The Pythagorean theorem",
        caption: "The same square, the same four triangles, so the same space is left over",
        formula: pythagoras_formula,
        size: 80.0,
        picture: pythagoras,
    },
    Equation {
        key: "integral",
        title: "The area under a curve",
        caption: "The thinner the rectangles, the closer their sum comes to the area",
        formula: chance::integral_formula,
        size: 66.0,
        picture: chance::integral,
    },
    Equation {
        key: "normal",
        title: "The normal distribution",
        caption: "Every ball goes left or right by chance, and together they make a bell",
        formula: chance::normal_formula,
        size: 72.0,
        picture: chance::normal,
    },
    Equation {
        key: "buffon",
        title: "Buffon\u{2019}s needle",
        caption: "Drop needles on ruled lines, count those that cross, and out comes \u{3c0}",
        formula: chance::buffon_formula,
        size: 76.0,
        picture: chance::buffon,
    },
    Equation {
        key: "golden",
        title: "The golden ratio",
        caption: "Squares of Fibonacci size grow into a spiral whose proportions approach it",
        formula: chance::golden_formula,
        size: 76.0,
        picture: chance::golden,
    },
    Equation {
        key: "lorenz",
        title: "The Lorenz system",
        caption: "Two starts a hair apart soon go their own ways",
        formula: chaos::lorenz_formula,
        size: 54.0,
        picture: chaos::lorenz,
    },
    Equation {
        key: "logistic",
        title: "The logistic map",
        caption: "One simple rule: steady, then doubling, then chaos",
        formula: chaos::logistic_formula,
        size: 80.0,
        picture: chaos::logistic,
    },
    Equation {
        key: "mandelbrot",
        title: "The Mandelbrot set",
        caption: "The points c for which this never runs away",
        formula: chaos::mandelbrot_formula,
        size: 80.0,
        picture: chaos::mandelbrot,
    },
    Equation {
        key: "kepler",
        title: "Kepler\u{2019}s second law",
        caption: "A planet sweeps out equal areas in equal times",
        formula: motion::kepler_formula,
        size: 72.0,
        picture: motion::kepler,
    },
    Equation {
        key: "wave",
        title: "The wave equation",
        caption: "A plucked string is two waves running opposite ways",
        formula: motion::wave_formula,
        size: 72.0,
        picture: motion::wave,
    },
    Equation {
        key: "schrodinger",
        title: "The Schr\u{f6}dinger equation",
        caption: "A particle meets a wall it could never climb, and some of it gets through",
        formula: motion::schrodinger_formula,
        size: 68.0,
        picture: motion::schrodinger,
    },
];

/// Eases from 0 to 1 as `t` goes from `from` to `to`.
pub(super) fn ease(from: f32, to: f32, t: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn euler_formula() -> Math {
    row([
        sup(var("e", Pink), row([var("i", Pink), var("θ", Pink)])),
        up(" = ", Ink),
        up("cos ", Cyan),
        var("θ", Cyan),
        up(" + ", Ink),
        var("i", Amber),
        up(" sin ", Amber),
        var("θ", Amber),
    ])
}

fn euler(c: &mut Canvas, t: f32) {
    const CENTRE: [f32; 2] = [420.0, 525.0];
    const R: f32 = 180.0;
    /// Where each graph starts, how long it is and how tall each way.
    const LEFT: f32 = 760.0;
    const LONG: f32 = 640.0;
    const HIGH: f32 = 80.0;
    const SINE: f32 = 420.0;
    const COSINE: f32 = 650.0;

    let [cx, cy] = CENTRE;
    let drawn = ease(0.0, 2.0, t);
    c.line(
        [cx - R - 40.0, cy],
        [cx - R - 40.0 + (2.0 * R + 80.0) * drawn, cy],
        Faint,
        2.0,
        1.0,
    );
    c.line(
        [cx, cy + R + 40.0],
        [cx, cy + R + 40.0 - (2.0 * R + 80.0) * drawn],
        Faint,
        2.0,
        1.0,
    );
    c.circle(CENTRE, R, drawn, Ink, 3.0, 0.7);
    for y in [SINE, COSINE] {
        c.line([LEFT, y], [LEFT + LONG * drawn, y], Faint, 2.0, 1.0);
        c.line(
            [LEFT, y - HIGH - 12.0],
            [LEFT, y + HIGH + 12.0],
            Faint,
            2.0,
            drawn,
        );
    }

    let turning = (t - 2.0).max(0.0);
    let angle = turning * 0.7;
    let (s, co) = angle.sin_cos();
    let point = [cx + R * co, cy - R * s];
    let shows = ease(2.0, 3.0, t);
    c.line(CENTRE, point, Pink, 5.0, shows);
    c.line(CENTRE, [point[0], cy], Cyan, 5.0, shows);
    c.line([point[0], cy], point, Amber, 5.0, shows);
    c.circle(CENTRE, 46.0, (angle % TAU) / TAU, Pink, 2.0, 0.8 * shows);
    c.dot(point, 9.0, Pink, shows);

    // The last three turns or so, newest at the left.
    let span = 3.0 * TAU;
    let reach = angle.min(span);
    let steps = (reach / 0.07) as usize + 1;
    for (base, tone, wave) in [
        (SINE, Amber, f32::sin as fn(f32) -> f32),
        (COSINE, Cyan, f32::cos as fn(f32) -> f32),
    ] {
        let points: Vec<[f32; 2]> = (0..=steps)
            .map(|i| {
                let back = reach * i as f32 / steps as f32;
                [LEFT + LONG * back / span, base - HIGH * wave(angle - back)]
            })
            .collect();
        c.path(&points, tone, 4.0, shows);
        c.dot(points[0], 7.0, tone, shows);
    }
    // Ties the point to the head of the sine.
    c.line(point, [LEFT, SINE - HIGH * s], Amber, 1.5, 0.35 * shows);

    c.math(
        &row([up("sin ", Amber), var("θ", Amber)]),
        [LEFT + LONG + 80.0, SINE],
        40.0,
        1.0,
    );
    c.math(
        &row([up("cos ", Cyan), var("θ", Cyan)]),
        [LEFT + LONG + 80.0, COSINE],
        40.0,
        1.0,
    );
    let degrees = (angle.to_degrees() as u32) % 360;
    c.math(
        &row([var("θ", Pink), up(&format!(" = {degrees}°"), Pink)]),
        [cx, cy + R + 75.0],
        36.0,
        1.0,
    );
}

fn fourier_formula() -> Math {
    row([
        var("f", Cyan),
        up("(", Cyan),
        var("x", Cyan),
        up(")", Cyan),
        up(" = ", Ink),
        frac(up("4", Ink), var("π", Ink)),
        up(" ", Ink),
        big(
            '∑',
            row([var("k", Green), up(" = 0", Green)]),
            up("∞", Green),
        ),
        frac(
            row([
                up("sin(", Amber),
                up("(2", Amber),
                var("k", Green),
                up(" + 1)", Amber),
                var("x", Amber),
                up(")", Amber),
            ]),
            row([up("2", Pink), var("k", Green), up(" + 1", Pink)]),
        ),
    ])
}

/// How many terms are in the sum, `t` seconds in: one more every few seconds, up to seven.
fn terms(t: f32) -> (usize, f32) {
    let step = ((t - 2.0).max(0.0) / 2.6).min(6.0);
    let whole = step.floor();
    // The newest circle grows in.
    let grown = if whole == 0.0 {
        1.0
    } else {
        ease(0.0, 0.35, step - whole)
    };
    (whole as usize + 1, grown)
}

fn square_wave(x: f32, count: usize, grown: f32) -> f32 {
    (0..count)
        .map(|k| {
            let n = (2 * k + 1) as f32;
            let share = if k + 1 == count { grown } else { 1.0 };
            share * 4.0 / (PI * n) * (n * x).sin()
        })
        .sum()
}

fn fourier(c: &mut Canvas, t: f32) {
    const CENTRE: [f32; 2] = [390.0, 560.0];
    const UNIT: f32 = 130.0;
    const LEFT: f32 = 720.0;
    const LONG: f32 = 760.0;

    let drawn = ease(0.0, 2.0, t);
    let shows = ease(1.0, 2.5, t);
    let [cx, cy] = CENTRE;
    c.line([LEFT, cy], [LEFT + LONG * drawn, cy], Faint, 2.0, 1.0);
    c.line([LEFT, cy - 200.0], [LEFT, cy + 200.0], Faint, 2.0, drawn);
    // The square wave that is being aimed at.
    let span = 2.5 * TAU;
    let angle = (t - 1.0).max(0.0) * 1.1;
    let target: Vec<[f32; 2]> = (0..=400)
        .map(|i| {
            let back = span * i as f32 / 400.0;
            let level = if (angle - back).sin() >= 0.0 {
                1.0
            } else {
                -1.0
            };
            [LEFT + LONG * back / span, cy - UNIT * level]
        })
        .collect();
    c.path(&target, Faint, 2.0, 0.8 * shows);

    let (count, grown) = terms(t);
    let mut at = CENTRE;
    for k in 0..count {
        let n = (2 * k + 1) as f32;
        let share = if k + 1 == count { grown } else { 1.0 };
        let radius = share * UNIT * 4.0 / (PI * n);
        let next = [
            at[0] + radius * (n * angle).cos(),
            at[1] - radius * (n * angle).sin(),
        ];
        c.circle(at, radius, 1.0, Green, 2.0, 0.55 * shows);
        c.line(at, next, Amber, 3.0, shows);
        at = next;
    }
    c.dot(at, 8.0, Cyan, shows);
    c.line(at, [LEFT, at[1]], Cyan, 1.5, 0.4 * shows);

    let wave: Vec<[f32; 2]> = (0..=500)
        .map(|i| {
            let back = span * i as f32 / 500.0;
            [
                LEFT + LONG * back / span,
                cy - UNIT * square_wave(angle - back, count, grown),
            ]
        })
        .collect();
    c.path(&wave, Cyan, 4.0, shows);

    let word = if count == 1 { " term" } else { " terms" };
    c.math(
        &up(&format!("{count}{word}"), Green),
        [cx, cy + 215.0],
        36.0,
        1.0,
    );
}

fn pythagoras_formula() -> Math {
    let squared = |name: &str, tone| sup(var(name, tone), up("2", tone));
    row([
        squared("a", Cyan),
        up(" + ", Ink),
        squared("b", Amber),
        up(" = ", Ink),
        squared("c", Pink),
    ])
}

/// The legs of the triangles, and the side of the square that holds them.
const A: f32 = 200.0;
const B: f32 = 300.0;
const SIDE: f32 = A + B;

/// The four triangles where they leave one tilted square, and how far each slides to leave two
/// upright ones instead. The right angle is listed first.
const TRIANGLES: [([[f32; 2]; 3], [f32; 2]); 4] = [
    ([[0.0, 0.0], [A, 0.0], [0.0, B]], [0.0, A]),
    ([[SIDE, 0.0], [A, 0.0], [SIDE, A]], [0.0, 0.0]),
    ([[SIDE, SIDE], [SIDE, A], [B, SIDE]], [-B, 0.0]),
    ([[0.0, SIDE], [B, SIDE], [0.0, B]], [A, -B]),
];

fn pythagoras(c: &mut Canvas, t: f32) {
    let origin = [800.0 - SIDE / 2.0, 285.0];
    let place = |p: [f32; 2]| [origin[0] + p[0], origin[1] + p[1]];
    let drawn = ease(0.0, 2.0, t);
    // Over and back, resting at each end.
    let beat = (t - 4.0).max(0.0) % 12.0;
    let slid = ease(0.0, 2.5, beat) - ease(6.5, 9.0, beat);

    let frame = [
        [0.0, 0.0],
        [SIDE, 0.0],
        [SIDE, SIDE],
        [0.0, SIDE],
        [0.0, 0.0],
    ]
    .map(place);
    c.path(&frame, Ink, 3.0, drawn);

    let tilted = 1.0 - ease(0.0, 0.25, slid);
    let upright = ease(0.75, 1.0, slid);
    let found = ease(2.5, 3.5, t);
    let hole = |c: &mut Canvas, corners: [[f32; 2]; 4], tone, strength: f32| {
        if strength > 0.0 {
            let corners = corners.map(place);
            c.fill(corners, tone, 0.16 * strength);
            c.path(&corners, tone, 4.0, strength);
            c.line(corners[3], corners[0], tone, 4.0, strength);
        }
    };
    hole(
        c,
        [[A, 0.0], [SIDE, A], [B, SIDE], [0.0, B]],
        Pink,
        tilted * found,
    );
    hole(c, [[0.0, 0.0], [A, 0.0], [A, A], [0.0, A]], Cyan, upright);
    hole(
        c,
        [[A, A], [SIDE, A], [SIDE, SIDE], [A, SIDE]],
        Amber,
        upright,
    );

    for (i, (corners, by)) in TRIANGLES.iter().enumerate() {
        // Each arrives in turn.
        let arrived = ease(0.3 + 0.4 * i as f32, 1.3 + 0.4 * i as f32, t);
        let at = corners.map(|p| place([p[0] + by[0] * slid, p[1] + by[1] * slid]));
        c.fill([at[0], at[1], at[2], at[2]], Green, 0.13 * arrived);
        c.path(&[at[0], at[1], at[2], at[0]], Green, 2.5, arrived);
    }

    let mut label = |name: &str, tone, at: [f32; 2], strength: f32| {
        if strength > 0.0 {
            let math = sup(var(name, tone), up("2", tone));
            c.math(&math, place(at), 60.0, strength);
        }
    };
    label("c", Pink, [SIDE / 2.0, SIDE / 2.0], tilted * found);
    label("a", Cyan, [A / 2.0, A / 2.0], upright);
    label("b", Amber, [A + B / 2.0, A + B / 2.0], upright);

    // The sides of the first triangle, named while it is in its corner.
    c.math(&var("a", Cyan), place([A / 2.0, -28.0]), 38.0, tilted);
    c.math(&var("b", Amber), place([-30.0, B / 2.0]), 38.0, tilted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2 as QUARTER;

    #[test]
    fn more_terms_come_closer_to_the_square_wave() {
        let miss = |count| (square_wave(QUARTER, count, 1.0) - 1.0).abs();
        assert!(miss(7) < miss(3) && miss(3) < miss(1));
        assert_eq!(terms(0.0).0, 1);
        assert_eq!(terms(1000.0).0, 7);
    }

    #[test]
    fn the_triangles_stay_inside_the_square() {
        for (corners, by) in TRIANGLES {
            for p in corners {
                for i in 0..2 {
                    for slid in [0.0, 1.0] {
                        let at = p[i] + by[i] * slid;
                        assert!((0.0..=SIDE).contains(&at), "{at}");
                    }
                }
            }
        }
    }
}
