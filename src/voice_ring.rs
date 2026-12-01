//! Native Voice Ring, inspired by the MIT Voice Ring aura and aura-mono.
//! Audio and position are controlled by the host application.
use nsh_core::{
    canvas::{CanvasGradient, LineCap, Num, Path, PathOp},
    color::Rgba,
    element::Style,
    platform::Lifecycle,
    prelude::*,
    shader::Shader,
};
use std::{
    f32::consts::{PI, TAU},
    sync::OnceLock,
};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceRingProps {
    /// ring (spectrum, default) or mono (two shaded loops).
    pub variant: Prop<Option<SharedString>>,
    /// idle, listening, speaking, or processing. Defaults to idle.
    pub state: Prop<Option<SharedString>>,
    /// App-provided voice amplitude (0–1). Ignored in idle and processing.
    pub level: Prop<Option<f32>>,
    /// App-provided horizontal direction (−1 left, 1 right).
    pub direction: Prop<Option<f32>>,
    /// Optional CSS tint; blends with the spectrum or neutral tube.
    pub tint: Prop<Option<SharedString>>,
    /// Square layout size in points (default 240).
    pub size: Prop<Option<f32>>,
    /// Fit and center inside the caller's sized rectangle, without stretching.
    #[prop(default)]
    pub fill: Prop<bool>,
    /// Strength of the bloom, 0–1 (default 0.78).
    pub glow: Prop<Option<f32>>,
    /// Overall opacity, 0–1.
    pub strength: Prop<Option<f32>>,
    /// Motion speed multiplier (0.1–3).
    pub speed: Prop<Option<f32>>,
    /// Override appearance for a custom backdrop.
    pub dark_surface: Prop<Option<bool>>,
    /// auto/shader choose WGSL if available; canvas forces Rust Canvas.
    pub renderer: Prop<Option<SharedString>>,
    /// False hides the effect and suspends animation.
    pub active: Prop<Option<bool>>,
    /// Freezes autonomous motion; the meter can still change shape.
    pub paused: Prop<Option<bool>>,
    /// Fix the autonomous phase for reference frames.
    pub phase: Prop<Option<f32>>,
    /// Optional accessibility label; decorative if omitted.
    pub label: Prop<Option<SharedString>>,
    /// Inline style of the ring's own box.
    #[prop(default)]
    pub ring_style: Prop<Style>,
}

fn limit(v: Option<f32>, fallback: f32, lo: f32, hi: f32) -> f32 {
    v.filter(|v| v.is_finite())
        .unwrap_or(fallback)
        .clamp(lo, hi)
}
impl VoiceRingProps {
    fn mono(&self) -> bool {
        self.variant.get().as_deref() == Some("mono")
    }
    fn targets(&self) -> [f32; 3] {
        let state = self.state.get();
        let level = limit(self.level.get(), 0., 0., 1.);
        let direction = limit(self.direction.get(), 0., -1., 1.);
        match state.as_deref() {
            Some("listening") => [0.92 * level, 0., direction],
            Some("speaking") => [level, 0., direction],
            Some("processing") => [0., 1., 0.],
            _ => [0., 0., 0.],
        }
    }
    fn strength(&self) -> f32 {
        if !self.active.get().unwrap_or(true) {
            0.
        } else {
            limit(self.strength.get(), 1., 0., 1.)
        }
    }
    fn glow(&self) -> f32 {
        limit(self.glow.get(), 0.78, 0., 1.)
    }
    fn speed(&self) -> f32 {
        limit(self.speed.get(), 1., 0.1, 3.)
    }
    fn dark(&self) -> bool {
        self.dark_surface.get().unwrap_or_else(dark)
    }
    fn tint(&self) -> Rgba {
        self.tint
            .get()
            .and_then(|s| s.parse::<Hsla>().ok())
            .map(Rgba::from)
            .map(|c| Rgba { a: c.a * 0.67, ..c })
            .unwrap_or(Rgba {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 0.,
            })
    }
    fn fixed(&self) -> Option<f32> {
        if reduce_motion() {
            Some(0.)
        } else {
            self.phase
                .get()
                .filter(|x| x.is_finite())
                .map(|x| x.clamp(-1e5, 1e5))
        }
    }
    fn visible(&self) -> bool {
        self.strength() > 0. && lifecycle() != Lifecycle::Background
    }
    fn moving(&self) -> bool {
        self.visible() && self.fixed().is_none() && !self.paused.get().unwrap_or(false)
    }
    fn side(&self) -> Length {
        if self.fill.get() {
            relative(1.).into()
        } else {
            px(limit(self.size.get(), 240., 1., 4096.)).into()
        }
    }
}

fn program() -> Option<Shader> {
    static PROGRAM: OnceLock<Option<Shader>> = OnceLock::new();
    PROGRAM
        .get_or_init(|| Shader::compile(include_str!("voice_ring.wgsl")).ok())
        .clone()
}

fn meter(props: VoiceRingProps) -> Signal<[f32; 3]> {
    let out = signal(props.targets());
    let inputs = props.clone();
    let pending = computed(move || inputs.targets() != out.get());
    effect(move || {
        if !props.visible() {
            out.set(untracked(|| props.targets()));
            return;
        }
        if !pending.get() {
            return;
        }
        let inputs = props.clone();
        let task = spawn(async move {
            let mut last = next_frame().await;
            loop {
                let now = next_frame().await;
                let dt = now.saturating_duration_since(last).as_secs_f32().min(0.10);
                last = now;
                let target = inputs.targets();
                let base = out.get();
                let value = std::array::from_fn(|i| {
                    super::voice_dither::follow(
                        base[i],
                        target[i],
                        dt,
                        [0.065, 0.24, 0.16][i],
                        [0.18, 0.26, 0.16][i],
                    )
                });
                out.set(value);
                if value == target {
                    break;
                }
            }
        });
        cleanup(move || task.cancel());
    });
    out
}

/// A transparent voice-reactive ring, exposed to Rust by `voice_ring()`.
#[component]
pub fn VoiceRing(props: VoiceRingProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let levels = meter(props.clone());
    let program = program();
    let capable = program.is_some();
    let choose = props.clone();
    let gpu = props.clone();
    let cpu = props.clone();
    let h = props.clone();
    let w = props.clone();
    let label = props.label;
    view()
        .w(move || w.side())
        .h(move || h.side())
        .flex_none()
        .inline_style(props.ring_style)
        .pointer_events(PointerEvents::None)
        .role(AccessibilityRole::Image)
        .accessible(move || label.get().is_some())
        .optional_label(label)
        .accessibility_elements_hidden(move || label.get().is_none())
        .child(
            when(
                move || {
                    capable
                        && shaders_available()
                        && choose.renderer.get().as_deref() != Some("canvas")
                },
                move || gpu_view(gpu.clone(), program.as_ref().unwrap().clone(), levels),
            )
            .otherwise(move || cpu_view(cpu.clone(), levels)),
        )
}
fn gpu_view(props: VoiceRingProps, program: Shader, levels: Signal<[f32; 3]>) -> impl IntoElement {
    let p = props.clone();
    let mono = props.clone();
    let fixed = props.clone();
    let phase = props.clone();
    let speed = props.clone();
    let dark = props.clone();
    let glow = props.clone();
    let tint = props.clone();
    use super::{rgba, scalar};
    shader()
        .size_full()
        .source(program)
        .paused(move || !props.moving())
        .uniform("level", move || scalar(levels.get()[0]))
        .uniform("processing", move || scalar(levels.get()[1]))
        .uniform("direction", move || scalar(levels.get()[2]))
        .uniform("mono", move || scalar(mono.mono() as u8 as f32))
        .uniform("time_fixed", move || {
            scalar(fixed.fixed().is_some() as u8 as f32)
        })
        .uniform("phase", move || scalar(phase.fixed().unwrap_or(0.)))
        .uniform("speed", move || scalar(speed.speed()))
        .uniform("dark", move || scalar(dark.dark() as u8 as f32))
        .uniform("glow", move || scalar(glow.glow()))
        .uniform("strength", move || scalar(p.strength()))
        .uniform("tint", move || rgba(tint.tint()))
}

#[derive(Clone, Copy)]
struct Frame {
    t: f32,
    level: f32,
    proc: f32,
    dir: f32,
    mono: bool,
    dark: bool,
    tint: Rgba,
    glow: f32,
    strength: f32,
}

const SAMPLES: usize = 96;
struct Lane {
    tilt_sin: f32,
    tilt_cos: f32,
    yaw: [f32; 2],
    extra: [f32; 2],
    radius: f32,
}
#[derive(Clone, Copy)]
struct Ray {
    xy: [f32; 2],
    base_shape: f32,
    extra: [f32; 2],
    lean: f32,
}
impl Lane {
    // Parameters that depend only on time and lane, not the sampled angle.
    fn new(k: usize, f: Frame) -> Self {
        let kf = k as f32;
        let sign = if k % 2 == 0 { 1. } else { -1. };
        let (tip, dir, base) = if f.mono {
            (
                (0.16 + 1.02 * f.level) * (1. + 0.19 * (0.43 * f.t + kf * 2.399).sin()),
                kf * 1.74 + sign * 0.48 * f.t + 0.22 * (0.5 * f.t + kf).sin(),
                0.49 * (1. - 0.034 * kf),
            )
        } else {
            (
                (0.23 + 0.075 * kf + 0.065 * (0.44 * f.t + kf * 1.3).sin())
                    * (0.85 + 0.35 * f.level),
                kf * 2.399 + sign * (0.14 + 0.014 * kf) * f.t,
                0.56 * (1. + 0.016 * (kf - 2.5)),
            )
        };
        let (tilt_sin, tilt_cos) = tip.sin_cos();
        let (sn, cs) = dir.sin_cos();
        Self {
            tilt_sin,
            tilt_cos,
            yaw: [cs, sn],
            extra: if f.mono {
                [0.08 * f.level * cs, 0.08 * f.level * sn]
            } else {
                [0.; 2]
            },
            radius: base * (1. + if f.mono { 0.10 } else { 0.18 } * f.level) * (1. - 0.06 * f.proc),
        }
    }
    fn project(&self, ray: Ray) -> [f32; 2] {
        let along = dot(self.yaw, ray.xy);
        let z = self.tilt_sin * along;
        let shape = ray.base_shape + dot(self.extra, ray.extra);
        let r = self.radius * shape * ray.lean * self.tilt_cos
            / (self.tilt_cos * self.tilt_cos + z * z).sqrt();
        [r, z]
    }
}
fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

impl Ray {
    fn new(a: f32, f: Frame, xy: [f32; 2]) -> Self {
        let base_shape = 1.
            + (0.018 + 0.125 * f.level) * (2. * a - 0.55 * f.t).cos()
            + (0.013 + 0.09 * f.level) * (3. * a + 0.83 * f.t).sin()
            + (0.004 + 0.03 * f.level) * (5. * a - 1.14 * f.t).cos();
        let (s, c) = if f.mono {
            (3. * a - 0.58 * f.t).sin_cos()
        } else {
            (0., 0.)
        };
        Self {
            xy,
            base_shape,
            extra: [s, c],
            lean: 1. + 0.08 * f.level * f.dir * xy[0],
        }
    }
}
fn angle(i: usize) -> f32 {
    i as f32 * TAU / SAMPLES as f32
}
fn rays(f: Frame) -> [Ray; SAMPLES] {
    static UNIT: OnceLock<[[f32; 2]; SAMPLES]> = OnceLock::new();
    let unit = UNIT.get_or_init(|| {
        std::array::from_fn(|i| {
            let (s, c) = angle(i).sin_cos();
            [c, s]
        })
    });
    std::array::from_fn(|i| Ray::new(angle(i), f, unit[i]))
}
#[cfg(test)]
fn curve(a: f32, k: usize, f: Frame) -> [f32; 2] {
    let (s, c) = a.sin_cos();
    Lane::new(k, f).project(Ray::new(a, f, [c, s]))
}
const STOPS: [(f32, [f32; 3]); 6] = [
    (0., [1., 0.59, 0.35]),
    (0.24, [1., 0.32, 0.65]),
    (0.43, [0.69, 0.29, 1.]),
    (0.74, [0.23, 0.52, 1.]),
    (0.87, [0.69, 0.29, 1.]),
    (1., [1., 0.59, 0.35]),
];
fn spectrum(x: f32) -> [f32; 3] {
    let x = x.rem_euclid(1.);
    for w in STOPS.windows(2) {
        let [(a, c), (b, d)] = [w[0], w[1]];
        if x <= b {
            return std::array::from_fn(|i| super::mix(c[i], d[i], (x - a) / (b - a)));
        }
    }
    STOPS[0].1
}
fn ink(a: f32, f: Frame, whiten: f32, opacity: f32, depth: f32) -> Hsla {
    let mut c = if f.mono {
        let light = 0.55 + 0.45 * (a - 3.95).cos();
        let gray = if f.dark {
            0.32 + 0.50 * light
        } else {
            0.27 + 0.27 * light
        };
        [gray * (0.84 + 0.25 * depth); 3]
    } else {
        let x = spectrum((a + PI * 0.5 + 0.35 + 0.33 * (f.t * 0.32).sin()) / TAU);
        let y = spectrum((a + PI * 0.5 - f.t * 2.6) / TAU);
        std::array::from_fn(|i| super::mix(x[i], y[i], f.proc))
    };
    for (i, v) in [f.tint.r, f.tint.g, f.tint.b].into_iter().enumerate() {
        c[i] = super::mix(
            super::mix(c[i], v, f.tint.a * if f.mono { 0.68 } else { 1. }),
            1.,
            whiten,
        );
    }
    Rgba {
        r: c[0],
        g: c[1],
        b: c[2],
        a: opacity.clamp(0., 1.) * f.strength,
    }
    .to_hsla()
}

fn highlight(a: f32, f: Frame) -> f32 {
    super::mix(
        (a - 2.3 - 0.24 * (f.t * 0.63).sin()).cos().max(0.).powi(14),
        (a - f.t * 2.6).cos().max(0.).powi(12),
        f.proc,
    )
}
fn screen_point(ray: Ray, rz: [f32; 2], cx: f32, cy: f32, half: f32) -> [f32; 2] {
    [cx + rz[0] * half * ray.xy[0], cy + rz[0] * half * ray.xy[1]]
}
fn closed_path(points: &[[f32; 2]; SAMPLES]) -> Path {
    let mut path = Vec::with_capacity(SAMPLES + 1);
    for (i, &[x, y]) in points.iter().enumerate() {
        let (x, y) = (Num::Const(x), Num::Const(y));
        path.push(if i == 0 {
            PathOp::MoveTo(x, y)
        } else {
            PathOp::LineTo(x, y)
        });
    }
    path.push(PathOp::Close);
    path.into()
}
fn paint(s: Size<Points>, f: Frame) -> Painter {
    let edge = s.width.0.min(s.height.0);
    if edge <= 1. || !edge.is_finite() || f.strength <= 0. {
        return Painter::new();
    }
    let half = edge * 0.5;
    let cx = s.width.0 * 0.5 + half * (0.05 + 0.21 * f.level) * f.dir;
    let cy = s.height.0 * 0.5;
    let mut p = Painter::new();
    let rays = rays(f);
    let frame_points = |lane: &Lane| rays.map(|r| screen_point(r, lane.project(r), cx, cy, half));
    if !f.mono {
        // AppKit emulates each conic stroke with hundreds of clipped wedges.
        // Batch all lanes in each short angular sector, and use the native
        // linear gradient between neighboring spectrum values instead.
        const SECTORS: usize = 16;
        const STEPS: usize = SAMPLES / SECTORS;
        let points: [[[f32; 2]; SAMPLES]; 6] =
            std::array::from_fn(|k| frame_points(&Lane::new(k, f)));
        let paths: [Path; SECTORS] = std::array::from_fn(|sector| {
            let mut ops = Vec::with_capacity(6 * (STEPS + 1));
            for lane in &points {
                for j in 0..=STEPS {
                    let [x, y] = lane[(sector * STEPS + j) % SAMPLES];
                    let (x, y) = (Num::Const(x), Num::Const(y));
                    ops.push(if j == 0 {
                        PathOp::MoveTo(x, y)
                    } else {
                        PathOp::LineTo(x, y)
                    });
                }
            }
            ops.into()
        });
        // Paint a soft halo with small, overlapping native radial fills.
        // It costs 24 draws, and unlike wide clipped strokes it has no
        // hard outer silhouettes or angular seams.
        if f.glow > 0. {
            let radius = (edge * 0.11).max(2.);
            for i in (0..SAMPLES).step_by(4) {
                let [x, y] = points[2][i];
                let center = point(px(x), px(y));
                let a = angle(i);
                let opacity =
                    f.glow * (0.17 + 0.11 * highlight(a, f)) * if f.dark { 1. } else { 0.60 };
                let g = CanvasGradient::radial(center, px(0.), center, px(radius))
                    .add_color_stop(Percentage(0.), ink(a, f, 0., opacity, 0.5))
                    .add_color_stop(Percentage(0.50), ink(a, f, 0., opacity * 0.37, 0.5))
                    .add_color_stop(Percentage(1.), ink(a, f, 0., 0., 0.5));
                p = p.fill_style(g).fill_rect(
                    px(x - radius),
                    px(y - radius),
                    px(2. * radius),
                    px(2. * radius),
                );
            }
        }
        let opacity = 0.86 + 0.08 * f.level + 0.04 * f.proc;
        let stop = |a| {
            let whiten = (0.36 + 0.40 * highlight(a, f)) * if f.dark { 1. } else { 0.55 };
            ink(a, f, whiten, opacity, 0.5)
        };
        p = p.line_width(px((edge * (0.009 + 0.003 * f.level)).max(0.65)));
        for (sector, path) in paths.iter().enumerate() {
            let start = sector * STEPS;
            let end = start + STEPS;
            let [x, y] = points[2][start];
            let [u, v] = points[2][end % SAMPLES];
            let gradient = CanvasGradient::linear(point(px(x), px(y)), point(px(u), px(v)))
                .add_color_stop(Percentage(0.), stop(angle(start)))
                .add_color_stop(Percentage(1.), stop(angle(end)));
            p = p.stroke_style(gradient).stroke_path(path);
        }
        return p;
    }
    // Short depth runs preserve the order at crossings. A continuous gradient
    // within each run, with endpoints shared between runs, avoids hard seams.
    let mut runs = Vec::with_capacity(48);
    let mut back_paths = Vec::with_capacity(2);
    for k in 0..2 {
        let lane = Lane::new(k, f);
        let values = rays.map(|r| lane.project(r));
        let vertices: [[f32; 2]; SAMPLES] =
            std::array::from_fn(|i| screen_point(rays[i], values[i], cx, cy, half));
        if f.glow > 0. {
            back_paths.push(closed_path(&vertices));
        }
        for i in 0..24 {
            let mut pts = Vec::with_capacity(5);
            let mut ends = [(point(px(0.), px(0.)), 0., 0.); 2];
            for j in 0..=4 {
                let sample = i * 4 + j;
                let ix = sample % SAMPLES;
                let a = angle(sample);
                let z = values[ix][1];
                let [x, y] = vertices[ix];
                if j == 0 || j == 4 {
                    ends[j / 4] = (point(px(x), px(y)), a, 0.5 + 0.5 * z);
                }
                pts.push(if j == 0 {
                    PathOp::MoveTo(Num::Const(x), Num::Const(y))
                } else {
                    PathOp::LineTo(Num::Const(x), Num::Const(y))
                });
            }
            let z = 0.5 + 0.5 * values[i * 4 + 2][1];
            runs.push((z, ends, Path::from(pts)));
        }
    }
    runs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    if f.glow > 0. {
        p = p.line_width(px((edge * 0.035).max(2.))).stroke_color(ink(
            0.,
            f,
            0.,
            0.09 * f.glow,
            0.5,
        ));
        for path in &back_paths {
            p = p.stroke_path(path);
        }
    }
    p = p.line_cap(LineCap::Butt);
    for (z, [(start, a, za), (end, b, zb)], path) in runs {
        let gradient = CanvasGradient::linear(start, end)
            .add_color_stop(Percentage(0.), ink(a, f, 0., 0.66 + 0.32 * za, za))
            .add_color_stop(Percentage(1.), ink(b, f, 0., 0.66 + 0.32 * zb, zb));
        p = p
            .line_width(px((edge * (0.009 + 0.003 * z)).max(0.65)))
            .stroke_style(gradient)
            .stroke_path(&path);
    }
    p
}

fn cpu_view(props: VoiceRingProps, levels: Signal<[f32; 3]>) -> impl IntoElement {
    let t = signal(0_f32);
    let area = signal(size(px(0.), px(0.)));
    let clock = props.clone();
    effect(move || {
        if !clock.moving() {
            return;
        }
        let task = spawn(async move {
            let mut last = next_frame().await;
            loop {
                let now = next_frame().await;
                let dt = now.saturating_duration_since(last).as_secs_f32();
                if dt < 1. / 31. {
                    continue;
                }
                last = now;
                t.update(|t| *t += dt.min(0.1));
            }
        });
        cleanup(move || task.cancel());
    });
    canvas(move || {
        let [level, proc, dir] = levels.get();
        paint(
            area.get(),
            Frame {
                t: props.fixed().unwrap_or_else(|| t.get()) * props.speed(),
                level,
                proc,
                dir,
                mono: props.mono(),
                dark: props.dark(),
                tint: props.tint(),
                glow: props.glow(),
                strength: props.strength(),
            },
        )
    })
    .size_full()
    .on_layout(move |b: &Bounds<Points>| area.set(b.size))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shader_compiles_and_shapes_are_bounded() {
        assert!(program().is_some());
        for mono in [false, true] {
            let f = Frame {
                t: 2.,
                level: 0.8,
                proc: 0.,
                dir: 0.,
                mono,
                dark: true,
                tint: Rgba {
                    r: 0.,
                    g: 0.,
                    b: 0.,
                    a: 0.,
                },
                glow: 0.78,
                strength: 1.,
            };
            for k in 0..if mono { 2 } else { 6 } {
                for n in 0..=96 {
                    let [r, z] = curve(TAU * n as f32 / 96., k, f);
                    assert!(r > 0.1 && r < 0.95 && z.abs() < 1.);
                }
            }
            let drawing = paint(size(px(240.), px(195.)), f).finish();
            use nsh_core::canvas::{CanvasOp, GradientShape, Paint};
            assert!(!drawing.ops.is_empty());
            assert!(
                drawing
                    .ops
                    .iter()
                    .all(|op| !matches!(op, CanvasOp::StrokeStyle(Paint::Gradient(g))
                    if matches!(g.shape,GradientShape::Conic{..})))
            );
            assert!(
                drawing
                    .ops
                    .iter()
                    .any(|op| matches!(op,CanvasOp::StrokeStyle(Paint::Gradient(g))
                    if matches!(g.shape,GradientShape::Linear{..})))
            );
        }
    }
}
