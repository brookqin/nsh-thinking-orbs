import { sphereR, rows, columns, ringCount } from "./geometry";

// NSH supplies bind groups and the entry points; this shader only shades the local box.
export const ORB_SHADER = `
struct Uniforms { tint: vec4f, mode: f32, small: f32, still: f32, phase: f32 }
const PI: f32 = 3.141592653589793;
const TAU: f32 = 6.283185307179586;
const R: f32 = ${sphereR};
fn coverage(p: vec2f, center: vec2f, radius: f32, aa: f32) -> f32 {
  return 1.0 - smoothstep(max(0.0, radius - aa), radius + aa, distance(p, center));
}
fn ring(p: vec2f, t: f32, aa: f32) -> f32 {
  let rad = length(p);
  if rad < 0.47 - aa || rad > 0.86 + aa { return 0.0; }
  let n = select(${ringCount(false)}.0, ${ringCount(true)}.0, uniforms.small > 0.5);
  let step = TAU / n;
  let j0 = round(atan2(p.y, p.x) / step);
  let dotRadius = select(0.030, 0.042, uniforms.small > 0.5);
  var alpha = 0.0;
  for (var k = -1; k <= 1; k++) {
    let a = (j0 + f32(k)) * step;
    let r = 0.66 + 0.065 * sin(2.5 * t) + 0.07 * cos(3.0 * a - 1.6 * t);
    let ink = 0.37 + 0.53 * (0.5 + 0.5 * cos(a - 2.0 * t));
    alpha = max(alpha, ink * coverage(p, r * vec2f(cos(a), sin(a)), dotRadius, aa));
  }
  return alpha;
}
fn globe(p: vec2f, t: f32, aa: f32) -> f32 {
  if dot(p, p) > (R + 0.055 + aa) * (R + 0.055 + aa) { return 0.0; }
  let nr = select(${rows(false)}, ${rows(true)}, uniforms.small > 0.5);
  let nc = select(${columns(false)}, ${columns(true)}, uniforms.small > 0.5);
  let step = PI / f32(nc);
  let i0 = i32(floor((p.y / R + 1.0) * 0.5 * f32(nr)));
  let sweep = 1.42 * sin(1.6 * t);
  var alpha = 0.0;
  for (var di = -1; di <= 1; di++) {
    let i = i0 + di;
    if i < 0 || i >= nr { continue; }
    let y = R * (2.0 * (f32(i) + 0.5) / f32(nr) - 1.0);
    let rx = sqrt(R * R - y * y);
    let stagger = select(0.4, 0.65, i % 2 != 0);
    let a0 = asin(clamp(p.x / rx, -1.0, 1.0));
    let j0 = i32(round((a0 + 0.5 * PI) / step - stagger));
    for (var dj = -2; dj <= 2; dj++) {
      let j = j0 + dj;
      if j < 0 || j >= nc { continue; }
      let a = -0.5 * PI + (f32(j) + stagger) * step;
      let depth = cos(a);
      let radius = min(select(0.032, 0.047, uniforms.small > 0.5), 0.39 * rx * step * depth);
      let scan = pow(max(0.0, cos(a - sweep)), 18.0);
      let ink = (0.19 + 0.71 * scan) * (0.30 + 0.70 * depth);
      alpha = max(alpha, ink * coverage(p, vec2f(rx * sin(a), y), radius, aa));
    }
  }
  return alpha;
}
fn shade(uv: vec2f) -> vec4f {
  let edge = max(1.0, min(nsh.size.x, nsh.size.y));
  let p = (2.0 * uv - vec2f(1.0)) * nsh.size / edge;
  let aa = 1.0 / (edge * max(nsh.scale, 1.0));
  let t = select(nsh.time, uniforms.phase, uniforms.still > 0.5);
  var alpha: f32;
  if uniforms.mode < 0.5 { alpha = globe(p, t, aa); }
  else { alpha = ring(p, t, aa); }
  return vec4f(uniforms.tint.rgb, alpha * uniforms.tint.a);
}
`;
