//! A bottom-edge voice visualizer adapted from the free Voice Glow look.
//! No audio capture or platform-specific microphone dependency.
use nsh_core::{
    canvas::{FillRule, Num, PathOp},
    color::Rgba,
    element::Style,
    platform::Lifecycle,
    prelude::*,
    shader::Shader,
};
use std::{collections::BTreeMap, sync::OnceLock};

/// Render an externally metered voice level inside a caller-owned rectangle.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceDitherProps {
    /// Normalized, optionally smoothed audio level (0–1). Zero is transparent.
    pub level: Prop<Option<f32>>,
    /// Cell pitch in layout points (1.5–12, default 2.8).
    pub pixel_size: Prop<Option<f32>>,
    /// Visual height multiplier (0.25–2, default 1).
    pub reach: Prop<Option<f32>>,
    /// Opacity (0–1, default 1).
    pub strength: Prop<Option<f32>>,
    /// Optional CSS color for the left palette anchor.
    pub left_color: Prop<Option<SharedString>>,
    /// Optional CSS color for the center palette anchor.
    pub mid_color: Prop<Option<SharedString>>,
    /// Optional CSS color for the right palette anchor.
    pub right_color: Prop<Option<SharedString>>,
    /// Override system appearance when the enclosing surface has its own theme.
    pub dark_surface: Prop<Option<bool>>,
    /// auto/shader prefer WGSL; canvas forces the fallback.
    pub renderer: Prop<Option<SharedString>>,
    /// False makes the view transparent and stops its clock.
    pub active: Prop<Option<bool>>,
    /// Freeze the clock without hiding the current level.
    pub paused: Prop<Option<bool>>,
    /// Optional fixed animation time in seconds.
    pub phase: Prop<Option<f32>>,
    /// Style on this element. Fill the parent by default.
    #[prop(default)]
    pub overlay_style: Prop<Style>,
}

fn bounded(value: Option<f32>, default: f32, lo: f32, hi: f32) -> f32 {
    value
        .filter(|x| x.is_finite())
        .unwrap_or(default)
        .clamp(lo, hi)
}

impl VoiceDitherProps {
    fn level(&self) -> f32 {
        bounded(self.level.get(), 0., 0., 1.)
    }
    fn strength(&self) -> f32 {
        if self.active.get().unwrap_or(true) {
            bounded(self.strength.get(), 1., 0., 1.)
        } else {
            0.
        }
    }
    fn reach(&self) -> f32 {
        bounded(self.reach.get(), 1., 0.25, 2.)
    }
    fn pixel_size(&self) -> f32 {
        bounded(self.pixel_size.get(), 2.8, 1.5, 12.)
    }
    fn fixed(&self) -> Option<f32> {
        if reduce_motion() {
            Some(0.)
        } else {
            self.phase
                .get()
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(-1.0e6, 1.0e6))
        }
    }
    fn running(&self) -> bool {
        self.strength() > 0.
            && self.fixed().is_none()
            && !self.paused.get().unwrap_or(false)
            && lifecycle() != Lifecycle::Background
    }
    fn dark(&self) -> bool {
        self.dark_surface.get().unwrap_or_else(dark)
    }
    fn palette(&self) -> [Rgba; 3] {
        let rgb = |r, g, b| Rgba { r, g, b, a: 1. };
        let defaults = if self.dark() {
            [
                rgb(0.18, 0.98, 0.66),
                rgb(0.29, 0.74, 1.),
                rgb(0.98, 0.30, 0.91),
            ]
        } else {
            [
                rgb(0.02, 0.60, 0.43),
                rgb(0.08, 0.40, 0.88),
                rgb(0.78, 0.12, 0.65),
            ]
        };
        let inputs = [
            self.left_color.get(),
            self.mid_color.get(),
            self.right_color.get(),
        ];
        std::array::from_fn(|i| {
            inputs[i]
                .as_deref()
                .and_then(|s| s.parse::<Hsla>().ok())
                .map(Rgba::from)
                .unwrap_or(defaults[i])
        })
    }
}

fn program() -> Option<Shader> {
    static PROGRAM: OnceLock<Option<Shader>> = OnceLock::new();
    PROGRAM
        .get_or_init(|| Shader::compile(include_str!("voice_dither.wgsl")).ok())
        .clone()
}

/// A transparent, non-interactive voice meter. Overlay it in a clipped parent.
#[component]
pub fn VoiceDither(props: VoiceDitherProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let program = program();
    let capable = program.is_some();
    let choose = props.clone();
    let gpu = props.clone();
    let cpu = props.clone();
    view()
        .size_full()
        .inline_style(props.overlay_style)
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            when(
                move || {
                    capable
                        && shaders_available()
                        && choose.renderer.get().as_deref() != Some("canvas")
                },
                move || shader_view(gpu.clone(), program.as_ref().unwrap().clone()),
            )
            .otherwise(move || canvas_view(cpu.clone())),
        )
}

fn shader_view(props: VoiceDitherProps, program: Shader) -> impl IntoElement {
    let level = props.clone();
    let power = props.clone();
    let reach = props.clone();
    let pitch = props.clone();
    let theme = props.clone();
    let fixed = props.clone();
    let seconds = props.clone();
    let ink0 = props.clone();
    let ink1 = props.clone();
    let ink2 = props.clone();
    shader()
        .size_full()
        .source(program)
        .paused(move || !props.running() || props.level() <= 0.)
        .uniform("level", move || super::scalar(level.level()))
        .uniform("strength", move || super::scalar(power.strength()))
        .uniform("reach", move || super::scalar(reach.reach()))
        .uniform("pixel_size", move || super::scalar(pitch.pixel_size()))
        .uniform("still", move || {
            super::scalar(fixed.fixed().is_some() as u8 as f32)
        })
        .uniform("phase", move || {
            super::scalar(seconds.fixed().unwrap_or(0.))
        })
        .uniform("dark", move || super::scalar(theme.dark() as u8 as f32))
        .uniform("left_ink", move || super::rgba(ink0.palette()[0]))
        .uniform("mid_ink", move || super::rgba(ink1.palette()[1]))
        .uniform("right_ink", move || super::rgba(ink2.palette()[2]))
}

const BAYER: [f32; 16] = [
    0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.,
];
fn smooth(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[derive(Clone, Copy)]
struct Field {
    level: f32,
    reach: f32,
    t: f32,
}
impl Field {
    /// Match the shader's coverage field without rasterizing its soft halo.
    fn sample(self, x: f32, y: f32) -> (f32, f32) {
        let u = x - 0.085 * (self.t * 0.82).sin();
        let env = (-3.2 * u * u).exp();
        let ripple =
            0.84 + 0.10 * (6. * x - self.t * 2.4).sin() + 0.06 * (13. * x + self.t * 1.8).sin();
        let height = self.reach * (0.055 + 0.39 * self.level) * env * ripple;
        let ridge = self.reach * (0.009 + (0.055 + 0.20 * env * ripple) * self.level);
        let halo = (1. - y / height.max(0.002)).max(0.);
        let delta = (y - ridge) / (0.016 + 0.018 * self.level);
        let band = (-delta * delta).exp()
            * (1. - smooth(0.79, 1., x.abs()))
            * (0.13 + 0.78 * self.level)
            * (0.45 + 0.55 * env);
        let body = halo * halo * env * (0.10 + 0.54 * self.level);
        (1. - (1. - body) * (1. - band), band)
    }
}

fn palette_color(palette: [Rgba; 3], x: f32, t: f32) -> [f32; 4] {
    let u = (0.5 + 0.61 * x + 0.10 * (t * 0.83 + x * 2.1).sin()).clamp(0., 1.);
    let (a, b, f) = if u < 0.5 {
        (palette[0], palette[1], u * 2.)
    } else {
        (palette[1], palette[2], u * 2. - 1.)
    };
    let mix = |a, b| super::mix(a, b, f);
    [mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), mix(a.a, b.a)]
}

fn paint(
    size: Size<Points>,
    field: Field,
    pitch: f32,
    strength: f32,
    palette: [Rgba; 3],
    dark: bool,
) -> Painter {
    let (w, h) = (size.width.0, size.height.0);
    if strength <= 0. || field.level <= 0. || !w.is_finite() || !h.is_finite() || w <= 0. || h <= 0.
    {
        return Painter::new();
    }
    // Large fallback surfaces trade a finer grid for a bounded draw list.
    let cell = pitch
        .max((w * h / 6000.).sqrt())
        .max(w / 240.)
        .max(h / 120.);
    let (cols, rows) = ((w / cell).ceil() as usize, (h / cell).ceil() as usize);
    let (x0, y0) = ((w - cols as f32 * cell) * 0.5, h - rows as f32 * cell);
    let base = (cell - (cell * 0.22).max(0.6)).max(1.);
    let mut batches = BTreeMap::<[u8; 4], Vec<PathOp>>::new();
    for col in 0..cols {
        let x = x0 + (col as f32 + 0.5) * cell;
        let u = 2. * x / w - 1.;
        let c = palette_color(palette, u, field.t);
        for row in (0..rows).rev() {
            let y = y0 + (row as f32 + 0.5) * cell;
            let uy = (1. - y / h).max(0.);
            if uy > (0.055 + 0.39 * field.level) * field.reach + 0.13 {
                break;
            }
            let (raw, band) = field.sample(u, uy);
            let v = (raw.max(0.).powf(0.65) * 1.15).min(1.);
            if v <= 0.065 {
                continue;
            }
            let threshold = (BAYER[(row & 3) * 4 + (col & 3)] + 0.5) / 16.;
            let on = v >= threshold * 0.92 + 0.03;
            let side = if on {
                (base * (1. + band * 0.48)).min(cell * 0.99)
            } else {
                base * 0.42
            };
            let lift = ((v - 0.69) / 0.31).clamp(0., 1.) * if dark { 0.43 } else { 0.10 };
            let quant = |ch: f32| {
                ((super::mix(ch, 1., lift) * 5. + threshold)
                    .floor()
                    .clamp(0., 5.)
                    * 51.) as u8
            };
            let opacity = (c[3] * strength * if on { 0.96 } else { 0.16 } * 255.).round() as u8;
            if opacity == 0 {
                continue;
            }
            batches
                .entry([quant(c[0]), quant(c[1]), quant(c[2]), opacity])
                .or_default()
                .push(PathOp::Rect(
                    [x - side * 0.5, y - side * 0.5, side, side].map(Num::Const),
                ));
        }
    }
    batches
        .into_iter()
        .fold(Painter::new(), |p, ([r, g, b, a], ops)| {
            let rgba = Rgba {
                r: r as f32 / 255.,
                g: g as f32 / 255.,
                b: b as f32 / 255.,
                a: a as f32 / 255.,
            };
            p.fill_color(rgba.to_hsla())
                .fill_path(&ops.into(), FillRule::NonZero)
        })
}

fn canvas_view(props: VoiceDitherProps) -> impl IntoElement {
    let t = signal(0_f32);
    let area = signal(size(px(0.), px(0.)));
    let clock = props.clone();
    let meter = props.clone();
    let audible = computed(move || meter.level() > 0.);
    effect(move || {
        if !clock.running() || !audible.get() {
            return;
        }
        let task = spawn(async move {
            let mut last = next_frame().await;
            loop {
                let next = next_frame().await;
                let dt = next.saturating_duration_since(last).as_secs_f32();
                if dt < 1. / 31. {
                    continue;
                }
                last = next;
                t.update(|v| *v += dt.min(0.1));
            }
        });
        cleanup(move || task.cancel());
    });
    canvas(move || {
        paint(
            area.get(),
            Field {
                level: props.level(),
                reach: props.reach(),
                t: props.fixed().unwrap_or_else(|| t.get()),
            },
            props.pixel_size(),
            props.strength(),
            props.palette(),
            props.dark(),
        )
    })
    .size_full()
    .on_layout(move |b: &Bounds<Points>| area.set(b.size))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shader_compiles_and_fallback_respects_zero() {
        assert!(program().is_some());
        let s = size(px(350.), px(100.));
        let f = Field {
            level: 0.,
            reach: 1.,
            t: 0.5,
        };
        let color = [Rgba {
            r: 0.2,
            g: 0.6,
            b: 0.9,
            a: 1.,
        }; 3];
        assert!(paint(s, f, 2.8, 1., color, true).finish().ops.is_empty());
        assert!(
            !paint(s, Field { level: 0.6, ..f }, 2.8, 1., color, true)
                .finish()
                .ops
                .is_empty()
        );
    }
}
