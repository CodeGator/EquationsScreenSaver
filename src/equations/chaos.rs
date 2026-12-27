//! Simple rules with wild results: the Lorenz system, the logistic map and the Mandelbrot set.

use super::ease;
use crate::canvas::Canvas;
use crate::math::Tone::{Amber, Cyan, Faint, Green, Ink, Pink};
use crate::math::{Math, Tone, frac, row, scripts, sub, up, var};

pub(super) fn lorenz_formula() -> Math {
    let x = || var("x", Cyan);
    let y = || var("y", Amber);
    let z = || var("z", Green);
    let rate = |name| frac(row([var("d", Ink), name]), var("dt", Ink));
    row([
        rate(x()),
        up(" = ", Ink),
        var("σ", Ink),
        up("(", Ink),
        y(),
        up(" − ", Ink),
        x(),
        up(")", Ink),
        up("      ", Ink),
        rate(y()),
        up(" = ", Ink),
        x(),
        up("(", Ink),
        var("ρ", Ink),
        up(" − ", Ink),
        z(),
        up(") − ", Ink),
        y(),
        up("      ", Ink),
        rate(z()),
        up(" = ", Ink),
        x(),
        y(),
        up(" − ", Ink),
        var("β", Ink),
        z(),
    ])
}

/// Where a point moves to in one step of the Lorenz system.
fn flow(p: [f32; 3]) -> [f32; 3] {
    const STEP: f32 = 0.006;
    let rate = |[x, y, z]: [f32; 3]| [10.0 * (y - x), x * (28.0 - z) - y, x * y - 8.0 / 3.0 * z];
    let along = |k: [f32; 3], by: f32| [0, 1, 2].map(|i| p[i] + k[i] * by);
    let a = rate(p);
    let b = rate(along(a, STEP / 2.0));
    let c = rate(along(b, STEP / 2.0));
    let d = rate(along(c, STEP));
    [0, 1, 2].map(|i| p[i] + STEP / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]))
}

pub(super) fn lorenz(c: &mut Canvas, t: f32) {
    // The whole picture turns slowly, to show its shape.
    let (s, co) = (0.35 + t * 0.07).sin_cos();
    let place = |[x, y, z]: [f32; 3]| [800.0 + (x * co + y * s) * 13.0, 790.0 - z * 10.6];
    let steps = ((t * 140.0) as usize).min(5000);
    for (start, tone) in [([1.0, 1.0, 20.0], Cyan), ([1.0, 1.001, 20.0], Pink)] {
        let mut at = start;
        let mut trail = Vec::with_capacity(steps / 2 + 1);
        trail.push(place(at));
        for i in 1..=steps {
            at = flow(at);
            if i % 2 == 0 {
                trail.push(place(at));
            }
        }
        // Older parts fade.
        let count = trail.len();
        for (i, pair) in trail.windows(2).enumerate() {
            let age = (count - i) as f32 / 1400.0;
            c.line(pair[0], pair[1], tone, 2.0, (1.0 - age).max(0.18));
        }
        c.dot(place(at), 8.0, tone, 1.0);
    }
    c.math(
        &row([
            var("σ", Ink),
            up(" = 10    ", Ink),
            var("ρ", Ink),
            up(" = 28    ", Ink),
            var("β", Ink),
            up(" = 8/3", Ink),
        ]),
        [1300.0, 770.0],
        28.0,
        ease(0.0, 2.0, t) * 0.7,
    );
}

pub(super) fn logistic_formula() -> Math {
    let x = |tone, index: Math| sub(var("x", tone), index);
    row([
        x(Cyan, row([var("n", Cyan), up("+1", Cyan)])),
        up(" = ", Ink),
        var("r", Amber),
        up(" ", Ink),
        x(Pink, var("n", Pink)),
        up(" (1 − ", Ink),
        x(Pink, var("n", Pink)),
        up(")", Ink),
    ])
}

const R_FROM: f32 = 2.5;
const R_TO: f32 = 4.0;

pub(super) fn logistic(c: &mut Canvas, t: f32) {
    const LEFT: f32 = 300.0;
    const LONG: f32 = 1000.0;
    const FLOOR: f32 = 780.0;
    const HIGH: f32 = 500.0;
    const COLUMNS: usize = 420;
    let drawn = ease(0.0, 1.5, t);
    let across = |r: f32| LEFT + (r - R_FROM) / (R_TO - R_FROM) * LONG;
    c.line([LEFT, FLOOR], [LEFT + LONG * drawn, FLOOR], Faint, 2.0, 1.0);
    c.line([LEFT, FLOOR], [LEFT, FLOOR - HIGH * drawn], Faint, 2.0, 1.0);
    for r in [2.5, 3.0, 3.5, 4.0] {
        c.math(
            &up(&format!("{r:.1}"), Faint),
            [across(r), FLOOR + 24.0],
            26.0,
            drawn,
        );
    }
    c.math(&var("r", Amber), [LEFT + LONG + 40.0, FLOOR], 40.0, drawn);
    c.math(&var("x", Pink), [LEFT - 34.0, FLOOR - HIGH], 40.0, drawn);

    let filled = ease(1.0, 15.0, t);
    let columns = (COLUMNS as f32 * filled) as usize;
    for i in 0..columns {
        let r = R_FROM + (R_TO - R_FROM) * i as f32 / (COLUMNS - 1) as f32;
        let mut x = 0.4f32;
        for _ in 0..200 {
            x = r * x * (1.0 - x);
        }
        for _ in 0..56 {
            x = r * x * (1.0 - x);
            c.speck([across(r), FLOOR - x * HIGH], 1.0, Cyan, 0.55);
        }
    }
    if columns > 0 && columns < COLUMNS {
        let r = R_FROM + (R_TO - R_FROM) * filled;
        c.line(
            [across(r), FLOOR],
            [across(r), FLOOR - HIGH],
            Amber,
            2.0,
            0.8,
        );
    }
}

pub(super) fn mandelbrot_formula() -> Math {
    let z = |tone, index: Math| sub(var("z", tone), index);
    row([
        z(Pink, row([var("n", Pink), up("+1", Pink)])),
        up(" = ", Ink),
        scripts(var("z", Cyan), var("n", Cyan), up("2", Cyan)),
        up(" + ", Ink),
        var("c", Amber),
    ])
}

pub(super) fn mandelbrot(c: &mut Canvas, t: f32) {
    // The plane shown, and where on the page.
    const FROM: [f32; 2] = [-2.2, 1.25];
    const TO: [f32; 2] = [0.8, -1.25];
    const CORNER: [f32; 2] = [485.0, 260.0];
    const FAR: [f32; 2] = [1115.0, 785.0];
    let place = |[x, y]: [f32; 2]| {
        [
            CORNER[0] + (x - FROM[0]) / (TO[0] - FROM[0]) * (FAR[0] - CORNER[0]),
            CORNER[1] + (y - FROM[1]) / (TO[1] - FROM[1]) * (FAR[1] - CORNER[1]),
        ]
    };
    let steps = 2.0 + (t * t * 0.9).min(150.0);
    c.mandelbrot(CORNER, FAR, FROM, TO, steps.floor(), Cyan);

    // One point c, going round just outside and inside the edge, and where it takes z.
    let shows = ease(4.0, 5.5, t);
    if shows <= 0.0 {
        return;
    }
    let angle = 0.9 + (t - 4.0) * 0.22;
    let size = 0.47 + 0.05 * (t * 0.5).sin();
    let point = [
        size * angle.cos() - size * size * (2.0 * angle).cos(),
        size * angle.sin() - size * size * (2.0 * angle).sin(),
    ];
    let mut z = [0.0f32, 0.0];
    let mut orbit = vec![place(z)];
    for _ in 0..40 {
        z = [
            z[0] * z[0] - z[1] * z[1] + point[0],
            2.0 * z[0] * z[1] + point[1],
        ];
        if z[0].hypot(z[1]) > 2.0 {
            break;
        }
        orbit.push(place(z));
    }
    c.path(&orbit, Pink, 1.5, 0.8 * shows);
    for &at in &orbit[1..] {
        c.dot(at, 4.0, Pink, shows);
    }
    c.dot(place(point), 9.0, Amber, shows);
    let label = |tone: Tone, name: &str| var(name, tone);
    let at = place(point);
    c.math(
        &label(Amber, "c"),
        [at[0] + 26.0, at[1] - 20.0],
        40.0,
        shows,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lorenz_path_stays_on_its_butterfly() {
        let mut p = [1.0, 1.0, 20.0];
        for _ in 0..5000 {
            p = flow(p);
            assert!(p[0].abs() < 25.0 && (0.0..55.0).contains(&p[2]), "{p:?}");
        }
    }
}
