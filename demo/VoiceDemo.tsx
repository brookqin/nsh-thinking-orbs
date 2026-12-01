import { effect, shadersAvailable, signal, Text, View } from "nsh";
import { Input, Slider } from "nsh/base";
import { VoiceDither } from "nsh-thinking-orbs";

type Renderer = "auto" | "canvas";
function Button(props: { label: string; onPress: () => void }) {
  return <View role="button" accessibilityLabel={props.label} onPress={props.onPress} class="rounded-lg bg-secondary px-3 py-2">
    <Text class="text-secondary-foreground">{props.label}</Text>
  </View>;
}
function Composer(props: { dark: boolean; level: number; renderer: Renderer; playing: boolean; show: boolean }) {
  const message = signal("");
  const sent = signal("");
  return <View class="gap-2">
    <Text class="text-muted-foreground">{props.dark ? "Dark composer" : "Light composer"}</Text>
    <View class={props.dark
      ? "relative overflow-hidden rounded-2xl border border-[#303742] bg-[#171b24] p-3"
      : "relative overflow-hidden rounded-2xl border border-[#d9dfe8] bg-[#f8fafc] p-3"}
      style={{ height: 112, width: "100%", maxWidth: 450 }}>
      <VoiceDither level={props.level} renderer={props.renderer} darkSurface={props.dark}
        active={props.show} phase={props.playing ? undefined : 0.4}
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
  effect(() => {
    if (!live()) return;
    const started = Date.now();
    const timer = setInterval(() => {
      const t = (Date.now() - started) * 0.001;
      const syllable = (0.5 + 0.5 * Math.sin(t * 8 + 0.72 * Math.sin(t * 3.2))) ** 1.35;
      const phrase = 0.54 + 0.46 * Math.sin(t * 1.85) ** 2;
      level.set(0.10 + 0.82 * syllable * phrase);
    }, 40);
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
    <View class="gap-1" style={{ width: "100%", maxWidth: 450 }}>
      <Text class="text-muted-foreground">{`Voice level ${Math.round(level() * 100)}%`}</Text>
      <Slider accessibilityLabel="Voice level" value={level()} min={0} max={1} step={0.01}
        class="w-full" trackClass="h-6 justify-center" indicatorClass="h-1.5 rounded-full bg-muted"
        rangeClass="rounded-full bg-[#347cce]" thumbClass="size-4 rounded-full bg-[#347cce]"
        onChange={({ value }) => { if (typeof value === "number") manual(value); }} />
    </View>
    <Composer dark level={level()} renderer={renderer()} playing={live()} show={on()} />
    <Composer dark={false} level={level()} renderer={renderer()} playing={live()} show={on()} />
  </View>;
}
