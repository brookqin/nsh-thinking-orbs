// Ordered-dither voice treatment based on free Voice Glow (MIT).
// This single-pass renderer is an adaptation, not the upstream Canvas engine.
struct Uniforms {
  level: f32, strength: f32, reach: f32, pixel_size: f32,
  still: f32, phase: f32, dark: f32,
  left_ink: vec4f, mid_ink: vec4f, right_ink: vec4f,
}
const BAYER: array<f32, 16> = array<f32, 16>(
  0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
  3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
fn field(p: vec2f, t: f32, level: f32, reach: f32) -> vec2f {
  let x = p.x;
  let y = p.y;
  let sway = 0.085 * sin(t * 0.82);
  let u = x - sway;
  let envelope = exp(-3.2 * u * u);
  let ripple = 0.84 + 0.10 * sin(6.0 * x - t * 2.4) + 0.06 * sin(13.0 * x + t * 1.8);
  let height = reach * (0.055 + 0.39 * level) * envelope * ripple;
  let ridge = reach * (0.009 + (0.055 + 0.20 * envelope * ripple) * level);
  let rim = 1.0 - smoothstep(0.79, 1.0, abs(x));
  let halo = max(0.0, 1.0 - y / max(0.002, height));
  let delta = (y - ridge) / (0.016 + 0.018 * level);
  let band = exp(-delta * delta) * rim * (0.13 + 0.78 * level) * (0.45 + 0.55 * envelope);
  let body = halo * halo * envelope * (0.10 + 0.54 * level);
  return vec2f(1.0 - (1.0 - body) * (1.0 - band), band);
}
fn paint_color(x: f32, t: f32) -> vec4f {
  let u = clamp(0.5 + 0.61 * x + 0.10 * sin(t * 0.83 + x * 2.1), 0.0, 1.0);
  return select(mix(uniforms.left_ink, uniforms.mid_ink, u * 2.0),
    mix(uniforms.mid_ink, uniforms.right_ink, u * 2.0 - 1.0), u > 0.5);
}
fn shade(uv: vec2f) -> vec4f {
  if uniforms.strength <= 0.0 || uniforms.level <= 0.0 { return vec4f(0.0); }
  let size = max(nsh.size, vec2f(1.0));
  let t = select(nsh.time, uniforms.phase, uniforms.still > 0.5);
  let cell = uniforms.pixel_size;
  let grid = ceil(size / cell);
  let offset = (size - grid * cell) * vec2f(0.5, 1.0);
  let pt = uv * size;
  let ij = floor((pt - offset) / cell);
  let center = offset + (ij + vec2f(0.5)) * cell;
  let p = vec2f(2.0 * center.x / size.x - 1.0, max(0.0, 1.0 - center.y / size.y));
  let f = field(p, t, uniforms.level, uniforms.reach);
  let v = min(1.0, pow(f.x, 0.65) * 1.15);
  let i = (u32(ij.y) & 3u) * 4u + (u32(ij.x) & 3u);
  let threshold = (BAYER[i] + 0.5) / 16.0;
  let on = v >= threshold * 0.92 + 0.03;
  var side = max(1.0, cell - max(0.6, cell * 0.22));
  side = select(side * 0.42, min(cell * 0.99, side * (1.0 + f.y * 0.48)), on);
  let d = abs(pt - center);
  let aa = min(side * 0.25, 0.48 / max(1.0, nsh.scale));
  let edge = 1.0 - smoothstep(side * 0.5 - aa, side * 0.5 + aa, max(d.x, d.y));
  let c = paint_color(p.x, t);
  let brighten = clamp((v - 0.69) / 0.31, 0.0, 1.0) * select(0.10, 0.43, uniforms.dark > 0.5);
  let ink = min(vec3f(5.0), floor(mix(c.rgb, vec3f(1.0), brighten) * 5.0 + threshold)) / 5.0;
  let pixel = select(0.0, edge * select(0.16, 0.96, on), v > 0.065);
  let smooth_pos = vec2f(2.0 * uv.x - 1.0, 1.0 - uv.y);
  let soft = field(smooth_pos, t, uniforms.level, uniforms.reach);
  let haze = min(0.22, soft.x * 0.19 + soft.y * 0.10) * select(0.50, 1.0, uniforms.dark > 0.5);
  let base = paint_color(smooth_pos.x, t);
  let a = pixel * c.a;
  let b = haze * base.a * (1.0 - a);
  return vec4f((ink * a + base.rgb * b) / max(0.00001, a + b), (a + b) * uniforms.strength);
}
