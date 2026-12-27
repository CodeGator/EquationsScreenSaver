//! Things that move by law: a planet, a string and a particle.

use super::ease;
use crate::canvas::Canvas;
use crate::math::Tone::{Amber, Cyan, Faint, Green, Ink, Pink};
use crate::math::{Math, frac, row, sup, up, var};
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub(super) fn kepler_formula() -> Math {
    row([
        frac(row([var("d", Ink), var("A", Cyan)]), var("dt", Ink)),
        up(" = ", Ink),
        frac(var("L", Pink), row([up("2", Ink), var("m", Pink)])),
        up(" = constant", Ink),
    ])
}

/// The orbit: half its long axis, and how far it is from a circle.
const LONG: f32 = 330.0;
const OVAL: f32 = 0.6;
/// Seconds for one orbit, and how many equal times it is cut into.
const YEAR: f32 = 12.0;
const SLICES: usize = 12;

/// Where the planet is, a share `year` of the way through its orbit, from the sun.
fn planet(year: f32) -> [f32; 2] {
    let mean = year * TAU;
    // Kepler's equation, solved by Newton's method.
    let mut e = mean + OVAL * mean.sin();
    for _ in 0..8 {
        e -= (e - OVAL * e.sin() - mean) / (1.0 - OVAL * e.cos());
    }
    [
        LONG * (e.cos() - OVAL),
        -LONG * (1.0 - OVAL * OVAL).sqrt() * e.sin(),
    ]
}

pub(super) fn kepler(c: &mut Canvas, t: f32) {
    const SUN: [f32; 2] = [800.0 + LONG * OVAL, 535.0];
    let place = |p: [f32; 2]| [SUN[0] + p[0], SUN[1] + p[1]];
    let drawn = ease(0.0, 2.0, t);
    let orbit: Vec<[f32; 2]> = (0..=200)
        .map(|i| place(planet(i as f32 / 200.0 * drawn)))
        .collect();
    c.path(&orbit, Faint, 2.5, 1.0);

    let gone = (t - 2.0).max(0.0) / YEAR;
    let slice = 1.0 / SLICES as f32;
    // Every other slice is filled, so that each can be told from the next.
    for i in 0..SLICES {
        let begin = i as f32 * slice;
        let done = ((gone - begin) / slice).clamp(0.0, 1.0);
        if done <= 0.0 {
            break;
        }
        let tone = if i % 2 == 0 { Cyan } else { Amber };
        let steps = 16;
        for k in 0..steps {
            let a = begin + slice * done * k as f32 / steps as f32;
            let b = begin + slice * done * (k + 1) as f32 / steps as f32;
            let [p, q] = [place(planet(a)), place(planet(b))];
            c.fill([SUN, p, q, q], tone, 0.2);
        }
        c.line(SUN, place(planet(begin)), tone, 1.5, 0.7);
    }
    let shows = ease(1.5, 2.5, t);
    let at = place(planet(gone.fract()));
    c.line(SUN, at, Pink, 2.5, shows);
    c.dot(SUN, 20.0, Amber, shows);
    c.dot(at, 11.0, Pink, shows);
    c.math(
        &up("equal times, equal areas", Cyan),
        [285.0, 560.0],
        28.0,
        0.8 * ease(3.0, 5.0, t),
    );
}

pub(super) fn wave_formula() -> Math {
    let second = |over: Math, under: Math| frac(over, under);
    let curled = |tone| row([sup(var("∂", Ink), up("2", Ink)), var("y", tone)]);
    row([
        second(
            curled(Cyan),
            row([var("∂", Ink), sup(var("t", Ink), up("2", Ink))]),
        ),
        up(" = ", Ink),
        sup(var("c", Pink), up("2", Pink)),
        up(" ", Ink),
        second(
            curled(Cyan),
            row([var("∂", Ink), sup(var("x", Ink), up("2", Ink))]),
        ),
    ])
}

/// Where along the string it is plucked.
const PLUCK: f32 = 0.28;

/// The shape the string is let go from, carried on past its ends so that waves turn over there.
fn shape(s: f32) -> f32 {
    let s = s.rem_euclid(2.0);
    let (s, sign) = if s > 1.0 { (2.0 - s, -1.0) } else { (s, 1.0) };
    sign * if s < PLUCK {
        s / PLUCK
    } else {
        (1.0 - s) / (1.0 - PLUCK)
    }
}

pub(super) fn wave(c: &mut Canvas, t: f32) {
    const LEFT: f32 = 250.0;
    const LONG: f32 = 1100.0;
    const MIDDLE: f32 = 540.0;
    const HIGH: f32 = 200.0;
    let drawn = ease(0.0, 1.5, t);
    let run = (t - 3.0).max(0.0) * 0.32;
    c.line(
        [LEFT, MIDDLE],
        [LEFT + LONG * drawn, MIDDLE],
        Faint,
        2.0,
        0.8,
    );
    let trace = |height: &dyn Fn(f32) -> f32| -> Vec<[f32; 2]> {
        (0..=300)
            .map(|i| {
                let s = i as f32 / 300.0;
                [LEFT + LONG * s * drawn, MIDDLE - HIGH * height(s) * drawn]
            })
            .collect()
    };
    let apart = ease(3.0, 4.0, t);
    let right = trace(&|s| shape(s - run) / 2.0);
    let left = trace(&|s| shape(s + run) / 2.0);
    c.path(&right, Amber, 2.0, 0.6 * apart);
    c.path(&left, Green, 2.0, 0.6 * apart);
    c.path(
        &trace(&|s| (shape(s - run) + shape(s + run)) / 2.0),
        Cyan,
        5.0,
        1.0,
    );
    for x in [LEFT, LEFT + LONG] {
        c.dot([x, MIDDLE], 10.0, Ink, drawn);
    }
    c.math(&up("→ half", Amber), [500.0, 780.0], 32.0, apart);
    c.math(&up("half ←", Green), [1100.0, 780.0], 32.0, apart);
}

pub(super) fn schrodinger_formula() -> Math {
    let psi = || var("ψ", Cyan);
    row([
        var("i", Ink),
        up("ℏ", Ink),
        up(" ", Ink),
        frac(
            row([var("∂", Ink), psi()]),
            row([var("∂", Ink), var("t", Ink)]),
        ),
        up(" = −", Ink),
        frac(
            sup(up("ℏ", Ink), up("2", Ink)),
            row([up("2", Ink), var("m", Ink)]),
        ),
        up(" ", Ink),
        frac(
            row([sup(var("∂", Ink), up("2", Ink)), psi()]),
            row([var("∂", Ink), sup(var("x", Ink), up("2", Ink))]),
        ),
        up(" + ", Ink),
        var("V", Amber),
        psi(),
    ])
}

/// The line the particle is on, cut into points, with a wall at each end.
const POINTS: usize = 600;
const LENGTH: f32 = 100.0;
/// The barrier, and how fast the particle comes at it.
const BARRIER: [f32; 2] = [54.0, 55.2];
const SPEED: f32 = 1.5;
/// Its height, a little more than the particle's energy of half the speed squared.
const HEIGHT: f32 = SPEED * SPEED / 2.0 * 1.1;
/// Pictures kept, and how many to a second of the show.
const PICTURES: usize = 660;
const EACH_SECOND: f32 = 30.0;

/// The wave at one moment: its real part and its size squared, at every point.
type Picture = Vec<[f32; 2]>;

/// Solves Schrödinger's equation, with ħ and m both 1, by the Crank-Nicolson method.
fn solve() -> Vec<Picture> {
    let dx = LENGTH / (POINTS - 1) as f32;
    // Two seconds of the particle's time to one of ours, in two steps to a picture.
    let dt = 2.0 / EACH_SECOND / 2.0;
    let potential = |i: usize| {
        let x = i as f32 * dx;
        if (BARRIER[0]..BARRIER[1]).contains(&x) {
            HEIGHT
        } else {
            0.0
        }
    };
    // Complex numbers as pairs.
    let mul = |a: [f64; 2], b: [f64; 2]| [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
    let div = |a: [f64; 2], b: [f64; 2]| {
        let under = b[0] * b[0] + b[1] * b[1];
        let top = mul(a, [b[0], -b[1]]);
        [top[0] / under, top[1] / under]
    };
    let mut wave: Vec<[f64; 2]> = (0..POINTS)
        .map(|i| {
            let x = i as f32 * dx;
            let away = (x - 28.0) / 6.0;
            let size = f64::from((-away * away / 2.0).exp());
            let (s, c) = f64::from(SPEED * x).sin_cos();
            [size * c, size * s]
        })
        .collect();
    let k = f64::from(dt / (4.0 * dx * dx));
    let side = [0.0, -k];
    let middle: Vec<[f64; 2]> = (0..POINTS)
        .map(|i| [1.0, 2.0 * k + f64::from(dt * potential(i) / 2.0)])
        .collect();
    let mut pictures = Vec::with_capacity(PICTURES);
    let mut right = vec![[0.0; 2]; POINTS];
    let mut carry = vec![[0.0; 2]; POINTS];
    for _ in 0..PICTURES {
        pictures.push(
            wave.iter()
                .map(|v| [v[0] as f32, (v[0] * v[0] + v[1] * v[1]) as f32])
                .collect(),
        );
        for _ in 0..2 {
            for i in 1..POINTS - 1 {
                let kept = mul([middle[i][0], -middle[i][1]], wave[i]);
                let near = [
                    wave[i - 1][0] + wave[i + 1][0],
                    wave[i - 1][1] + wave[i + 1][1],
                ];
                let near = mul([0.0, k], near);
                right[i] = [kept[0] + near[0], kept[1] + near[1]];
            }
            // The tridiagonal system, swept down and then back up.
            let mut pivot = middle[1];
            right[1] = div(right[1], pivot);
            for i in 2..POINTS - 1 {
                carry[i] = div(side, pivot);
                let less = mul(side, carry[i]);
                pivot = [middle[i][0] - less[0], middle[i][1] - less[1]];
                let less = mul(side, right[i - 1]);
                right[i] = div([right[i][0] - less[0], right[i][1] - less[1]], pivot);
            }
            wave[POINTS - 2] = right[POINTS - 2];
            for i in (1..POINTS - 2).rev() {
                let less = mul(carry[i + 1], wave[i + 1]);
                wave[i] = [right[i][0] - less[0], right[i][1] - less[1]];
            }
        }
    }
    pictures
}

fn solved() -> &'static [Picture] {
    static SOLVED: OnceLock<Vec<Picture>> = OnceLock::new();
    SOLVED.get_or_init(solve)
}

pub(super) fn schrodinger(c: &mut Canvas, t: f32) {
    const LEFT: f32 = 200.0;
    const LONG: f32 = 1200.0;
    const FLOOR: f32 = 700.0;
    let place = |x: f32| LEFT + x / LENGTH * LONG;
    let drawn = ease(0.0, 1.5, t);
    c.line([LEFT, FLOOR], [LEFT + LONG * drawn, FLOOR], Faint, 2.0, 0.9);
    let [a, b] = BARRIER.map(place);
    let wall = [[a, FLOOR], [a, 360.0], [b, 360.0], [b, FLOOR]];
    c.fill(wall, Amber, 0.25 * drawn);
    c.path(&wall, Amber, 3.0, drawn);
    c.math(&var("V", Amber), [(a + b) / 2.0, 325.0], 44.0, drawn);

    let pictures = solved();
    let now = (((t - 1.0).max(0.0) * EACH_SECOND) as usize).min(pictures.len() - 1);
    let every = |pick: &dyn Fn([f32; 2]) -> f32| -> Vec<[f32; 2]> {
        pictures[now]
            .iter()
            .enumerate()
            .map(|(i, &v)| [place(i as f32 / (POINTS - 1) as f32 * LENGTH), pick(v)])
            .collect()
    };
    let chances = every(&|v| FLOOR - v[1] * 270.0);
    for pair in chances.windows(2).step_by(2) {
        let [p, q] = [pair[0], pair[1]];
        let q = [q[0] + (q[0] - p[0]), q[1]];
        c.fill([p, q, [q[0], FLOOR], [p[0], FLOOR]], Pink, 0.2 * drawn);
    }
    c.path(&chances, Pink, 3.5, drawn);
    c.path(&every(&|v| FLOOR - v[0] * 130.0), Cyan, 2.0, 0.8 * drawn);
    c.math(
        &row([
            up("|", Pink),
            var("ψ", Pink),
            sup(up("|", Pink), up("2", Pink)),
            up("  where it is likely to be", Pink),
        ]),
        [420.0, 460.0],
        28.0,
        drawn,
    );
    c.math(
        &row([up("Re ", Cyan), var("ψ", Cyan)]),
        [420.0, 505.0],
        28.0,
        drawn,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_times_sweep_equal_areas() {
        let area = |from: f32| {
            (0..200)
                .map(|k| {
                    let p = planet(from + k as f32 / 2400.0);
                    let q = planet(from + (k + 1) as f32 / 2400.0);
                    (p[0] * q[1] - p[1] * q[0]).abs() / 2.0
                })
                .sum::<f32>()
        };
        let first = area(0.0);
        for i in 1..12 {
            assert!((area(i as f32 / 12.0) / first - 1.0).abs() < 0.01);
        }
    }

    #[test]
    fn the_string_stays_tied() {
        for i in 0..100 {
            let run = i as f32 * 0.07;
            for end in [0.0, 1.0] {
                assert!((shape(end - run) + shape(end + run)).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn some_of_the_particle_gets_through_and_none_is_lost() {
        let pictures = solved();
        let sum = |p: &Picture, from: usize| p[from..].iter().map(|v| v[1]).sum::<f32>();
        let whole = sum(&pictures[0], 0);
        let last = &pictures[pictures.len() - 1];
        assert!((sum(last, 0) / whole - 1.0).abs() < 0.01);
        let beyond = (BARRIER[1] / LENGTH * POINTS as f32) as usize + 1;
        let through = sum(last, beyond) / whole;
        assert!((0.08..0.7).contains(&through), "{through}");
    }
}
