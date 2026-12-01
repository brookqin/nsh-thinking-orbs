//! A bottom-edge voice visualizer adapted from the free Voice Glow look.
//! No audio capture or platform-specific microphone dependency.
use nsh_core::{
    canvas::{CanvasGradient, FillRule, Num, PathOp},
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
    /// Strength of the soft halo (0–1, default 0.72).
    pub glow: Prop<Option<f32>>,
    /// Response time on rising input, in milliseconds (default 65; 0 is immediate).
    pub attack_ms: Prop<Option<f32>>,
    /// Response time on falling input, in milliseconds (default 180; 0 is immediate).
    pub release_ms: Prop<Option<f32>>,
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
    /// Irregularity (0–1, default 0.85). Zero keeps a smooth, repeating contour.
    pub variation: Prop<Option<f32>>,
    /// Seed for the motion and grain (integer 0–65535, default 0).
    pub seed: Prop<Option<f32>>,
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
    fn glow(&self) -> f32 {
        bounded(self.glow.get(), 0.72, 0., 1.)
    }
    fn attack(&self) -> f32 {
        bounded(self.attack_ms.get(), 65., 0., 2000.) * 0.001
    }
    fn release(&self) -> f32 {
        bounded(self.release_ms.get(), 180., 0., 2000.) * 0.001
    }
    fn reach(&self) -> f32 {
        bounded(self.reach.get(), 1., 0.25, 2.)
    }
    fn pixel_size(&self) -> f32 {
        bounded(self.pixel_size.get(), 2.8, 1.5, 12.)
    }
    fn variation(&self) -> f32 {
        bounded(self.variation.get(), 0.85, 0., 1.)
    }
    fn seed(&self) -> u32 {
        bounded(self.seed.get(), 0., 0., 65535.).floor() as u32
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

const METER_EPSILON: f32 = 0.004;

pub(crate) fn follow(current: f32, target: f32, dt: f32, attack: f32, release: f32) -> f32 {
    let tau = if target > current { attack } else { release };
    let next = if tau <= 0. {
        target
    } else {
        target + (current - target) * (-dt / tau).exp()
    };
    if (next - target).abs() < METER_EPSILON {
        target
    } else {
        next
    }
}

/// A level update is separate from the autonomous motion clock. Fixed phases
/// and pause keep the shape still without turning live audio into hard steps.
fn envelope(props: VoiceDitherProps) -> Signal<f32> {
    let output = signal(props.level());
    let meter = props.clone();
    let changed = computed(move || (meter.level() - output.get()).abs() > 0.);
    effect(move || {
        if props.strength() <= 0. || lifecycle() == Lifecycle::Background {
            output.set(untracked(|| props.level()));
            return;
        }
        if !changed.get() {
            return;
        }
        let meter = props.clone();
        let task = spawn(async move {
            let mut last = next_frame().await;
            loop {
                let next = next_frame().await;
                let dt = next.saturating_duration_since(last).as_secs_f32().min(0.1);
                last = next;
                let target = meter.level();
                let value = follow(output.get(), target, dt, meter.attack(), meter.release());
                output.set(value);
                if value == target {
                    break;
                }
            }
        });
        cleanup(move || task.cancel());
    });
    output
}

/// A transparent, non-interactive voice meter. Overlay it in a clipped parent.
#[component]
pub fn VoiceDither(props: VoiceDitherProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let level = envelope(props.clone());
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
                move || shader_view(gpu.clone(), program.as_ref().unwrap().clone(), level),
            )
            .otherwise(move || canvas_view(cpu.clone(), level)),
        )
}

fn shader_view(props: VoiceDitherProps, program: Shader, level: Signal<f32>) -> impl IntoElement {
    let glow = props.clone();
    let power = props.clone();
    let reach = props.clone();
    let pitch = props.clone();
    let theme = props.clone();
    let fixed = props.clone();
    let seconds = props.clone();
    let variety = props.clone();
    let noise_seed = props.clone();
    let ink0 = props.clone();
    let ink1 = props.clone();
    let ink2 = props.clone();
    shader()
        .size_full()
        .source(program)
        .paused(move || !props.running() || level.get() <= 0.)
        .uniform("level", move || super::scalar(level.get()))
        .uniform("glow", move || super::scalar(glow.glow()))
        .uniform("strength", move || super::scalar(power.strength()))
        .uniform("reach", move || super::scalar(reach.reach()))
        .uniform("pixel_size", move || super::scalar(pitch.pixel_size()))
        .uniform("still", move || {
            super::scalar(fixed.fixed().is_some() as u8 as f32)
        })
        .uniform("phase", move || {
            super::scalar(seconds.fixed().unwrap_or(0.))
        })
        .uniform("variation", move || super::scalar(variety.variation()))
        .uniform("seed", move || super::scalar(noise_seed.seed() as f32))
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
fn hash01(mut n: u32) -> f32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    ((n ^ (n >> 16)) >> 8) as f32 / 16777216.
}
fn track(time: f32, seed: u32, lane: u32) -> f32 {
    let i = time.floor();
    let f = time - i;
    let salt = lane.wrapping_mul(0x9e3779b9) ^ seed.wrapping_mul(0x85ebca6b);
    let k = (i as i32 + 2000000) as u32;
    super::mix(
        hash01(k ^ salt),
        hash01((k + 1) ^ salt),
        f * f * (3. - 2. * f),
    )
}
fn peak(x: f32, center: f32, width: f32) -> f32 {
    let d = (x - center) / width;
    (-0.5 * d * d).exp()
}
#[derive(Clone, Copy)]
struct Field {
    level: f32,
    reach: f32,
    t: f32,
    variation: f32,
    seed: u32,
}
#[derive(Clone, Copy, Default)]
struct Shape {
    centers: [f32; 3],
    gains: [f32; 3],
    width: f32,
}
impl Field {
    fn motion(self) -> Shape {
        if self.variation <= 0. {
            return Shape::default();
        }
        let n = |rate, lane| track(self.t * rate, self.seed, lane);
        Shape {
            centers: [
                -0.68 + 1.36 * n(0.78, 1),
                -0.74 + 0.53 * n(0.91, 2),
                0.21 + 0.53 * n(0.68, 3),
            ],
            width: 0.20 + 0.25 * n(0.59, 4),
            gains: [
                0.48 + 0.66 * n(1.21, 5),
                0.12 + 0.75 * n(1.46, 6),
                0.12 + 0.75 * n(1.17, 7),
            ],
        }
    }
    fn profile(self, x: f32, shape: Shape) -> [f32; 3] {
        use super::mix;
        let u = x - 0.085 * (self.t * 0.82).sin();
        let env = (-3.2 * u * u).exp();
        let ripple =
            0.84 + 0.10 * (6. * x - self.t * 2.4).sin() + 0.06 * (13. * x + self.t * 1.8).sin();
        if self.variation <= 0. {
            return [env * ripple, env, 1.];
        }
        let a = peak(x, shape.centers[0], shape.width) * shape.gains[0];
        let b = peak(x, shape.centers[1], 0.17) * shape.gains[1];
        let c = peak(x, shape.centers[2], 0.19) * shape.gains[2];
        let accents = a.max(b).max(c) + 0.16 * (a + b + c).min(1.);
        let crest = mix(
            env * ripple,
            (0.08 * env + accents).min(1.1),
            self.variation,
        );
        [
            crest,
            mix(env, (env * 0.4).max(crest), self.variation),
            mix(1., (0.32 + 0.86 * accents).clamp(0.32, 1.), self.variation),
        ]
    }
    /// Match the shader's coverage field without rasterizing its soft halo.
    fn sample(self, x: f32, y: f32, [crest, env, density]: [f32; 3]) -> (f32, f32) {
        let height = self.reach * (0.055 + 0.39 * self.level) * crest;
        let ridge = self.reach * (0.009 + (0.055 + 0.20 * crest) * self.level);
        let halo = (1. - y / height.max(0.002)).max(0.);
        let delta = (y - ridge) / (0.016 + 0.018 * self.level);
        let band = (-delta * delta).exp()
            * (1. - smooth(0.79, 1., x.abs()))
            * (0.13 + 0.78 * self.level)
            * (0.45 + 0.55 * env)
            * density;
        let body = (halo * halo * env * (0.10 + 0.54 * self.level)).clamp(0., 1.);
        (1. - (1. - body) * (1. - band), band)
    }

    fn threshold(self, col: usize, row: usize) -> f32 {
        let grain = hash01(
            (col as u32).wrapping_mul(0x8da6b343)
                ^ (row as u32).wrapping_mul(0xd8163841)
                ^ self.seed,
        );
        ((BAYER[(row & 3) * 4 + (col & 3)] + 0.5) / 16. + self.variation * 0.27 * (grain - 0.5))
            .clamp(0.02, 0.98)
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
    glow: f32,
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
    let shape = field.motion();
    let presence = smooth(0., 0.27, field.level);
    let mut painter = Painter::new();
    if glow > 0. && presence > 0. {
        // Low-count overlapping gradients under the pixel pass. At no point
        // do we upload a raster or redraw the pixels to obtain the halo.
        let radius = (w * 0.155).clamp(7., 85.);
        let blur_y = (h * (0.17 + 0.06 * field.level)).clamp(7., 34.);
        for i in 0..11 {
            let u = -1. + (i as f32 + 0.5) * 2. / 11.;
            let [crest, env, density] = field.profile(u, shape);
            let ridge = field.reach * (0.009 + (0.055 + 0.20 * crest) * field.level);
            let [r, g, b, a] = palette_color(palette, u, field.t);
            let alpha = glow
                * strength
                * presence
                * a
                * density
                * (0.09 + 0.31 * crest + 0.14 * env)
                * (1. - smooth(0.76, 1., u.abs()))
                * if dark { 1. } else { 0.60 };
            let ink = |amount| {
                Rgba {
                    r,
                    g,
                    b,
                    a: alpha * amount,
                }
                .to_hsla()
            };
            let origin = point(px(0.), px(0.));
            let gradient = CanvasGradient::radial(origin, px(0.), origin, px(1.))
                .add_color_stop(Percentage(0.), ink(1.))
                .add_color_stop(Percentage(0.34), ink(0.72))
                .add_color_stop(Percentage(0.65), ink(0.23))
                .add_color_stop(Percentage(1.), ink(0.));
            painter = painter
                .save()
                .translate(px(w * (u + 1.) * 0.5), px(h * (1. - ridge)))
                .scale(px(radius), px(blur_y))
                .fill_style(gradient)
                .fill_rect(px(-1.), px(-1.), px(2.), px(2.))
                .restore();
        }
    }
    for col in 0..cols {
        let x = x0 + (col as f32 + 0.5) * cell;
        let u = 2. * x / w - 1.;
        let c = palette_color(palette, u, field.t);
        let profile = field.profile(u, shape);
        for row in (0..rows).rev() {
            let y = y0 + (row as f32 + 0.5) * cell;
            let uy = (1. - y / h).max(0.);
            if uy > (0.055 + 0.39 * field.level) * field.reach * profile[0].max(1.) + 0.13 {
                break;
            }
            let (raw, band) = field.sample(u, uy, profile);
            let v = (raw.max(0.).powf(0.65) * 1.15).min(1.);
            if v <= 0.065 {
                continue;
            }
            let threshold = field.threshold(col, row);
            let cut = threshold * 0.92 + 0.03;
            let lit = smooth(cut - 0.09, cut + 0.09, v);
            let side = super::mix(
                base * 0.42,
                (base * (1. + band * 0.48)).min(cell * 0.99),
                lit,
            );
            let lift = ((v - 0.69) / 0.31).clamp(0., 1.) * if dark { 0.43 } else { 0.10 };
            let quant = |ch: f32| {
                ((super::mix(ch, 1., lift) * 5. + threshold)
                    .floor()
                    .clamp(0., 5.)
                    * 51.) as u8
            };
            let alpha =
                c[3] * strength * presence * smooth(0.065, 0.16, v) * super::mix(0.16, 0.96, lit);
            // Bucket alpha to keep the batched paint list compact.
            let opacity = (alpha * 15.).round() as u8 * 17;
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
    batches.into_iter().fold(painter, |p, ([r, g, b, a], ops)| {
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

fn canvas_view(props: VoiceDitherProps, level: Signal<f32>) -> impl IntoElement {
    let t = signal(0_f32);
    let area = signal(size(px(0.), px(0.)));
    let clock = props.clone();
    let audible = computed(move || level.get() > 0.);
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
                level: level.get(),
                reach: props.reach(),
                variation: props.variation(),
                seed: props.seed(),
                t: props.fixed().unwrap_or_else(|| t.get()),
            },
            props.pixel_size(),
            props.strength(),
            props.palette(),
            props.dark(),
            props.glow(),
        )
    })
    .size_full()
    .on_layout(move |b: &Bounds<Points>| area.set(b.size))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attack_and_release_keep_a_tail_then_settle() {
        let rise = follow(0., 1., 0.016, 0.065, 0.18);
        assert!((0.15..0.30).contains(&rise));
        let mut level = 0.8;
        for _ in 0..12 {
            level = follow(level, 0., 1. / 60., 0.065, 0.18);
        }
        assert!((0.20..0.32).contains(&level));
        for _ in 0..60 {
            level = follow(level, 0., 1. / 60., 0.065, 0.18);
        }
        assert_eq!(level, 0.);
        assert_eq!(follow(0.8, 0., 0.016, 0., 0.), 0.);
    }

    #[test]
    fn shape_varies_in_space_without_randomizing_cells_each_frame() {
        let base = Field {
            level: 0.82,
            reach: 1.,
            t: 0.,
            variation: 0.85,
            seed: 17,
        };
        let crest = |field: Field| {
            let shape = field.motion();
            (0..=100)
                .map(|i| i as f32 / 50. - 1.)
                .max_by(|&a, &b| field.profile(a, shape)[0].total_cmp(&field.profile(b, shape)[0]))
                .unwrap()
        };
        let positions: Vec<_> = (0..32)
            .map(|i| {
                crest(Field {
                    t: i as f32 * 0.4,
                    ..base
                })
            })
            .collect();
        let lo = positions.iter().fold(f32::INFINITY, |a, &b| a.min(b));
        let hi = positions.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        assert!(hi - lo > 0.75, "{lo} to {hi}");
        let other = Field { seed: 18, ..base };
        assert_ne!(base.motion().centers, other.motion().centers);
        assert_eq!(
            base.threshold(5, 2),
            Field { t: 897., ..base }.threshold(5, 2)
        );
        assert!((track(0.999, 17, 1) - track(1.001, 17, 1)).abs() < 0.001);
        let classic = Field {
            variation: 0.,
            ..base
        };
        assert_eq!(
            classic.threshold(5, 2),
            Field {
                seed: 18,
                ..classic
            }
            .threshold(5, 2)
        );
    }

    #[test]
    fn shader_compiles_and_fallback_respects_zero() {
        assert!(program().is_some());
        let s = size(px(350.), px(100.));
        let f = Field {
            level: 0.,
            reach: 1.,
            t: 0.5,
            variation: 0.85,
            seed: 0,
        };
        let color = [Rgba {
            r: 0.2,
            g: 0.6,
            b: 0.9,
            a: 1.,
        }; 3];
        assert!(
            paint(s, f, 2.8, 1., color, true, 0.72)
                .finish()
                .ops
                .is_empty()
        );
        assert!(
            !paint(s, Field { level: 0.6, ..f }, 2.8, 1., color, true, 0.72)
                .finish()
                .ops
                .is_empty()
        );
    }
}
