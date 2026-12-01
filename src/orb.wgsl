struct Uniforms {
  mode: f32, compact: f32, still: f32, phase: f32, dark: f32,
  near_ink: vec4f, far_ink: vec4f, custom: f32,
}
const PI: f32 = 3.141592653589793;
const TAU: f32 = 6.283185307179586;
fn circle(p: vec2f, center: vec2f, r: f32, aa: f32) -> f32 {
  return 1.0 - smoothstep(max(0.0, r - aa), r + aa, distance(p, center));
}
fn ink(white: f32, a: f32) -> vec4f {
  var c = vec4f(vec3f(select(white, 1.0 - white, uniforms.dark > 0.5)), 1.0);
  if uniforms.custom > 0.5 { c = mix(uniforms.near_ink, uniforms.far_ink, clamp(white, 0.0, 1.0)); }
  let alpha = c.a * a;
  return vec4f(c.rgb * alpha, alpha);
}
fn over(a: vec4f, b: vec4f) -> vec4f { return a + b * (1.0 - a.a); }

fn ring(p: vec2f, t: f32, aa: f32, s: bool) -> vec4f {
  let wob_mul = select(0.368, 0.565, s);
  let base = 0.78 / (1.0 + 0.85 * 0.23 * wob_mul);
  let rad = length(p);
  if rad < 0.49 - aa || rad > 0.90 + aa { return vec4f(0.0); }
  let lanes = select(11, 8, s);
  let step = TAU / select(44.0, 15.0, s);
  let j0 = round(atan2(p.y, p.x) / step);
  let mid = (f32(lanes) - 1.0) * 0.5;
  var c = vec4f(0.0);
  for (var w = 0; w < lanes; w++) {
    let off = (f32(w) - mid) * 0.075;
    let edge = abs(f32(w) - mid) / mid;
    let norm_r = base * inverseSqrt(1.0 + off * off);
    for (var dj = -1; dj <= 1; dj++) {
      let a = (j0 + f32(dj)) * step;
      let wob = (0.16 * sin(a * 3.0 - t * 1.7 + f32(w) * 0.22) + 0.07 * sin(a * 5.0 + t * 1.1)) * wob_mul;
      let r = norm_r * (1.0 + wob);
      let depth = (off * r / 0.78 + 1.0) * 0.5;
      let dot_radius = max(select(0.009375, 0.03, s),
        (select(1.0516, 1.7842, s) + select(1.6252, 2.7574, s) * depth) *
        (1.0 - 0.25 * edge) * select(0.012367595, 0.019694513, s));
      let cvr = circle(p, r * vec2f(cos(a), sin(a)), dot_radius, aa);
      c = over(ink(0.52 - 0.44 * depth + 0.18 * edge, cvr * (0.4 + 0.6 * depth)), c);
    }
  }
  return c;
}
fn globe(p: vec2f, t: f32, aa: f32, s: bool) -> vec4f {
  let screen = p / 0.82;
  let rr = dot(screen, screen);
  if rr > 1.24 + aa * 3.0 { return vec4f(0.0); }
  let depth_guess = sqrt(max(0.0, 1.0 - rr));
  let yaw = t * 0.5;
  let tilt = 0.4 + 0.06 * sin(t * 0.35);
  let cy = cos(yaw); let sy = sin(yaw);
  let ct = cos(tilt); let st = sin(tilt);
  let rings = select(11, 6, s);
  let lat_step = PI / f32(rings);
  let scan = t * 1.2 * select(4.08, 4.335, s);
  let dot_scale = select(0.012367595, 0.019694513, s);
  var c = vec4f(0.0);
  for (var side = 0; side < 2; side++) {
    let z0 = select(-depth_guess, depth_guess, side != 0);
    let py = screen.y * ct + z0 * st;
    let z1 = -screen.y * st + z0 * ct;
    let direction = atan2(screen.x * sy + z1 * cy, screen.x * cy - z1 * sy);
    let i0 = i32(round((asin(clamp(py, -1.0, 1.0)) + PI * 0.5) / lat_step));
    var best = vec4f(0.0);
    for (var di = -1; di <= 1; di++) {
      let i = i0 + di;
      if i < 0 || i > rings { continue; }
      let lat = -PI * 0.5 + f32(i) * lat_step;
      let cl = cos(lat); let sl = sin(lat);
      let n = max(1, i32(floor(abs(cl) * select(29.0, 14.0, s) + 0.5)));
      let lon_step = TAU / f32(n);
      let j0 = i32(round(direction / lon_step));
      for (var dj = -1; dj <= 1; dj++) {
        let lon = f32(j0 + dj) * lon_step;
        let x = cl * cos(lon); let z = cl * sin(lon);
        let xx = x * cy + z * sy;
        let zz = -x * sy + z * cy;
        let yy = sl * ct - zz * st;
        let z2 = sl * st + zz * ct;
        if (side == 0 && z2 >= 0.0) || (side == 1 && z2 < 0.0) { continue; }
        let depth = (z2 + 1.0) * 0.5;
        let d = atan2(sin(lon - scan), cos(lon - scan));
        let boost = exp(-d * d / 0.18) * max(0.0, z2);
        let r = max(select(0.009375, 0.03, s),
          (select(0.69, 1.05, s) + select(1.955, 2.975, s) * depth + boost) * dot_scale);
        let a = circle(p, 0.82 * vec2f(xx, yy), r, aa) * (0.45 + 0.55 * boost);
        if a > best.a { best = ink(0.62 - 0.54 * depth, a); }
      }
    }
    c = over(best, c);
  }
  return c;
}
fn shade(uv: vec2f) -> vec4f {
  let edge = max(1.0, min(nsh.size.x, nsh.size.y));
  let q = (2.0 * uv - vec2f(1.0)) * nsh.size / edge;
  let p = vec2f(q.x, -q.y);
  let aa = 0.8 / (edge * max(nsh.scale, 1.0));
  let t = select(nsh.time, uniforms.phase, uniforms.still > 0.5);
  let s = uniforms.compact > 0.5;
  var c: vec4f;
  if uniforms.mode > 0.5 { c = ring(p, t * select(3.24, 3.78, s), aa, s); }
  else { c = globe(p, t * select(2.015, 2.665, s), aa, s); }
  return vec4f(c.rgb / max(c.a, 0.000001), c.a);
}
