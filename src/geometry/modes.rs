//! Remaining reference modes, adapted from the upstream MIT-licensed engine.
use super::{Dot, Line, OrbFrame};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

type V3 = [f64; 3];
type V2 = [f64; 2];

fn frac(x: f64) -> f64 {
    x - x.floor()
}
fn lerp(a: f64, b: f64, f: f64) -> f64 {
    a + (b - a) * f
}
fn hash(a: f64, b: f64) -> f64 {
    frac((a * 12.9898 + b * 78.233).sin() * 43758.5453)
}
fn smooth(x: f64) -> f64 {
    x * x * (3. - 2. * x)
}
fn noise(x: f64, y: f64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(frac(x)), smooth(frac(y)));
    let (a, b, c, d) = (
        hash(xi, yi),
        hash(xi + 1., yi),
        hash(xi, yi + 1.),
        hash(xi + 1., yi + 1.),
    );
    a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy
}
fn fib_dir(i: usize, n: usize) -> V3 {
    let y = 1. - 2. * (i as f64 + 0.5) / n as f64;
    let r = (1. - y * y).sqrt();
    let (s, c) = (i as f64 * (PI * (3. - 5_f64.sqrt()))).sin_cos();
    [r * c, y, r * s]
}
fn length([x, y, z]: V3) -> f64 {
    (x * x + y * y + z * z).sqrt()
}
fn project(size: f64, yaw: f64, tilt: f64, scale: f64) -> impl Fn(V3) -> V3 {
    let center = size * 0.5;
    let (sy, cy) = yaw.sin_cos();
    let (st, ct) = tilt.sin_cos();
    move |[x, y, z]| {
        let x1 = x * cy + z * sy;
        let z1 = -x * sy + z * cy;
        [
            center + x1 * scale,
            center - (y * ct - z1 * st) * scale,
            y * st + z1 * ct,
        ]
    }
}
fn dot([x, y, z]: V3, radius: f64, white: f64, alpha: f64) -> Dot {
    Dot {
        x,
        y,
        z,
        radius,
        white,
        alpha,
    }
}
fn rs(size: f64) -> f64 {
    (size / 300.).powf(0.6)
}
fn depth(z: f64) -> f64 {
    (z + 1.) * 0.5
}

pub(super) fn orbits(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let (count, ghosts, ink_scale) = if compact { (3, 10, 2.4) } else { (12, 40, 1.) };
    let proj = project(size, t * 0.12, 0.3, 1.);
    let radius = size * 0.5 * 0.82;
    let scale = rs(size) * ink_scale;
    let mut dots = Vec::with_capacity(count * (ghosts + 3));
    for orb in 0..count {
        let o = orb as f64;
        let (h1, h2, h3) = (hash(o, 1.7), hash(o, 5.2), hash(o, 8.9));
        let r = radius * (0.45 + 0.52 * h1);
        let (st, ct) = (h1 * TAU).sin_cos();
        let (sp, cp) = (2. * h2 - 1.).acos().sin_cos();
        let (nx, ny, nz) = (sp * ct, cp, sp * st);
        let len = (ny * ny + nx * nx).sqrt().max(1e-6);
        let (ux, uy) = (-ny / len, nx / len);
        let (vx, vy, vz) = (-nz * uy, nz * ux, nx * uy - ny * ux);
        let point = |a: f64| {
            let (s, c) = a.sin_cos();
            let p = proj([(ux * c + vx * s) * r, (uy * c + vy * s) * r, vz * s * r]);
            (p, depth(p[2] / r))
        };
        for k in 0..ghosts {
            let (p, d) = point(k as f64 / ghosts as f64 * TAU);
            dots.push(dot(p, 0.9 * scale, 0.72, 0.5 * (0.4 + 0.6 * d)));
        }
        let speed = (0.25 + 0.55 * h3) * if h3 > 0.5 { 1. } else { -1. };
        for m in 0..3 {
            let (p, d) = point(t * speed + m as f64 / 3. * TAU + h2 * 6.);
            dots.push(dot(p, (1.2 + 1.6 * d) * scale, 0.3 - 0.22 * d, 1.));
        }
    }
    dots
}

#[derive(Clone, Copy)]
struct Move {
    axis: usize,
    lo: f64,
    angle: f64,
}
const MOVES: usize = 14;
fn moves() -> &'static [Move; MOVES] {
    static LIST: OnceLock<[Move; MOVES]> = OnceLock::new();
    LIST.get_or_init(|| {
        std::array::from_fn(|i| {
            let i = i as f64;
            Move {
                axis: ((hash(i, 2.3) * 3.) as usize).min(2),
                lo: -1. + 0.5 * (hash(i, 5.9) * 4.).floor().min(3.),
                angle: if hash(i, 7.7) < 0.5 {
                    FRAC_PI_2
                } else {
                    -FRAC_PI_2
                },
            }
        })
    })
}
/// Completed turns and the single eased turn in the scramble/rewind cycle.
fn turns(t: f64) -> impl Iterator<Item = (Move, f64, f64, bool)> {
    let dur = 0.42;
    let tc = t.rem_euclid(2. * MOVES as f64 * dur + 1.2);
    let slot = (tc / dur).floor() as usize;
    let progress = ((tc - slot as f64 * dur) / dur / 0.7).min(1.);
    let ease = 1. - (1. - progress).powi(3);
    let (active, fraction) = if slot < MOVES {
        (slot, ease)
    } else if slot < MOVES * 2 {
        (MOVES * 2 - 1 - slot, 1. - ease)
    } else {
        (0, 0.)
    };
    moves()
        .iter()
        .copied()
        .take(active + 1)
        .enumerate()
        .filter_map(move |(i, m)| {
            let f = if i == active { fraction } else { 1. };
            if f <= 0. {
                return None;
            }
            let (s, c) = (m.angle * f).sin_cos();
            Some((m, s, c, i == active))
        })
}
fn latitudes(rings: usize, density: f64) -> impl Iterator<Item = (usize, V3)> {
    (0..=rings).flat_map(move |i| {
        let (sl, cl) = (-FRAC_PI_2 + i as f64 / rings as f64 * PI).sin_cos();
        let n = (cl.abs() * density).round().max(1.) as usize;
        (0..n).map(move |j| {
            let (s, c) = (j as f64 / n as f64 * TAU).sin_cos();
            (i, [cl * c, sl, cl * s])
        })
    })
}
pub(super) fn rubik(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let (rings, density, ink) = if compact {
        (4, 12., 1.9)
    } else {
        (9, 24., 1.05)
    };
    let proj = project(
        size,
        t * 0.55,
        0.35 + 0.1 * (t * 0.9).sin(),
        size * 0.5 * 0.82,
    );
    let scale = rs(size) * ink;
    let transforms: Vec<_> = turns(t).collect();
    latitudes(rings, density)
        .map(|(_, mut p)| {
            let mut active = false;
            for &(m, s, c, turning) in &transforms {
                if p[m.axis] < m.lo || p[m.axis] >= m.lo + 0.5 {
                    continue;
                }
                active |= turning;
                let [x, y, z] = p;
                p = match m.axis {
                    0 => [x, y * c - z * s, y * s + z * c],
                    1 => [x * c + z * s, y, -x * s + z * c],
                    _ => [x * c - y * s, x * s + y * c, z],
                };
            }
            let p = proj(p);
            let d = depth(p[2]);
            let a = if active { 1. } else { 0. };
            dot(
                p,
                (0.6 + 1.7 * d + 0.3 * a) * scale,
                0.62 - 0.54 * d - 0.14 * a,
                1.,
            )
        })
        .collect()
}
pub(super) fn wave(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let (rings, density, ink) = if compact { (5, 13., 1.6) } else { (9, 23., 1.) };
    let proj = project(size, t * 0.18, 0.38, 1.);
    let radius = size * 0.5 * 0.874;
    let scale = rs(size) * ink;
    let wave: Vec<_> = (0..=rings)
        .map(|i| {
            let i = i as f64;
            0.62 * (t * 2.1 - i * 0.52).sin() + 0.38 * (t * 1.27 + i * 0.83).sin()
        })
        .collect();
    latitudes(rings, density)
        .map(|(i, p)| {
            let w = wave[i];
            let p = proj(p.map(|v| v * radius * (0.88 + 0.105 * w)));
            let d = depth(p[2] / radius);
            let crest = w.max(0.);
            dot(
                p,
                (0.6 + 1.7 * d) * (1. + 0.4 * crest) * scale,
                0.66 - 0.56 * d - 0.1 * crest,
                1.,
            )
        })
        .collect()
}

pub(super) fn web(size: f64, t: f64, compact: bool) -> OrbFrame {
    let (count, signals, ink) = if compact { (8, 1, 1.52) } else { (41, 7, 0.95) };
    let proj = project(size, t * 0.12, 0.32, size * 0.5 * 0.8);
    let scale = rs(size);
    let (r0, r1) = (1.4 * ink, 1.8 * ink);
    let nodes: Vec<_> = (0..count)
        .map(|i| {
            let [x, y, z] = fib_dir(i, count);
            let i = i as f64;
            let p = [
                x + 0.6 * (noise(i * 0.31 + 9., t * 0.24) - 0.5),
                y + 0.6 * (noise(i * 0.53 + 27., t * 0.21) - 0.5),
                z + 0.6 * (noise(i * 0.77 + 55., t * 0.27) - 0.5),
            ];
            let len = length(p);
            p.map(|v| v / len)
        })
        .collect();
    let projected: Vec<_> = nodes.iter().copied().map(&proj).collect();
    let mut lines = Vec::with_capacity(count * 4);
    let mut dots = Vec::with_capacity(count + signals);
    for i in 0..count {
        let [x1, y1, z1] = projected[i];
        for j in (i + 1)..count {
            let dv = std::array::from_fn(|axis| nodes[i][axis] - nodes[j][axis]);
            let [x, y, z] = dv;
            let dist2 = x * x + y * y + z * z;
            if dist2 >= 0.72 * 0.72 {
                continue;
            }
            let [x2, y2, z2] = projected[j];
            lines.push(Line {
                x1,
                y1,
                x2,
                y2,
                white: 0.42,
                alpha: (1. - dist2.sqrt() / 0.72) * (0.3 + 0.55 * depth((z1 + z2) * 0.5)),
                width: (0.8 * scale).max(0.6),
            });
        }
        let d = depth(z1);
        let pulse = 1. + 0.25 * (t * 1.4 + i as f64 * 2.7).sin();
        dots.push(dot(
            projected[i],
            (r0 + r1 * d) * pulse * scale,
            0.55 - 0.45 * d,
            1.,
        ));
    }
    for s in 0..signals {
        let s = s as f64;
        let now = t * 0.55 + s * 7.31;
        let seg = now.floor();
        let (a, b) = (
            (hash(seg, s * 3.1 + 1.7) * count as f64) as usize,
            (hash(seg, s * 5.7 + 4.2) * count as f64) as usize,
        );
        if a == b {
            continue;
        }
        let p = std::array::from_fn(|k| lerp(nodes[a][k], nodes[b][k], frac(now)));
        let l = length(p).max(1e-6);
        let p = proj(p.map(|v| v / l));
        let d = depth(p[2]);
        dots.push(dot(p, (r0 * 1.5 + r1 * d) * scale, 0.05, 0.5 + 0.5 * d));
    }
    OrbFrame { dots, lines }
}

fn ghosts(
    count: usize,
    r: f64,
    scale: f64,
    proj: &impl Fn(V3) -> V3,
) -> impl Iterator<Item = Dot> + '_ {
    (0..count).map(move |i| {
        let p = proj(fib_dir(i, count).map(|v| v * r));
        dot(p, 0.8 * scale, 0.78, 0.1 + 0.22 * depth(p[2] / r))
    })
}

pub(super) fn braid(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let (n, count, ink) = if compact { (6, 17, 1.36) } else { (26, 75, 1.) };
    let proj = project(size, t * 0.4, 0.3, 1.);
    let rad = size * 0.5 * 0.76;
    let scale = rs(size);
    let mut dots = Vec::with_capacity(count + 3 * n);
    dots.extend(ghosts(count, rad, scale, &proj));
    for s in 0..3 {
        let phase = s as f64 / 3. * TAU;
        for i in 0..n {
            let u = (frac(i as f64 / n as f64 + t * 0.045) * 2. - 1.) * 0.96;
            let fade = ((1. - u.abs()) / 0.1).min(1.);
            let (sn, cs) = (u * PI * 3. + phase).sin_cos();
            let weave = 1. + 0.075 * (u * PI * 3. * 2. + phase * 2. + t * 0.8).sin();
            let rr = (1. - u * u).max(0.).sqrt() * rad * weave;
            let p = proj([cs * rr, u * rad * weave, sn * rr]);
            let d = depth(p[2] / rad);
            dots.push(dot(
                p,
                (1.2 + 1.8 * d) * scale * ink,
                0.55 - 0.45 * d,
                fade * (0.45 + 0.55 * d),
            ));
        }
    }
    dots
}

pub(super) fn ribbon(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let (count, lanes, segs, ink) = if compact {
        (8, 10, 20, 1.073)
    } else {
        (38, 12, 44, 0.85)
    };
    let (st, ct) = 0.55_f64.sin_cos();
    let r = size * 0.5 * 0.78;
    let scale = rs(size);
    let proj = project(size, 0., 0.3, 1.);
    let mut dots = Vec::with_capacity(count + lanes * segs);
    dots.extend(ghosts(count, r, scale, &proj));
    let mid = (lanes - 1) as f64 * 0.5;
    for lane in 0..lanes {
        let off = (lane as f64 - mid) * 0.075;
        let edge = (lane as f64 - mid).abs() / mid.max(1.);
        for k in 0..segs {
            let a = k as f64 / segs as f64 * TAU;
            let off = off
                + 0.16 * (a * 3. - t * 1.7 + lane as f64 * 0.22).sin()
                + 0.07 * (a * 5. + t * 1.1).sin();
            let (sa, ca) = a.sin_cos();
            let p = [ca, ct * sa - st * off, st * sa + ct * off];
            let len = length(p);
            let p = proj(p.map(|q| q / len * r));
            let d = depth(p[2] / r);
            dots.push(dot(
                p,
                (1.1 + 1.7 * d) * (1. - 0.25 * edge) * scale * ink,
                0.52 - 0.44 * d + 0.18 * edge,
                0.4 + 0.6 * d,
            ));
        }
    }
    dots
}

const OUTLINE: usize = 160;
fn polygon(f: f64, verts: &[V2], lengths: &[f64], total: f64) -> V2 {
    let mut target = f * total;
    let mut i = 0;
    while target > lengths[i] && i < verts.len() - 1 {
        target -= lengths[i];
        i += 1;
    }
    let f = (target / lengths[i]).min(1.);
    let a = verts[i];
    let b = verts[(i + 1) % verts.len()];
    [lerp(a[0], b[0], f), lerp(a[1], b[1], f)]
}
fn sampled_polygon(verts: &[V2]) -> [V2; OUTLINE] {
    let lengths: Vec<_> = verts
        .iter()
        .zip(verts.iter().cycle().skip(1))
        .map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1]))
        .collect();
    let total = lengths.iter().sum();
    std::array::from_fn(|i| polygon(i as f64 / OUTLINE as f64, verts, &lengths, total))
}
fn outlines() -> &'static [[V2; OUTLINE]; 3] {
    static SHAPES: OnceLock<[[V2; OUTLINE]; 3]> = OnceLock::new();
    SHAPES.get_or_init(|| {
        [
            std::array::from_fn(|i| {
                let (s, c) = (-FRAC_PI_2 + i as f64 / OUTLINE as f64 * TAU).sin_cos();
                [c * 0.24, s * 0.24]
            }),
            sampled_polygon(&[[0., -0.26], [0.24, 0.16], [-0.24, 0.16]]),
            sampled_polygon(&[
                [0., -0.2],
                [0.2, -0.2],
                [0.2, 0.2],
                [-0.2, 0.2],
                [-0.2, -0.2],
            ]),
        ]
    })
}
pub(super) fn morph(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let hold = 1.4;
    let duration = 0.9;
    let seg = hold + duration;
    let tc = t.rem_euclid(seg * 3.);
    let k = ((tc / seg) as usize).min(2);
    let local = tc - k as f64 * seg;
    let m = smooth(((local - hold) / duration).clamp(0., 1.));
    let spread = 1.45;
    let pts: [V2; OUTLINE] = std::array::from_fn(|i| {
        let a = outlines()[k][i];
        let b = outlines()[(k + 1) % 3][i];
        [lerp(a[0], b[0], m) * spread, lerp(a[1], b[1], m) * spread]
    });
    let len: [f64; OUTLINE] = std::array::from_fn(|i| {
        let a = pts[i];
        let b = pts[(i + 1) % OUTLINE];
        (b[0] - a[0]).hypot(b[1] - a[1])
    });
    let total: f64 = len.iter().sum();
    let (n, r0) = if compact {
        (18, 0.021231)
    } else {
        (24, 0.008295)
    };
    let radius = (r0 * 1.35 * spread * size).max(0.35);
    let pulse = 1. + 0.02 * (local * 3.1).sin();
    let (mut seg, mut acc) = (0, 0.);
    (0..n)
        .map(|i| {
            let target = i as f64 / n as f64 * total;
            while acc + len[seg] < target && seg < OUTLINE - 1 {
                acc += len[seg];
                seg += 1;
            }
            let a = pts[seg];
            let b = pts[(seg + 1) % OUTLINE];
            let f = if len[seg] != 0. {
                ((target - acc) / len[seg]).min(1.)
            } else {
                0.
            };
            let pos = [
                size * 0.5 + lerp(a[0], b[0], f) * pulse * size,
                size * 0.5 + lerp(a[1], b[1], f) * pulse * size,
                0.,
            ];
            dot(pos, radius, 0.1, 1.)
        })
        .collect()
}
