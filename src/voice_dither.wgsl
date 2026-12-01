// Ordered-dither voice treatment based on free Voice Glow (MIT).
// This single-pass renderer is an adaptation, not the upstream Canvas engine.
struct Uniforms {
  level: f32, strength: f32, reach: f32, pixel_size: f32, glow: f32,
  still: f32, phase: f32, dark: f32, variation: f32, seed: f32,
  left_ink: vec4f, mid_ink: vec4f, right_ink: vec4f,
}
const BAYER: array<f32, 16> = array<f32, 16>(
  0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0,
  3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);
// Interpolate independent, seeded tracks. Randomness changes the shape,
// not the grid positions, so pixels do not sparkle at the frame rate.
fn hash01(key: u32) -> f32 {
  var n = key;
  n = (n ^ (n >> 16u)) * 0x7feb352du;
  n = (n ^ (n >> 15u)) * 0x846ca68bu;
  return f32((n ^ (n >> 16u)) >> 8u) / 16777216.0;
}
fn track(time: f32, lane: u32) -> f32 {
  let i = i32(floor(time));
  let f = fract(time);
  let salt = lane * 0x9e3779b9u ^ u32(uniforms.seed) * 0x85ebca6bu;
  return mix(hash01(u32(i + 2000000) ^ salt), hash01(u32(i + 2000001) ^ salt),
    f * f * (3.0 - 2.0 * f));
}
fn peak(x: f32, center: f32, width: f32) -> f32 {
  let d = (x - center) / width;
  return exp(-0.5 * d * d);
}
struct Shape { tracks: vec4f, gains: vec4f }
fn motion(t: f32) -> Shape {
  if uniforms.variation <= 0.0 { return Shape(vec4f(0.0), vec4f(0.0)); }
  return Shape(
    vec4f(-0.68 + 1.36 * track(t * 0.78, 1u),
      -0.74 + 0.53 * track(t * 0.91, 2u),
       0.21 + 0.53 * track(t * 0.68, 3u),
       0.20 + 0.25 * track(t * 0.59, 4u)),
    vec4f(0.48 + 0.66 * track(t * 1.21, 5u),
      0.12 + 0.75 * track(t * 1.46, 6u),
      0.12 + 0.75 * track(t * 1.17, 7u), 0.0));
}
fn profile(x: f32, t: f32, shape: Shape) -> vec3f {
  let u = x - 0.085 * sin(t * 0.82);
  let env = exp(-3.2 * u * u);
  let ripple = 0.84 + 0.10 * sin(6.0 * x - t * 2.4) + 0.06 * sin(13.0 * x + t * 1.8);
  var crest = env * ripple;
  var density = 1.0;
  if uniforms.variation > 0.0 {
    let a = peak(x, shape.tracks.x, shape.tracks.w) * shape.gains.x;
    let b = peak(x, shape.tracks.y, 0.17) * shape.gains.y;
    let c = peak(x, shape.tracks.z, 0.19) * shape.gains.z;
    let accents = max(a, max(b, c)) + 0.16 * min(1.0, a + b + c);
    crest = mix(crest, min(1.1, 0.08 * env + accents), uniforms.variation);
    density = mix(1.0, clamp(0.32 + 0.86 * accents, 0.32, 1.0), uniforms.variation);
  }
  return vec3f(crest, mix(env, max(env * 0.4, crest), uniforms.variation), density);
}
fn field(x: f32, y: f32, column: vec3f, level: f32, reach: f32) -> vec2f {
  let height = reach * (0.055 + 0.39 * level) * column.x;
  let ridge = reach * (0.009 + (0.055 + 0.20 * column.x) * level);
  let rim = 1.0 - smoothstep(0.79, 1.0, abs(x));
  let halo = max(0.0, 1.0 - y / max(0.002, height));
  let delta = (y - ridge) / (0.016 + 0.018 * level);
  let band = exp(-delta * delta) * rim * (0.13 + 0.78 * level)
    * (0.45 + 0.55 * column.y) * column.z;
  let body = clamp(halo * halo * column.y * (0.10 + 0.54 * level), 0.0, 1.0);
  return vec2f(1.0 - (1.0 - body) * (1.0 - band), band);
}
fn paint_color(x: f32, t: f32) -> vec4f {
  let u = clamp(0.5 + 0.61 * x + 0.10 * sin(t * 0.83 + x * 2.1), 0.0, 1.0);
  return select(mix(uniforms.left_ink, uniforms.mid_ink, u * 2.0),
    mix(uniforms.mid_ink, uniforms.right_ink, u * 2.0 - 1.0), u > 0.5);
}
fn shade(uv: vec2f) -> vec4f {
  if uniforms.strength <= 0.0 || uniforms.level <= 0.0 { return vec4f(0.0); }
  // The halo extends above the crisp band but has a bounded soft cutoff.
  if 1.0 - uv.y > (0.055 + 0.39 * uniforms.level) * uniforms.reach * 1.1 + 0.32 {
    return vec4f(0.0);
  }
  let size = max(nsh.size, vec2f(1.0));
  let t = select(nsh.time, uniforms.phase, uniforms.still > 0.5);
  let cell = uniforms.pixel_size;
  let grid = ceil(size / cell);
  let offset = (size - grid * cell) * vec2f(0.5, 1.0);
  let pt = uv * size;
  let ij = floor((pt - offset) / cell);
  let center = offset + (ij + vec2f(0.5)) * cell;
  let p = vec2f(2.0 * center.x / size.x - 1.0, max(0.0, 1.0 - center.y / size.y));
  let shape = motion(t);
  let column = profile(p.x, t, shape);
  let f = field(p.x, p.y, column, uniforms.level, uniforms.reach);
  let v = min(1.0, pow(f.x, 0.65) * 1.15);
  let i = (u32(ij.y) & 3u) * 4u + (u32(ij.x) & 3u);
  let grain = hash01(u32(ij.x) * 0x8da6b343u ^ u32(ij.y) * 0xd8163841u ^ u32(uniforms.seed));
  let threshold = clamp((BAYER[i] + 0.5) / 16.0 + uniforms.variation * 0.27 * (grain - 0.5), 0.02, 0.98);
  let cut = threshold * 0.92 + 0.03;
  let lit = smoothstep(cut - 0.09, cut + 0.09, v);
  let base_size = max(1.0, cell - max(0.6, cell * 0.22));
  let side = mix(base_size * 0.42, min(cell * 0.99, base_size * (1.0 + f.y * 0.48)), lit);
  let d = abs(pt - center);
  let aa = min(side * 0.25, 0.48 / max(1.0, nsh.scale));
  let edge = 1.0 - smoothstep(side * 0.5 - aa, side * 0.5 + aa, max(d.x, d.y));
  let c = paint_color(p.x, t);
  let brighten = clamp((v - 0.69) / 0.31, 0.0, 1.0) * select(0.10, 0.43, uniforms.dark > 0.5);
  let ink = min(vec3f(5.0), floor(mix(c.rgb, vec3f(1.0), brighten) * 5.0 + threshold)) / 5.0;
  let presence = smoothstep(0.0, 0.27, uniforms.level);
  let pixel = edge * smoothstep(0.065, 0.16, v) * mix(0.16, 0.96, lit);
  let x = 2.0 * uv.x - 1.0;
  let y = 1.0 - uv.y;
  let soft_col = profile(x, t, shape);
  let ridge = uniforms.reach * (0.009 + (0.055 + 0.20 * soft_col.x) * uniforms.level);
  // Two Gaussian skirts approximate a blurred band analytically; the halo
  // stays visible between pixels and extends above them without blurring them.
  let d0 = (y - ridge) / (0.037 + 0.015 * uniforms.level);
  let d1 = (y - ridge) / (0.091 + 0.033 * uniforms.level);
  let halo = 0.38 * exp(-d0*d0) + 0.27 * exp(-d1*d1);
  let tone = (0.21 + 0.67 * soft_col.x) * soft_col.z;
  let rim = 1.0 - smoothstep(0.76, 1.0, abs(x));
  let haze = uniforms.glow * halo * tone * rim * select(0.57, 1.0, uniforms.dark > 0.5);
  let base = paint_color(x, t);
  let a = pixel * c.a;
  let b = haze * base.a * (1.0 - a);
  return vec4f((ink * a + base.rgb * b) / max(0.00001, a + b),
    (a + b) * presence * uniforms.strength);
}
