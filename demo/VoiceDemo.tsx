import { effect, shadersAvailable, signal, Text, View } from "nsh";
import { Input, Slider } from "nsh/base";
import { VoiceDither } from "nsh-thinking-orbs";

type Renderer = "auto" | "canvas";

// Synthetic speech: independently timed syllables and pauses, not a sine loop.
export function sampleSpeech(random: () => number) {
  let start = 0;
  let end = 0;
  let peak = 0;
  let attack = 0;
  let remaining = 0;
  let lastTime = 0;
  return (now: number) => {
    // A suspended demo must not replay missed syllables on resume.
    if (now - lastTime > 1) end = now;
    lastTime = now;
    while (now >= end) {
      start = end;
      if (remaining === 0) {
        end += 0.12 + 0.32 * random();
        remaining = 3 + Math.floor(random() * 5);
        peak = 0;
      } else {
        end += 0.11 + 0.21 * random();
        peak = 0.27 + 0.70 * random();
        attack = 0.18 + 0.27 * random();
        remaining--;
      }
    }
    if (!peak) return 0;
    const x = (now - start) / (end - start);
    const smooth = (u: number) => u * u * (3 - 2 * u);
    return peak * smooth(x < attack ? x / attack : (1 - x) / (1 - attack));
  };
}
function Button(props: { label: string; onPress: () => void }) {
  return <View role="button" accessibilityLabel={props.label} onPress={props.onPress} class="rounded-lg bg-secondary px-3 py-2">
    <Text class="text-secondary-foreground">{props.label}</Text>
  </View>;
}
function Composer(props: { dark: boolean; level: number; renderer: Renderer; playing: boolean; show: boolean; variation: number; seed: number; glow: number }) {
  const message = signal("");
  const sent = signal("");
  return <View class="gap-2">
    <Text class="text-muted-foreground">{props.dark ? "Dark composer" : "Light composer"}</Text>
    <View class={props.dark
      ? "relative overflow-hidden rounded-2xl border border-[#303742] bg-[#171b24] p-3"
      : "relative overflow-hidden rounded-2xl border border-[#d9dfe8] bg-[#f8fafc] p-3"}
      style={{ height: 112, width: "100%", maxWidth: 450 }}>
      <VoiceDither level={props.level} renderer={props.renderer} darkSurface={props.dark}
        active={props.show} glow={props.glow} variation={props.variation} seed={props.seed} phase={props.playing ? undefined : 0.4}
        overlayStyle={{ position: "absolute", top: 0, left: 0, right: 0, bottom: 0 }} />
      <Input testID={props.dark ? "dark-composer" : "light-composer"} value={message()}
        onChange={({ value }) => message.set(value)} placeholder="Try typing over the effect…"
        class={props.dark ? "text-[#f4f7fb]" : "text-[#18212e]"} />
      <View class="flex-1" />
      <View role="button" accessibilityLabel={props.dark ? "Send dark message" : "Send light message"}
        onPress={() => { sent.set(message() || "empty draft"); message.set(""); }}
        class={props.dark ? "self-end rounded-lg bg-[#333d4c] px-3 py-1" : "self-end rounded-lg bg-[#dce5f0] px-3 py-1"}>
        <Text class={props.dark ? "text-white" : "text-[#273444]"}>Send</Text>
      </View>
    </View>
    <If when={sent() !== ""}>
      <Text class="text-muted-foreground">{`Sent locally: ${sent()}`}</Text>
    </If>
  </View>;
}

export function VoiceDemo() {
  const level = signal(0.64);
  const live = signal(false);
  const on = signal(true);
  const renderer = signal<Renderer>("auto");
  const organic = signal(true);
  const seed = signal(0);
  const halo = signal(true);
  effect(() => {
    if (!live()) return;
    const started = Date.now();
    const meter = sampleSpeech(Math.random);
    const timer = setInterval(() => level.set(meter((Date.now() - started) * 0.001)), 40);
    return () => clearInterval(timer);
  });
  function manual(value: number) { live.set(false); level.set(value); }
  return <View class="gap-4">
    <Text class="text-lg font-semibold text-foreground">Voice Dither</Text>
    <Text class="text-muted-foreground">Synthetic levels only · no microphone access</Text>
    <Text class="text-muted-foreground">{renderer() === "auto" && shadersAvailable() ? "WGSL Shader" : "Rust Canvas"}</Text>
    <View class="flex-row flex-wrap gap-2">
      <Button label={live() ? "Stop demo" : "Play demo"} onPress={() => live.set(!live())} />
      <Button label="Shader" onPress={() => renderer.set("auto")} />
      <Button label="Canvas" onPress={() => renderer.set("canvas")} />
      <Button label="Low level" onPress={() => manual(0.18)} />
      <Button label="High level" onPress={() => manual(0.82)} />
      <Button label="Silence" onPress={() => manual(0)} />
      <Button label={on() ? "Hide effect" : "Show effect"} onPress={() => on.set(!on())} />
    </View>
    <View class="flex-row flex-wrap gap-2">
      <Button label="Organic" onPress={() => organic.set(true)} />
      <Button label="Classic" onPress={() => organic.set(false)} />
      <Button label={halo() ? "Halo on" : "Halo off"} onPress={() => halo.set(!halo())} />
      <Button label="New pattern" onPress={() => { organic.set(true); seed.set((seed() + 1) % 65536); }} />
      <Text class="self-center text-muted-foreground">{organic() ? `Organic · seed ${seed()}` : "Classic · regular contour"}</Text>
    </View>
    <View class="gap-1" style={{ width: "100%", maxWidth: 450 }}>
      <Text class="text-muted-foreground">{`Voice level ${Math.round(level() * 100)}%`}</Text>
      <Slider accessibilityLabel="Voice level" value={level()} min={0} max={1} step={0.01}
        class="w-full" trackClass="h-6 justify-center" indicatorClass="h-1.5 rounded-full bg-muted"
        rangeClass="rounded-full bg-[#347cce]" thumbClass="size-4 rounded-full bg-[#347cce]"
        onChange={({ value }) => { if (typeof value === "number") manual(value); }} />
    </View>
    <Composer dark level={level()} renderer={renderer()} playing={live()} show={on()} variation={organic() ? 0.85 : 0} seed={seed()} glow={halo() ? 0.72 : 0} />
    <Composer dark={false} level={level()} renderer={renderer()} playing={live()} show={on()} variation={organic() ? 0.85 : 0} seed={seed()} glow={halo() ? 0.72 : 0} />
  </View>;
}
