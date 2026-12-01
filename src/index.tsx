import { batch, Canvas, colorScheme, effect, lifecycle, reduceMotion, Shader, shadersAvailable, signal, View } from "nsh";
import { forEachDot, TAU, type OrbSize, type OrbVariant } from "./geometry";
import { ORB_SHADER } from "./shader";
export type { OrbSize, OrbVariant };
export type OrbRenderer = "auto" | "shader" | "canvas";
export interface ThinkingOrbProps {
  variant?: OrbVariant;
  size?: OrbSize;
  color?: string;
  renderer?: OrbRenderer;
  active?: boolean;
  /** Set false when a custom list or host knows this item is not visible. */
  visible?: boolean;
  /** Fix the pose at this time in seconds. Useful for a snapshot or comparison. */
  phase?: number;
  /** Leave unset when a nearby visible status already describes the animation. */
  label?: string;
  testID?: string;
}

// Canvas instances share one display callback, removed when the last active
// Canvas unmounts or pauses. The Shader path does not subscribe to it.
const callbacks = new Set<(time: number) => void>();
let handle: number | undefined;
function tick(time: number) {
  handle = undefined;
  batch(() => { for (const cb of callbacks) cb(time); });
  requestNext();
}
function requestNext() {
  if (handle === undefined && callbacks.size) handle = requestAnimationFrame(tick);
}
function subscribe(cb: (time: number) => void) {
  callbacks.add(cb);
  requestNext();
  return () => {
    callbacks.delete(cb);
    if (!callbacks.size && handle !== undefined) {
      cancelAnimationFrame(handle);
      handle = undefined;
    }
  };
}
function CanvasOrb(props: ThinkingOrbProps & { animate: boolean }) {
  const time = signal(0);
  let seconds = 0;
  effect(() => {
    if (!props.animate) return;
    let last: number | undefined;
    return subscribe((stamp) => {
      if (last !== undefined) seconds += Math.max(0, Math.min(100, stamp - last)) / 1000;
      last = stamp;
      time.set(seconds);
    });
  });
  return (
    <Canvas style={{ flex: 1 }} draw={(cx, { width, height }) => {
      const scale = Math.min(width, height) * 0.5;
      const t = reduceMotion() ? 0 : props.phase ?? time();
      cx.fillStyle = props.color ?? (colorScheme() === "dark" ? "#cbd5e1" : "#253652");
      forEachDot(props.variant ?? "searching", props.size === "small", t, (x, y, r, alpha) => {
        cx.globalAlpha = alpha;
        cx.beginPath();
        cx.arc(width * 0.5 + x * scale, height * 0.5 + y * scale, r * scale, 0, TAU);
        cx.fill();
      });
    }} />
  );
}
export function ThinkingOrb(props: ThinkingOrbProps) {
  const edge = () => props.size === "small" ? 32 : 64;
  const animate = () => props.active !== false && props.visible !== false && lifecycle() !== "background" && !reduceMotion() && props.phase === undefined;
  const tint = () => props.color ?? (colorScheme() === "dark" ? "#cbd5e1" : "#253652");
  return (
    <View
      testID={props.testID}
      style={{ width: edge(), height: edge(), flexShrink: 0 }}
      accessible={!!props.label}
      role={props.label ? "image" : "none"}
      accessibilityLabel={props.label}
      accessibilityElementsHidden={!props.label}
    >
      <If when={props.renderer !== "canvas" && shadersAvailable()} else={<CanvasOrb {...props} animate={animate()} />}>
        <Shader
          source={ORB_SHADER}
          style={{ flex: 1 }}
          paused={!animate()}
          uniforms={{
            tint: tint(),
            mode: props.variant === "breathing" ? 1 : 0,
            small: props.size === "small" ? 1 : 0,
            still: props.phase !== undefined || reduceMotion() ? 1 : 0,
            phase: reduceMotion() ? 0 : props.phase ?? 0,
          }}
        />
      </If>
    </View>
  );
}
