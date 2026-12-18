//! Native Shell status orbs. The drawing has no background or container chrome.
use nsh_core::{
    canvas::{FillRule, LineCap, Num, Path, PathOp},
    color::Rgba,
    element::Style,
    platform::Lifecycle,
    prelude::*,
    shader::{Shader, UniformValue},
};
use std::sync::OnceLock;

mod border_beam;
mod geometry;
mod voice_dither;
mod voice_ring;
pub use border_beam::{BorderBeam, BorderBeamProps, border_beam};
pub use geometry::{Detail, Dot, Line, OrbFrame, OrbVariant, frame, frame_geometry};
pub use voice_dither::{VoiceDither, VoiceDitherProps, voice_dither};
pub use voice_ring::{VoiceRing, VoiceRingProps, voice_ring};

/// Matte ink on the intended surface, or an application-provided depth ramp.
#[derive(Clone, Copy, Debug)]
pub enum Palette {
    Matte { dark: bool },
    Custom { near: Rgba, far: Rgba },
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

impl Palette {
    /// Map a frame dot to straight sRGB and alpha.
    pub fn dot_color(self, dot: &Dot) -> Rgba {
        self.ink(dot.white, dot.alpha)
    }

    /// Map a stroke to straight sRGB and alpha.
    pub fn line_color(self, line: &Line) -> Rgba {
        self.ink(line.white, line.alpha)
    }

    fn ink(self, white: f64, alpha: f64) -> Rgba {
        let w = white.clamp(0.0, 1.0) as f32;
        let alpha = alpha as f32;
        match self {
            Self::Matte { dark } => {
                let gray = if dark { 1.0 - w } else { w };
                Rgba {
                    r: gray,
                    g: gray,
                    b: gray,
                    a: alpha,
                }
            }
            Self::Custom { near, far } => Rgba {
                r: mix(near.r, far.r, w),
                g: mix(near.g, far.g, w),
                b: mix(near.b, far.b, w),
                a: mix(near.a, far.a, w) * alpha,
            },
        }
    }
}

/// Draw into an existing Canvas recording, centered in arbitrary bounds.
/// Add anything before or after the returned painter; the orb fills no background.
/// The minimum dimension determines the footprint, so the orb stays round.
pub fn paint_frame(
    painter: Painter,
    area: Bounds<Points>,
    variant: OrbVariant,
    detail: Detail,
    seconds: f64,
    palette: Palette,
) -> Painter {
    let w = area.size.width.0;
    let h = area.size.height.0;
    let side = w.min(h);
    if !side.is_finite() || side <= 0.0 {
        return painter;
    }
    let scale = side / detail.edge() as f32;
    let x0 = area.origin.x.0 + (w - side) * 0.5;
    let y0 = area.origin.y.0 + (h - side) * 0.5;
    let geometry = frame_geometry(variant, detail, seconds);
    let x = |v| Num::Const(x0 + v as f32 * scale);
    let y = |v| Num::Const(y0 + v as f32 * scale);
    let painter = painter.save();
    let painter = if geometry.lines.is_empty() {
        painter
    } else {
        painter.line_cap(LineCap::Butt).line_dash(&[])
    };
    let painter = geometry.lines.iter().fold(painter, |p, l| {
        let path: Path = [
            PathOp::MoveTo(x(l.x1), y(l.y1)),
            PathOp::LineTo(x(l.x2), y(l.y2)),
        ]
        .into();
        p.stroke_color(palette.line_color(l).to_hsla())
            .line_width(px(l.width as f32 * scale))
            .stroke_path(&path)
    });
    geometry
        .dots
        .iter()
        .fold(painter, |p, d| {
            let path: Path = [PathOp::Arc {
                x: x(d.x),
                y: y(d.y),
                radius: Num::Const(d.radius as f32 * scale),
                start: Num::Const(0.0),
                end: Num::Const(std::f32::consts::TAU),
                ccw: false,
            }]
            .into();
            p.fill_color(palette.dot_color(d).to_hsla())
                .fill_path(&path, FillRule::NonZero)
        })
        .restore()
}

fn program() -> Option<Shader> {
    static PROGRAM: OnceLock<Option<Shader>> = OnceLock::new();
    PROGRAM
        .get_or_init(|| Shader::compile(include_str!("orb.wgsl")).ok())
        .clone()
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingOrbProps {
    /// working, searching (default), solving, listening, connecting, weaving,
    /// composing, breathing, or shaping.
    pub variant: Prop<Option<SharedString>>,
    /// small (32 pt, compact geometry), compact (20 pt), or regular (64 pt).
    pub size: Prop<Option<SharedString>>,
    /// Override the square size in points. Does not change the geometry preset.
    pub edge: Prop<Option<f32>>,
    /// Fit the caller's box and center the orb. The parent must define its dimensions.
    #[prop(default)]
    pub fill: Prop<bool>,
    /// Near-side color. With no colors, use the reference matte depth shading.
    pub color: Prop<Option<SharedString>>,
    /// Optional far-side color. Omit to use a lighter/dimmer version of color.
    pub far_color: Prop<Option<SharedString>>,
    /// Override system light/dark shading to suit a custom surface.
    pub dark_surface: Prop<Option<bool>>,
    /// auto/shader prefer WGSL where implemented; other variants use Canvas.
    pub renderer: Prop<Option<SharedString>>,
    /// False pauses motion. Defaults to true.
    pub active: Prop<Option<bool>>,
    /// False pauses motion in custom or non-virtualized containers.
    pub visible: Prop<Option<bool>>,
    /// A fixed unscaled time in seconds.
    pub phase: Prop<Option<f32>>,
    /// Accessible label. Omit for a decorative orb next to status text.
    pub label: Prop<Option<SharedString>>,
    /// The orb's own box only. Parent owns card, HUD, row or overlay styling.
    #[prop(default)]
    pub orb_style: Prop<Style>,
}

impl ThinkingOrbProps {
    fn detail(&self) -> Detail {
        match self.size.get().as_deref() {
            Some("small" | "compact") => Detail::Compact,
            _ => Detail::Regular,
        }
    }
    fn variant(&self) -> OrbVariant {
        self.variant
            .get()
            .as_deref()
            .and_then(OrbVariant::from_name)
            .unwrap_or_default()
    }
    fn palette(&self) -> Palette {
        let dark = self.dark_surface.get().unwrap_or_else(dark);
        let parse =
            |x: Option<SharedString>| x.and_then(|s| s.parse::<Hsla>().ok()).map(Rgba::from);
        if let Some(near) = parse(self.color.get()) {
            let target = if dark { 0.15 } else { 0.92 };
            let far = parse(self.far_color.get()).unwrap_or(Rgba {
                r: mix(near.r, target, 0.78),
                g: mix(near.g, target, 0.78),
                b: mix(near.b, target, 0.78),
                a: near.a,
            });
            Palette::Custom { near, far }
        } else {
            Palette::Matte { dark }
        }
    }
    fn edge(&self) -> f32 {
        self.edge
            .get()
            .filter(|x| x.is_finite() && *x > 0.0)
            .unwrap_or(match self.size.get().as_deref() {
                Some("small") => 32.,
                Some("compact") => 20.,
                _ => 64.,
            })
    }
    fn fixed(&self) -> Option<f32> {
        if reduce_motion() {
            Some(0.6)
        } else {
            self.phase.get().filter(|t| t.is_finite())
        }
    }
    fn animate(&self) -> bool {
        self.active.get().unwrap_or(true)
            && self.visible.get().unwrap_or(true)
            && self.fixed().is_none()
            && lifecycle() != Lifecycle::Background
    }
}

/// A transparent orb. Use the generated Rust builder `thinking_orb()`, or
/// import `ThinkingOrb` from the native module in TSX.
///
/// ```no_run
/// use nsh_core::prelude::*;
/// use nsh_thinking_orbs::thinking_orb;
/// fn status_card() -> impl IntoElement {
///     view().w(px(128.)).h(px(84.)).rounded(px(16.))
///         .child(thinking_orb().fill(true).phase(Some(0.6)))
/// }
/// ```
#[component]
pub fn ThinkingOrb(props: ThinkingOrbProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let compiled = program();
    let has_program = compiled.is_some();
    let choose = props.clone();
    let shader_props = props.clone();
    let canvas_props = props.clone();
    let width_props = props.clone();
    let height_props = props.clone();
    let label = props.label;
    view()
        .w(move || {
            if width_props.fill.get() {
                relative(1.0).into()
            } else {
                Length::from(px(width_props.edge()))
            }
        })
        .h(move || {
            if height_props.fill.get() {
                relative(1.0).into()
            } else {
                Length::from(px(height_props.edge()))
            }
        })
        .flex_none()
        .inline_style(props.orb_style)
        .accessible(move || label.get().is_some())
        .optional_label(label)
        .role(AccessibilityRole::Image)
        .accessibility_elements_hidden(move || label.get().is_none())
        .child(
            when(
                move || {
                    has_program
                        && choose.variant().supports_shader()
                        && shaders_available()
                        && choose.renderer.get().as_deref() != Some("canvas")
                },
                move || gpu(shader_props.clone(), compiled.as_ref().unwrap().clone()),
            )
            .otherwise(move || cpu(canvas_props.clone())),
        )
}

fn scalar(v: f32) -> UniformValue {
    v.into()
}
fn rgba(v: Rgba) -> UniformValue {
    [v.r, v.g, v.b, v.a].into()
}

fn gpu(props: ThinkingOrbProps, program: Shader) -> impl IntoElement {
    let a = props.clone();
    let b = props.clone();
    let c = props.clone();
    let d = props.clone();
    let e = props.clone();
    let f = props.clone();
    let g = props.clone();
    let h = props.clone();
    shader()
        .size_full()
        .source(program)
        .paused(move || !props.animate())
        .uniform("mode", move || {
            scalar((a.variant() == OrbVariant::Breathing) as u8 as f32)
        })
        .uniform("compact", move || {
            scalar((b.detail() == Detail::Compact) as u8 as f32)
        })
        .uniform("still", move || scalar(c.fixed().is_some() as u8 as f32))
        .uniform("phase", move || scalar(d.fixed().unwrap_or(0.0)))
        .uniform("dark", move || {
            scalar(matches!(e.palette(), Palette::Matte { dark: true }) as u8 as f32)
        })
        .uniform("custom", move || {
            scalar(matches!(f.palette(), Palette::Custom { .. }) as u8 as f32)
        })
        .uniform("near_ink", move || {
            if let Palette::Custom { near, .. } = g.palette() {
                rgba(near)
            } else {
                rgba(Rgba::default())
            }
        })
        .uniform("far_ink", move || {
            if let Palette::Custom { far, .. } = h.palette() {
                rgba(far)
            } else {
                rgba(Rgba::default())
            }
        })
}

fn cpu(props: ThinkingOrbProps) -> impl IntoElement {
    let time = signal(0.0_f64);
    let area = signal(size(px(0.), px(0.)));
    let clock = props.clone();
    effect(move || {
        if !clock.animate() {
            return;
        }
        let task = spawn(async move {
            let mut last = next_frame().await;
            loop {
                let next = next_frame().await;
                let dt = next.saturating_duration_since(last).as_secs_f64().min(0.1);
                last = next;
                time.update(|t| *t += dt);
            }
        });
        cleanup(move || task.cancel());
    });
    canvas(move || {
        paint_frame(
            Painter::new(),
            bounds(point(px(0.), px(0.)), area.get()),
            props.variant(),
            props.detail(),
            props.fixed().map(f64::from).unwrap_or_else(|| time.get()),
            props.palette(),
        )
    })
    .size_full()
    .on_layout(move |box_: &Bounds<Points>| area.set(box_.size))
}

#[native_module("nsh-thinking-orbs")]
fn native(registry: &mut Registry) {
    registry.register::<ThinkingOrb>();
    registry.register::<BorderBeam>();
    registry.register::<VoiceDither>();
    registry.register::<VoiceRing>();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_painter_fills_every_dot_without_replacing_caller_path() {
        use nsh_core::canvas::CanvasOp;
        let variant = OrbVariant::Breathing;
        let detail = Detail::Compact;
        let drawing = paint_frame(
            Painter::new().begin_path().move_to(px(3.), px(4.)),
            bounds(point(px(30.), px(10.)), size(px(120.), px(64.))),
            variant,
            detail,
            0.4,
            Palette::Matte { dark: false },
        )
        .finish();
        let fills = drawing
            .ops
            .iter()
            .filter(|op| matches!(op, CanvasOp::Fill(Some(_), _)))
            .count();
        assert_eq!(fills, frame(variant, detail, 0.4).len());
        assert_eq!(
            drawing
                .ops
                .iter()
                .filter(|op| matches!(op, CanvasOp::BeginPath))
                .count(),
            1
        );
        assert_eq!(drawing.ops.last(), Some(&CanvasOp::Restore));
    }

    #[test]
    fn connecting_draws_strokes_before_dots() {
        use nsh_core::canvas::CanvasOp;
        let variant = OrbVariant::Connecting;
        let detail = Detail::Regular;
        let geometry = frame_geometry(variant, detail, 0.5);
        assert!(!geometry.lines.is_empty());
        let drawing = paint_frame(
            Painter::new(),
            bounds(point(px(0.), px(0.)), size(px(64.), px(64.))),
            variant,
            detail,
            0.5,
            Palette::Matte { dark: false },
        )
        .finish();
        let order: Vec<_> = drawing
            .ops
            .iter()
            .filter_map(|op| match op {
                CanvasOp::Stroke(Some(_)) => Some(false),
                CanvasOp::Fill(Some(_), _) => Some(true),
                _ => None,
            })
            .collect();
        assert_eq!(order.len(), geometry.lines.len() + geometry.dots.len());
        assert!(
            order[..geometry.lines.len()]
                .iter()
                .all(|&is_fill| !is_fill)
        );
        assert!(order[geometry.lines.len()..].iter().all(|&is_fill| is_fill));
    }

    #[test]
    fn nshell_compiles_shader() {
        Shader::compile(include_str!("orb.wgsl")).unwrap();
    }
}
