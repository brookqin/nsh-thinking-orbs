import { effect, shadersAvailable, signal, Text, View } from "nsh";
import { Slider } from "nsh/base";
import { VoiceRing } from "nsh-thinking-orbs";
import { sampleSpeech } from "./VoiceDemo";

type State = "idle" | "listening" | "speaking" | "processing";
const states: readonly [string, State][] = [
  ["Idle", "idle"], ["Listening", "listening"], ["Speaking", "speaking"], ["Processing", "processing"],
];

function Button(props: { text: string; onPress: () => void }) {
  return <View role="button" accessibilityLabel={props.text} onPress={props.onPress}
    class="rounded-lg bg-secondary px-3 py-2">
    <Text class="text-secondary-foreground">{props.text}</Text>
  </View>;
}

export function RingDemo() {
  const state = signal<State>("listening");
  const level = signal(0.64);
  const direction = signal(0);
  const live = signal(false);
  const moving = signal(false);
  const canvas = signal(false);
  const dark = signal(true);
  const ink = signal("");
  effect(() => {
    if (!live()) return;
    const start = Date.now();
    const sample = sampleSpeech(Math.random);
    const timer = setInterval(() => level.set(sample((Date.now() - start) / 1000)), 40);
    return () => clearInterval(timer);
  });
  return <View class="gap-4">
    <Text class="text-lg font-semibold text-foreground">Voice Ring</Text>
    <Text class="text-muted-foreground">Spectrum and Mono · synthetic voice only</Text>
    <Text class="text-muted-foreground">{`${state()} · ${!canvas() && shadersAvailable() ? "WGSL Shader" : "Rust Canvas"}`}</Text>
    <View class="flex-row flex-wrap gap-2">
      <Each of={states}>{(mode) => <Button text={mode()[0]} onPress={() => {
        const value = mode()[1];
        state.set(value);
        if (value === "idle" || value === "processing") live.set(false);
        if (value === "processing") moving.set(true);
      }} />}</Each>
      <Button text={live() ? "Stop demo" : "Play demo"} onPress={() => {
        if (live()) { live.set(false); moving.set(false); }
        else {
          if (state() === "idle" || state() === "processing") state.set("listening");
          moving.set(true);
          live.set(true);
        }
      }} />
      <Button text={moving() ? "Freeze motion" : "Animate motion"} onPress={() => moving.set(!moving())} />
    </View>
    <View class="flex-row flex-wrap gap-2">
      <Button text="Shader" onPress={() => canvas.set(false)} />
      <Button text="Canvas" onPress={() => canvas.set(true)} />
      <Button text={dark() ? "Light surface" : "Dark surface"} onPress={() => dark.set(!dark())} />
      <Button text="Lean left" onPress={() => direction.set(-1)} />
      <Button text="Center" onPress={() => direction.set(0)} />
      <Button text="Lean right" onPress={() => direction.set(1)} />
      <Button text={ink() ? "Default spectrum" : "Cool tint"} onPress={() => ink.set(ink() ? "" : "#29d6bf")} />
    </View>
    <View class="gap-1" style={{ width: "100%", maxWidth: 480 }}>
      <Text class="text-muted-foreground">{`Voice level ${Math.round(level() * 100)}%`}</Text>
      <Slider accessibilityLabel="Ring level" value={level()} min={0} max={1} step={0.01}
        class="w-full" trackClass="h-6 justify-center" indicatorClass="h-1.5 rounded-full bg-muted"
        rangeClass="rounded-full bg-[#347cce]" thumbClass="size-4 rounded-full bg-[#347cce]"
        onChange={({ value }) => {
          if (typeof value !== "number") return;
          live.set(false); level.set(value);
          if (state() === "idle" || state() === "processing") state.set("listening");
        }} />
    </View>
    <View class="flex-row flex-wrap gap-3">
      <Each of={["ring", "mono"] as const}>{(kind) =>
        <View class={dark() ? "gap-2 rounded-2xl bg-[#14161e] p-3" : "gap-2 rounded-2xl bg-[#f0f3f8] p-3"}>
          <Text class={dark() ? "font-semibold text-white" : "font-semibold text-[#192332]"}>{kind() === "ring" ? "Spectrum" : "Mono"}</Text>
          <View style={{ width: 250, height: 200 }}>
            <VoiceRing fill variant={kind()} state={state()} level={level()} direction={direction()}
              tint={ink() || undefined} darkSurface={dark()} renderer={canvas() ? "canvas" : "auto"}
              phase={moving() ? undefined : 1.35} label={kind() === "ring" ? "Spectrum voice ring" : "Mono voice ring"} />
          </View>
        </View>}
      </Each>
    </View>
  </View>;
}
