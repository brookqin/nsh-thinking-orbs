//! Geometry adapted from Jakub Antalik's MIT-licensed thinking-orbs, v0.3.1.
//! Reference: src/engine/{core,lattice,ribbon}.ts and src/presets.ts.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

mod modes;

/// A point in the reference painter's square, with a depth and matte ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub radius: f64,
    /// 0 is the darkest ink on a light surface.
    pub white: f64,
    pub alpha: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OrbVariant {
    #[default]
    Searching,
    Breathing,
    Working,
    Solving,
    Listening,
    Connecting,
    Weaving,
    Composing,
    Shaping,
}

impl OrbVariant {
    /// All variants in the upstream gallery order.
    pub const ALL: [Self; 9] = [
        Self::Working,
        Self::Searching,
        Self::Solving,
        Self::Listening,
        Self::Connecting,
        Self::Weaving,
        Self::Composing,
        Self::Breathing,
        Self::Shaping,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Searching => "searching",
            Self::Solving => "solving",
            Self::Listening => "listening",
            Self::Connecting => "connecting",
            Self::Weaving => "weaving",
            Self::Composing => "composing",
            Self::Breathing => "breathing",
            Self::Shaping => "shaping",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == name)
    }

    /// Whether this variant has a dedicated WGSL renderer.
    pub const fn supports_shader(self) -> bool {
        matches!(self, Self::Searching | Self::Breathing)
    }

    pub const fn speed(self, detail: Detail) -> f64 {
        let (regular, compact) = match self {
            Self::Working => (1.885, 3.9),
            Self::Searching => (2.015, 2.665),
            Self::Solving => (1.82, 1.95),
            Self::Listening => (4.388, 3.998),
            Self::Connecting => (3.315, 6.63),
            Self::Weaving => (1.625, 2.75),
            Self::Composing => (2.34, 3.12),
            Self::Breathing => (3.24, 3.78),
            Self::Shaping => (2.405, 2.08),
        };
        match detail {
            Detail::Regular => regular,
            Detail::Compact => compact,
        }
    }
}

/// A straight stroke drawn underneath the dots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub white: f64,
    pub alpha: f64,
    pub width: f64,
}

/// Renderer-neutral draw list: lines first, then dots from back to front.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrbFrame {
    pub dots: Vec<Dot>,
    pub lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Detail {
    Compact,
    #[default]
    Regular,
}

impl Detail {
    /// Diameter of the reference coordinate square, in points.
    pub fn edge(self) -> f64 {
        if self == Self::Compact { 20.0 } else { 64.0 }
    }
}

/// The legacy dot-only draw list. Use [`frame_geometry`] if drawing Connecting
/// or if you want an API that includes both dots and lines.
pub fn frame(variant: OrbVariant, detail: Detail, seconds: f64) -> Vec<Dot> {
    frame_geometry(variant, detail, seconds).dots
}

/// Geometry at the reference 20 or 64 pt size, with an unscaled time in seconds.
pub fn frame_geometry(variant: OrbVariant, detail: Detail, seconds: f64) -> OrbFrame {
    let size = detail.edge();
    let compact = detail == Detail::Compact;
    let t = seconds * variant.speed(detail);
    let t = if t.is_finite() { t } else { 0. };
    let mut lines = Vec::new();
    let mut dots = match variant {
        OrbVariant::Searching => globe(size, t, compact),
        OrbVariant::Breathing => ring(size, t, compact),
        OrbVariant::Working => modes::orbits(size, t, compact),
        OrbVariant::Solving => modes::rubik(size, t, compact),
        OrbVariant::Listening => modes::wave(size, t, compact),
        OrbVariant::Connecting => {
            let web = modes::web(size, t, compact);
            lines = web.lines;
            web.dots
        }
        OrbVariant::Weaving => modes::braid(size, t, compact),
        OrbVariant::Composing => modes::ribbon(size, t, compact),
        OrbVariant::Shaping => modes::morph(size, t, compact),
    };
    dots.retain(|d| d.alpha >= 0.02);
    let floor = if variant == OrbVariant::Shaping {
        0.25
    } else {
        0.3
    };
    for dot in &mut dots {
        dot.radius = dot.radius.max(floor);
    }
    dots.sort_by(|a, b| a.z.total_cmp(&b.z));
    lines.retain(|l| l.alpha >= 0.02);
    OrbFrame { dots, lines }
}

fn globe(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let (rings, density, r_base, r_depth, scan_mul) = if compact {
        (6, 14., 1.05, 2.975, 4.335)
    } else {
        (11, 29., 0.69, 1.955, 4.08)
    };
    let (sy, cy) = (0.5 * t).sin_cos();
    let (st, ct) = (0.4 + 0.06 * (t * 0.35).sin()).sin_cos();
    let half = size / 2.;
    let radius = half * 0.82;
    let rs = (size / 300.).powf(0.6);
    let mut dots = Vec::with_capacity(rings * density as usize);
    for i in 0..=rings {
        let lat = -FRAC_PI_2 + (i as f64 / rings as f64) * PI;
        let (sl, cl) = lat.sin_cos();
        let n = (cl.abs() * density).round().max(1.) as usize;
        for j in 0..n {
            let lon = j as f64 / n as f64 * TAU;
            let (so, co) = lon.sin_cos();
            let (x, z) = (cl * co, cl * so);
            let x1 = x * cy + z * sy;
            let z1 = -x * sy + z * cy;
            let y1 = sl * ct - z1 * st;
            let z2 = sl * st + z1 * ct;
            let depth = (z2 + 1.) * 0.5;
            let d = lon + t * 0.5 - t * (0.5 + 1.2 * scan_mul);
            let d = d.sin().atan2(d.cos());
            let boost = (-(d * d) / 0.18).exp() * z2.max(0.);
            dots.push(Dot {
                x: half + x1 * radius,
                y: half - y1 * radius,
                z: z2,
                radius: ((r_base + r_depth * depth + boost) * rs).max(0.3),
                white: 0.62 - 0.54 * depth,
                alpha: 0.45 + 0.55 * boost.min(1.),
            });
        }
    }
    dots
}

fn ring(size: f64, t: f64, compact: bool) -> Vec<Dot> {
    let (lanes, segments, r_base, r_depth, wob_mul) = if compact {
        (8, 15, 1.7842, 2.7574, 0.565)
    } else {
        (11, 44, 1.0516, 1.6252, 0.368)
    };
    let half = size / 2.;
    let radius = half * 0.78;
    let base_radius = radius / (1. + 0.85 * 0.23 * wob_mul);
    let rs = (size / 300.).powf(0.6);
    let mut dots = Vec::with_capacity(lanes * segments);
    for lane in 0..lanes {
        let middle = (lanes - 1) as f64 * 0.5;
        let offset = (lane as f64 - middle) * 0.075;
        let edge = (lane as f64 - middle).abs() / middle.max(1.);
        let norm = (1. + offset * offset).sqrt();
        for j in 0..segments {
            let a = j as f64 / segments as f64 * TAU;
            let (sin_a, cos_a) = a.sin_cos();
            let wob = (0.16 * (a * 3. - t * 1.7 + lane as f64 * 0.22).sin()
                + 0.07 * (a * 5. + t * 1.1).sin())
                * wob_mul;
            let r = base_radius * (1. + wob) / norm;
            let z = offset * r;
            let depth = (z / radius + 1.) * 0.5;
            dots.push(Dot {
                x: half + cos_a * r,
                y: half - sin_a * r,
                z,
                radius: ((r_base + r_depth * depth) * (1. - 0.25 * edge) * rs).max(0.3),
                white: 0.52 - 0.44 * depth + 0.18 * edge,
                alpha: 0.4 + 0.6 * depth,
            });
        }
    }
    dots
}
