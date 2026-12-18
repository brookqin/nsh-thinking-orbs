//! Native, pointer-transparent border lighting for caller-owned surfaces.
use nsh_core::{
    canvas::{CanvasGradient, LineCap, Num, Path, PathOp},
    color::Rgba,
    element::{ShaderErrorEvent, Style},
    platform::Lifecycle,
    prelude::*,
    shader::Shader,
};
use std::{
    f32::consts::{FRAC_PI_2, PI, TAU},
    sync::OnceLock,
};

#[derive(Debug, Clone, PartialEq, Props)]
pub struct BorderBeamProps {
    /// md (default), sm, line, pulse-inner, or pulse-outside.
    pub size: Prop<Option<SharedString>>,
    /// colorful (default), mono, ocean, or sunset.
    pub color_variant: Prop<Option<SharedString>>,
    /// Match the parent corner radius in points; defaults to 16.
    pub border_radius: Prop<Option<f32>>,
    /// Seconds per lap or breath (default 4.0 / 2.3).
    pub duration: Prop<Option<f32>>,
    /// Effect opacity (0–1).
    pub strength: Prop<Option<f32>>,
    /// Extra drawing area outside the parent. Defaults to 14 for pulse-outside, otherwise 0.
    pub outset: Prop<Option<f32>>,
    /// Pause motion in place when false.
    pub active: Prop<Option<bool>>,
    /// Pass false when the caller knows its surface is outside the viewport.
    pub visible: Prop<Option<bool>>,
    /// Freeze at the given time in seconds.
    pub phase: Prop<Option<f32>>,
    /// auto, dark, or light. Use the actual caller surface when it differs from the system.
    pub theme: Prop<Option<SharedString>>,
    /// auto/shader prefer WGSL with a Canvas fallback; canvas forces the fallback.
    pub renderer: Prop<Option<SharedString>>,
    /// Optional style override for the overlay, not the underlying surface.
    #[prop(default)]
    pub beam_style: Prop<Style>,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Medium,
    Small,
    Line,
    Inner,
    Outer,
}
impl Mode {
    fn pulse(self) -> bool {
        matches!(self, Self::Inner | Self::Outer)
    }
    fn beam(self) -> [f32; 3] {
        // Tail length (fraction of a lap), halo reach, and half stroke width, in points.
        match self {
            Self::Medium => [0.31, 12., 0.85],
            Self::Small => [0.43, 6.5, 0.74],
            Self::Line => [0.56, 13., 0.78],
            Self::Inner => [1., 13., 0.83],
            Self::Outer => [1., 12., 0.74],
        }
    }
}
fn bounded(value: Option<f32>, default: f32, lo: f32, hi: f32) -> f32 {
    value
        .filter(|v| v.is_finite())
        .unwrap_or(default)
        .clamp(lo, hi)
}
impl BorderBeamProps {
    fn mode(&self) -> Mode {
        match self.size.get().as_deref() {
            Some("sm") => Mode::Small,
            Some("line") => Mode::Line,
            Some("pulse-inner") => Mode::Inner,
            Some("pulse-outside") => Mode::Outer,
            _ => Mode::Medium,
        }
    }
    fn radius(&self) -> f32 {
        bounded(self.border_radius.get(), 16., 0., 2048.)
    }
    fn outset(&self) -> f32 {
        bounded(
            self.outset.get(),
            if self.mode() == Mode::Outer { 14. } else { 0. },
            0.,
            64.,
        )
    }
    fn duration(&self) -> f32 {
        bounded(
            self.duration.get(),
            if self.mode().pulse() { 2.3 } else { 4. },
            0.25,
            60.,
        )
    }
    fn strength(&self) -> f32 {
        if self.visible.get() == Some(false) {
            0.
        } else {
            bounded(self.strength.get(), 1., 0., 1.)
        }
    }
    fn fixed(&self) -> Option<f32> {
        self.phase
            .get()
            .filter(|t| t.is_finite())
            .or_else(|| reduce_motion().then_some(0.))
    }
    fn running(&self) -> bool {
        self.active.get() != Some(false)
            && self.fixed().is_none()
            && self.strength() > 0.
            && lifecycle() != Lifecycle::Background
    }
    fn dark(&self) -> bool {
        match self.theme.get().as_deref() {
            Some("dark") => true,
            Some("light") => false,
            _ => dark(),
        }
    }
    fn palette(&self) -> [Rgba; 3] {
        let dark = self.dark();
        let colors = match self.color_variant.get().as_deref() {
            Some("mono") if dark => [[0.83, 0.88, 1.], [0.92, 0.95, 1.], [0.65, 0.72, 0.87]],
            Some("mono") => [[0.24, 0.28, 0.38], [0.44, 0.51, 0.60], [0.21, 0.24, 0.34]],
            Some("ocean") => [[0.07, 0.81, 0.97], [0.28, 0.39, 1.], [0.60, 0.30, 0.99]],
            Some("sunset") => [[1., 0.29, 0.50], [1., 0.58, 0.27], [1., 0.79, 0.32]],
            _ => [[0.42, 0.35, 1.], [1., 0.28, 0.66], [0.12, 0.87, 0.89]],
        };
        colors.map(|[r, g, b]| Rgba { r, g, b, a: 1. })
    }
}
fn program() -> Option<Shader> {
    static PROGRAM: OnceLock<Option<Shader>> = OnceLock::new();
    PROGRAM
        .get_or_init(|| Shader::compile(include_str!("border_beam.wgsl")).ok())
        .clone()
}

/// Draw light around an existing layout box without wrapping, clipping, or intercepting input.
/// Put the beam last in a sized parent and match `borderRadius` to the parent.
///
/// ```no_run
/// use nsh_core::prelude::*;
/// use nsh_thinking_orbs::border_beam;
/// fn card() -> impl IntoElement {
///     view().w(px(240.)).h(px(80.)).rounded(px(16.))
///         .child(border_beam().border_radius(Some(16.)))
/// }
/// ```
#[component]
pub fn BorderBeam(props: BorderBeamProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let program = program();
    let is_compiled = program.is_some();
    let failed = signal(false);
    let choose = props.clone();
    let wgsl = props.clone();
    let canvas = props.clone();
    let edge = props.clone();
    let inset = computed(move || Length::from(px(-edge.outset())));
    view()
        .absolute()
        .top(inset)
        .right(inset)
        .bottom(inset)
        .left(inset)
        .inline_style(props.beam_style)
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            when(
                move || {
                    is_compiled
                        && !failed.get()
                        && shaders_available()
                        && choose.renderer.get().as_deref() != Some("canvas")
                },
                move || gpu(wgsl.clone(), program.as_ref().unwrap().clone(), failed),
            )
            .otherwise(move || cpu(canvas.clone())),
        )
}
fn gpu(props: BorderBeamProps, program: Shader, failed: Signal<bool>) -> impl IntoElement {
    let timing = props.clone();
    let shape = props.clone();
    let profile = props.clone();
    let p0 = props.clone();
    let p1 = props.clone();
    let p2 = props.clone();
    shader()
        .size_full()
        .source(program)
        .on_error(move |_: &ShaderErrorEvent| failed.set(true))
        .paused(move || !props.running())
        .uniform("timing", move || {
            [
                timing.fixed().unwrap_or(-1.),
                timing.fixed().is_some() as u8 as f32,
                timing.duration(),
                timing.strength(),
            ]
        })
        .uniform("shape", move || {
            [
                shape.radius(),
                shape.outset(),
                shape.mode() as u8 as f32,
                shape.dark() as u8 as f32,
            ]
        })
        .uniform("profile", move || profile.mode().beam())
        .uniform("ink0", move || super::rgba(p0.palette()[0]))
        .uniform("ink1", move || super::rgba(p1.palette()[1]))
        .uniform("ink2", move || super::rgba(p2.palette()[2]))
}
fn cpu(props: BorderBeamProps) -> impl IntoElement {
    let time = signal(0_f32);
    let area = signal(size(px(0.), px(0.)));
    let clock = props.clone();
    effect(move || {
        if !clock.running() {
            return;
        }
        let task = spawn(async move {
            let mut last = next_frame().await;
            loop {
                let next = next_frame().await;
                let dt = next.saturating_duration_since(last).as_secs_f32().min(0.1);
                last = next;
                time.update(|t| *t += dt);
            }
        });
        cleanup(move || task.cancel());
    });
    canvas(move || {
        let s = area.get();
        let mode = props.mode();
        let Some(path) = Track::new(
            s.width.0,
            s.height.0,
            props.outset(),
            props.radius(),
            mode == Mode::Line,
        ) else {
            return Painter::new();
        };
        let phase = props.fixed().unwrap_or_else(|| time.get()) / props.duration();
        paint(
            path,
            mode,
            phase,
            props.strength(),
            props.dark(),
            props.palette(),
        )
    })
    .size_full()
    .on_layout(move |box_: &Bounds<Points>| area.set(box_.size))
}

#[derive(Clone, Copy)]
struct Track {
    origin: [f32; 2],
    half: [f32; 2],
    radius: f32,
    line: bool,
}
impl Track {
    fn new(w: f32, h: f32, outset: f32, radius: f32, line: bool) -> Option<Self> {
        let half = [0.5 * w - outset - 0.9, 0.5 * h - outset - 0.9];
        let limit = half[0].min(half[1]);
        if !w.is_finite() || !h.is_finite() || limit <= 0.5 {
            return None;
        }
        Some(Self {
            origin: [0.5 * w, 0.5 * h],
            half,
            radius: (radius - 0.9).clamp(0., limit),
            line,
        })
    }
    fn segments(self) -> [f32; 4] {
        let [x, y] = self.half;
        let r = self.radius;
        let a = r * FRAC_PI_2;
        [
            2. * (x - r),
            2. * (y - r),
            a,
            2. * (2. * (x + y - 2. * r) + 2. * a),
        ]
    }
    fn len(self) -> f32 {
        if self.line {
            (self.half[0] - self.radius) * 2.
        } else {
            self.segments()[3]
        }
    }
    fn at(self, distance: f32, offset: f32) -> [f32; 2] {
        let [x, y] = self.half;
        if self.line {
            return [
                self.origin[0] - (x - self.radius) + distance.clamp(0., self.len()),
                self.origin[1] + y + offset,
            ];
        }
        let [w, h, arc, total] = self.segments();
        let mut d = distance.rem_euclid(total);
        let cx = x - self.radius;
        let cy = y - self.radius;
        let r = (self.radius + offset).max(0.);
        let corner = |x, y, start: f32, dist: f32| {
            let (s, c) = (start + dist / self.radius).sin_cos();
            [x + r * c, y + r * s]
        };
        let mut result = [-cx + d, -y - offset];
        for (n, span) in [w, arc, h, arc, w, arc, h, arc].into_iter().enumerate() {
            if d < span {
                result = match n {
                    0 => [-cx + d, -y - offset],
                    1 => corner(cx, -cy, -FRAC_PI_2, d),
                    2 => [x + offset, -cy + d],
                    3 => corner(cx, cy, 0., d),
                    4 => [cx - d, y + offset],
                    5 => corner(-cx, cy, FRAC_PI_2, d),
                    6 => [-x - offset, cy - d],
                    _ => corner(-cx, -cy, PI, d),
                };
                break;
            }
            d -= span;
        }
        [self.origin[0] + result[0], self.origin[1] + result[1]]
    }
}
fn peak(mode: Mode, progress: f32, phase: f32) -> f32 {
    if mode.pulse() {
        return (0.55 + 0.45 * (TAU * (phase - 0.13)).cos())
            * (0.68 + 0.32 * (TAU * (progress - phase * 0.24)).cos());
    }
    let head = if mode == Mode::Line {
        0.5 - 0.44 * (TAU * phase).cos()
    } else {
        (phase + 0.16).rem_euclid(1.)
    };
    let d = progress - head;
    let d = if mode == Mode::Line {
        d
    } else {
        (d + 0.5).rem_euclid(1.) - 0.5
    };
    let d = if mode == Mode::Line {
        d.abs()
    } else {
        if d > 0. { d * 2.2 } else { -d }
    };
    let end = if mode == Mode::Line {
        let t = (progress.min(1. - progress) / 0.035).clamp(0., 1.);
        t * t * (3. - 2. * t)
    } else {
        1.
    };
    (1. - d / mode.beam()[0]).clamp(0., 1.).powi(3) * end
}
fn ink(palette: [Rgba; 3], t: f32, dark: bool, hot: bool, alpha: f32) -> Rgba {
    let x = t.rem_euclid(1.) * 3.;
    let i = x.floor() as usize;
    let a = palette[i];
    let b = palette[(i + 1) % 3];
    let tint = if hot {
        if dark { 0.46 } else { 0.16 }
    } else {
        0.
    };
    let channel = |a, b| super::mix(super::mix(a, b, x.fract()), 1., tint);
    Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha.clamp(0., 1.),
    }
}
fn paint(
    track: Track,
    mode: Mode,
    phase: f32,
    strength: f32,
    dark: bool,
    palette: [Rgba; 3],
) -> Painter {
    if strength <= 0. {
        return Painter::new();
    }
    let [_, glow, core] = mode.beam();
    let reach = glow.min(track.half[0].min(track.half[1]) * 0.65);
    let length = track.len();
    if length <= 0.5 {
        return Painter::new();
    }
    let segments = (length / 10.).ceil().clamp(20., 72.) as usize;
    let segment = length / segments as f32;
    let paint_path = |start, end, offset| {
        let ops: Vec<_> = (0..=4)
            .map(|i| {
                let [x, y] = track.at(super::mix(start, end, i as f32 / 4.), offset);
                let (x, y) = (Num::Const(x), Num::Const(y));
                if i == 0 {
                    PathOp::MoveTo(x, y)
                } else {
                    PathOp::LineTo(x, y)
                }
            })
            .collect();
        Path::from(ops)
    };
    let mut p = Painter::new().line_cap(LineCap::Butt);
    // Bounded, short paths. Draw each halo band before the next to avoid covering the hot core.
    for (spread, opacity, hot) in [
        (0.90, 0.035, false),
        (0.57, 0.065, false),
        (0.31, 0.16, false),
        (0., 0.92, true),
    ] {
        for i in 0..segments {
            let from = i as f32 / segments as f32;
            let to = (i + 1) as f32 / segments as f32;
            let low = peak(mode, from, phase);
            let high = peak(mode, to, phase);
            if low.max(high) * strength < 0.012 {
                continue;
            }
            let side = match mode {
                Mode::Inner | Mode::Line => -1.,
                Mode::Outer => 1.,
                _ => 0.,
            };
            let spread = spread * reach;
            let offset = side * (spread * 0.43 + if hot { core * 0.55 } else { 0. });
            let width = if hot {
                2. * core
            } else {
                if side != 0. { spread } else { spread * 1.65 }
            };
            let color = |progress, intensity| {
                ink(
                    palette,
                    progress + phase * 0.22,
                    dark,
                    hot,
                    strength * opacity * intensity * if !hot && !dark { 0.75 } else { 1. },
                )
            };
            let start = segment * i as f32;
            let end = segment * (i + 1) as f32;
            let [x, y] = track.at(start, offset);
            let [u, v] = track.at(end, offset);
            let gradient = CanvasGradient::linear(point(px(x), px(y)), point(px(u), px(v)))
                .add_color_stop(Percentage(0.), color(from, low))
                .add_color_stop(Percentage(1.), color(to, high));
            p = p
                .line_width(px(width))
                .stroke_style(gradient)
                .stroke_path(&paint_path(start, end, offset));
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgsl_compiles() {
        Shader::compile(include_str!("border_beam.wgsl")).unwrap();
    }

    #[test]
    fn track_is_continuous_and_moves_clockwise_at_constant_speed() {
        for (w, h, r) in [
            (250., 90., 16.),
            (110., 40., 0.),
            (80., 30., 1000.),
            (40., 100., 1000.),
        ] {
            let track = Track::new(w, h, 0., r, false).unwrap();
            assert_eq!(track.at(0., 0.), track.at(track.len(), 0.));
            let step = track.len() / 1000.;
            for i in 0..1000 {
                let a = track.at(i as f32 * step, 0.);
                let b = track.at((i + 1) as f32 * step, 0.);
                assert!((b[0] - a[0]).hypot(b[1] - a[1]) <= step + 0.001);
            }
        }
        assert!(Track::new(0., 100., 14., 16., false).is_none());
        let line = Track::new(250., 90., 0., 16., true).unwrap();
        assert_eq!(line.at(-1., 0.), line.at(0., 0.));
        assert_eq!(line.at(0., 0.)[1], line.at(line.len(), 0.)[1]);
        assert!(line.at(line.len(), 0.)[0] > line.at(0., 0.)[0]);
        assert!((line.len() - 2. * (line.half[0] - line.radius)).abs() < 0.001);
        assert_eq!(peak(Mode::Line, 0., 0.), 0.);
        assert_eq!(peak(Mode::Line, 1., 0.5), 0.);
    }

    #[test]
    fn beam_wraps_and_canvas_is_empty_at_zero_strength() {
        for mode in [
            Mode::Medium,
            Mode::Small,
            Mode::Line,
            Mode::Inner,
            Mode::Outer,
        ] {
            assert!(peak(mode, 0.25, 0.4) >= 0.);
            let track = Track::new(240., 80., 0., 16., mode == Mode::Line).unwrap();
            let color = Rgba {
                r: 1.,
                g: 0.,
                b: 0.,
                a: 1.,
            };
            assert!(
                paint(track, mode, 0.4, 0., true, [color; 3])
                    .finish()
                    .ops
                    .is_empty()
            );
            let ops = paint(track, mode, 0.4, 1., true, [color; 3]).finish().ops;
            assert!(
                ops.iter()
                    .any(|op| matches!(op, nsh_core::canvas::CanvasOp::Stroke(Some(_))))
            );
        }
        assert!((peak(Mode::Medium, 0., 0.83) - peak(Mode::Medium, 1., 0.83)).abs() < 1e-5);
        assert!(peak(Mode::Inner, 0.25, 0.13) > peak(Mode::Inner, 0.25, 0.63));
    }
}
