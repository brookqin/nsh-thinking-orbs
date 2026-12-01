export type OrbVariant = "searching" | "breathing";
export type OrbSize = "small" | "regular";
export const TAU = 2 * Math.PI;
export const pi = Math.PI;
export const sphereR = 0.78;
export const rows = (small: boolean) => small ? 8 : 12;
export const columns = (small: boolean) => small ? 12 : 18;
export const ringCount = (small: boolean) => small ? 24 : 40;
export const ringRadius = (angle: number, time: number) =>
  0.66 + 0.065 * Math.sin(2.5 * time) + 0.07 * Math.cos(3 * angle - 1.6 * time);
export function scanInk(angle: number, time: number, depth: number) {
  const scan = Math.pow(Math.max(0, Math.cos(angle - 1.42 * Math.sin(1.6 * time))), 18);
  return (0.19 + 0.71 * scan) * (0.30 + 0.70 * depth);
}
export function forEachDot(variant: OrbVariant, small: boolean, time: number,
  emit: (x: number, y: number, r: number, alpha: number) => void) {
  if (variant === "breathing") {
    const n = ringCount(small);
    for (let j = 0; j < n; j++) {
      const a = j * TAU / n;
      const r = ringRadius(a, time);
      emit(r * Math.cos(a), r * Math.sin(a), small ? 0.042 : 0.030,
        0.37 + 0.53 * (0.5 + 0.5 * Math.cos(a - time * 2)));
    }
    return;
  }
  const nr = rows(small), nc = columns(small), step = pi / nc;
  for (let i = 0; i < nr; i++) {
    const y = sphereR * (2 * (i + 0.5) / nr - 1);
    const rx = Math.sqrt(sphereR * sphereR - y * y);
    for (let j = 0; j < nc; j++) {
      const a = -pi / 2 + (j + (i % 2 === 0 ? 0.4 : 0.65)) * step;
      const depth = Math.cos(a);
      const radius = Math.min(small ? 0.047 : 0.032, 0.39 * rx * step * depth);
      emit(rx * Math.sin(a), y, radius, scanInk(a, time, depth));
    }
  }
}
