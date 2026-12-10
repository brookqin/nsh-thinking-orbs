// Bounded rounded-rectangle distance field and arc-length travelling light.
struct Uniforms {
  timing: vec4f, // fixed seconds, fixed flag, duration, strength
  shape: vec4f,  // radius, outset, mode, dark surface
  profile: vec3f, // tail fraction, halo reach, half stroke width
  ink0: vec4f,
  ink1: vec4f,
  ink2: vec4f,
}
const Q: f32 = 1.57079632679;
const TAU: f32 = 6.28318530718;

fn ink(progress: f32) -> vec3f {
  let s = fract(progress) * 3.0;
  if s < 1.0 { return mix(uniforms.ink0.rgb, uniforms.ink1.rgb, s); }
  if s < 2.0 { return mix(uniforms.ink1.rgb, uniforms.ink2.rgb, s - 1.0); }
  return mix(uniforms.ink2.rgb, uniforms.ink0.rgb, s - 2.0);
}

fn lap(p: vec2f, c: vec2f, q: vec2f, r: f32) -> f32 {
  let w = 2.0*c.x;
  let h = 2.0*c.y;
  let arc = Q*r;
  var along: f32;
  if r > 0.0 && min(q.x,q.y) > 0.0 {
    let a = atan2(q.x,q.y)*r;
    if p.y < 0.0 {
      along = select(2.0*w+2.0*h+4.0*arc-a, w+a, p.x > 0.0);
    } else {
      along = select(2.0*w+h+2.0*arc+a, w+h+2.0*arc-a, p.x > 0.0);
    }
  } else if q.y >= q.x {
    along = select(w+h+2.0*arc+c.x-p.x, c.x+p.x, p.y < 0.0);
  } else {
    along = select(2.0*w+h+3.0*arc+c.y-p.y, w+arc+c.y+p.y, p.x > 0.0);
  }
  return along / (2.0*(w+h)+4.0*arc);
}

fn shade(uv: vec2f) -> vec4f {
  if uniforms.timing.w <= 0.0 { return vec4f(0.0); }
  let b = 0.5*nsh.size - vec2f(uniforms.shape.y + 0.9);
  if min(b.x,b.y) <= 0.5 { return vec4f(0.0); }
  let r = clamp(uniforms.shape.x - 0.9, 0.0, min(b.x,b.y));
  let mode = u32(uniforms.shape.z);
  let dark = uniforms.shape.w > 0.5;
  let p = (uv - vec2f(0.5)) * nsh.size;
  let c = b - vec2f(r);
  let q = abs(p) - c;
  let line = mode == 2u;
  let pulse = mode >= 3u;
  let inner = mode == 3u || line;
  let outer = mode == 4u;
  let width = uniforms.profile;
  let reach = min(width.y,min(b.x,b.y)*0.65);
  let d = select(length(max(q,vec2f(0.0))) + min(max(q.x,q.y),0.0) - r, p.y-b.y, line);
  let aa = 0.65 / max(1.0,nsh.scale);
  if abs(d) > reach+aa || (inner && d > aa) || (outer && d < -aa) ||
    (line && (c.x < 0.25 || abs(p.x) > c.x)) { return vec4f(0.0); }
  var progress: f32;
  if line { progress = (p.x+c.x)/(2.0*c.x); } else { progress = lap(p,c,q,r); }
  let phase = select(nsh.time,uniforms.timing.x,uniforms.timing.y > 0.5)/uniforms.timing.z;
  let head = select(fract(phase+0.16),0.5-0.44*cos(TAU*phase),line);
  let delta = select(fract(progress-head+0.5)-0.5, progress-head, line);
  let tail = select(select(-delta,2.2*delta,delta > 0.0),abs(delta),line);
  let peak = select(pow(clamp(1.0-tail/width.x,0.0,1.0),3.0),
    (0.55+0.45*cos(TAU*(phase-0.13)))*(0.68+0.32*cos(TAU*(progress-phase*0.24))), pulse);
  if peak < 0.002 { return vec4f(0.0); }
  let edge = abs(d);
  let on_side = select(select(1.0,1.0-smoothstep(-aa,aa,d),inner),smoothstep(-aa,aa,d),outer);
  let stroke = (1.0-smoothstep(max(0.0,width.z-aa),width.z+aa,edge))*0.93;
  let fall = 1.0-smoothstep(0.0,reach,edge);
  let halo = fall*fall * select(0.29,0.42,dark);
  let hue = ink(progress+phase*0.22);
  let rgb = mix(hue,vec3f(1.0),stroke*select(0.16,0.48,dark));
  let end = select(1.0,smoothstep(0.0,0.035,min(progress,1.0-progress)),line);
  let alpha = min(1.0,stroke+halo) * peak * on_side * end * uniforms.timing.w;
  return vec4f(rgb,alpha);
}
