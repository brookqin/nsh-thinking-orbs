// Analytic projected curves inspired by the MIT Voice Ring aura and tube.
struct Uniforms {
  level: f32, processing: f32, direction: f32, mono: f32,
  time_fixed: f32, phase: f32, speed: f32, dark: f32,
  glow: f32, strength: f32, tint: vec4f,
}
const PI: f32 = 3.14159265;
const TAU: f32 = 6.28318531;

fn spectrum(q: f32) -> vec3f {
  let x = fract(q);
  let a = vec3f(1.0, 0.59, 0.35);
  let b = vec3f(1.0, 0.32, 0.65);
  let c = vec3f(0.69, 0.29, 1.0);
  let d = vec3f(0.23, 0.52, 1.0);
  if x < 0.24 { return mix(a, b, x / 0.24); }
  if x < 0.43 { return mix(b, c, (x - 0.24) / 0.19); }
  if x < 0.74 { return mix(c, d, (x - 0.43) / 0.31); }
  if x < 0.87 { return mix(d, c, (x - 0.74) / 0.13); }
  return mix(c, a, (x - 0.87) / 0.13);
}
fn amount(a: f32, t: f32, level: f32) -> f32 {
  return 1.0 + (0.018 + 0.125 * level) * cos(2.0*a - 0.55*t)
    + (0.013 + 0.09 * level) * sin(3.0*a + 0.83*t)
    + (0.004 + 0.03 * level) * cos(5.0*a - 1.14*t);
}
fn curve(a: f32, t: f32, k: f32, level: f32, proc: f32, mono: bool) -> vec2f {
  let sign = select(1.0, -1.0, (u32(k) & 1u) != 0u);
  var tip: f32;
  var dir: f32;
  var r: f32;
  if mono {
    tip = (0.16 + 1.02 * level) * (1.0 + 0.19 * sin(0.43*t + k*2.399));
    dir = k * 1.74 + sign * 0.48*t + 0.22*sin(0.5*t+k);
    r = 0.49 * (1.0-0.034*k);
  } else {
    tip = (0.23 + 0.075*k + 0.065*sin(0.44*t + 1.3*k)) * (0.85 + 0.35*level);
    dir = k * 2.399 + sign * (0.14+0.014*k)*t;
    r = 0.56 * (1.0 + 0.016*(k-2.5));
  }
  let along = cos(a-dir);
  let e = tan(tip) * along;
  let shape = amount(a,t,level);
  let b = select(shape, shape + 0.08 * level * sin(3.0*a + dir - 0.58*t), mono);
  r = r * (1.0 + select(0.18,0.10,mono)*level) * (1.0-0.06*proc) * b / sqrt(1.0 + e*e);
  let z = sin(tip) * along;
  return vec2f(r * (1.0 + 0.08 * level * uniforms.direction * cos(a)),z);
}
fn shade(uv: vec2f) -> vec4f {
  let edge = min(nsh.size.x, nsh.size.y);
  if edge < 1.0 || uniforms.strength <= 0.0 { return vec4f(0.0); }
  let t = select(nsh.time, uniforms.phase, uniforms.time_fixed > 0.5) * uniforms.speed;
  let level = uniforms.level;
  let proc = uniforms.processing;
  var p = (2.0 * uv - vec2f(1.0)) * nsh.size / edge;
  p.x -= (0.05 + 0.21 * level) * uniforms.direction;
  let r = length(p);
  if r > 1.18 { return vec4f(0.0); }
  let a = select(atan2(p.y, p.x), 0.0, r < 0.00001);
  let aa = 1.2 / (edge * max(1.0,nsh.scale));
  let mono = uniforms.mono > 0.5;
  let dark = uniforms.dark > 0.5;
  let still_color = spectrum((a + PI * 0.5 + 0.35 + 0.33*sin(t*0.32)) / TAU);
  let spin_color = spectrum((a + PI * 0.5 - t*2.6) / TAU);
  var hue = mix(still_color, spin_color, proc);
  hue = mix(hue, uniforms.tint.rgb, uniforms.tint.a);
  let spec_a = 2.3 + 0.24*sin(t*0.63);
  let spec = mix(pow(max(0.0,cos(a-spec_a)),14.0), pow(max(0.0,cos(a-t*2.6)),12.0),proc);
  var premul = vec4f(0.0);
  var haze = 0.0;
  let n = select(6u,2u,mono);
  for (var i = 0u; i < n; i++) {
    let lane = curve(a,t,f32(i),level,proc,mono);
    let d = abs(r-lane.x);
    let z = 0.5+0.5*lane.y;
    let w = select(0.008+0.003*level,0.009+0.003*z,mono);
    let hit = 1.0-smoothstep(max(0.0,w-aa),w+aa,d);
    let soft = exp(-d*d/0.0034)*0.24 + exp(-d*d/0.013)*0.10;
    haze = 1.0-(1.0-haze)*(1.0-soft);
    var rgb: vec3f;
    var opacity: f32;
    if mono {
      let lambert = 0.55+0.45*cos(a-3.95);
      let gray = select(0.27+0.27*lambert,0.32+0.50*lambert,dark);
      rgb = mix(vec3f(gray*(0.84+0.25*z)), uniforms.tint.rgb, 0.68*uniforms.tint.a);
      opacity = hit*(0.66+0.32*z);
    } else {
      // Narrow hot center, with a colored shoulder and wider bloom behind it.
      let white = (0.10+0.48*(1.0-smoothstep(0.0,w,d))+0.33*spec) * select(0.55,1.0,dark);
      rgb = mix(hue, vec3f(1.0), white);
      opacity = hit*(0.43+0.29*z+0.16*level+0.09*proc);
    }
    let src = vec4f(rgb*opacity,opacity);
    premul = src+premul*(1.0-src.a);
  }
  let g = haze * uniforms.glow * select(0.93,0.26,mono)
    * select(0.65,1.0,dark) * (0.72+0.24*level+0.45*proc+0.36*spec) * (1.0-premul.a);
  let bloom_color = select(hue,vec3f(select(0.32,0.65,dark)),mono);
  let alpha = clamp(premul.a+g,0.0,1.0);
  return vec4f((premul.rgb+bloom_color*g)/max(0.00001,alpha),alpha*uniforms.strength);
}
