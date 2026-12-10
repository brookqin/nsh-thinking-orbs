import { computed, mount, Scroll, shadersAvailable, signal, Text, View, type JSX } from "nsh";
import { ThinkingOrb } from "nsh-thinking-orbs";
import { VoiceDemo } from "./VoiceDemo";
import { RingDemo } from "./RingDemo";
import { BeamDemo } from "./BeamDemo";
type OrbRenderer = "shader" | "canvas";
const presets = [
  ["working", "Working", 1.885, 3.9],
  ["searching", "Searching", 2.015, 2.665],
  ["solving", "Solving", 1.82, 1.95],
  ["listening", "Listening", 4.388, 3.998],
  ["connecting", "Connecting", 3.315, 6.63],
  ["weaving", "Weaving", 1.625, 2.75],
  ["composing", "Composing", 2.34, 3.12],
  ["breathing", "Breathing", 3.24, 3.78],
  ["shaping", "Shaping", 2.405, 2.08],
] as const;
type OrbVariant = typeof presets[number][0];
function canUseShader(variant: OrbVariant) {
  return (variant === "searching" || variant === "breathing") && shadersAvailable();
}
function Action(props: { text: string; onPress: () => void }) {
  return <View role="button" accessibilityLabel={props.text} onPress={props.onPress}
    class="rounded-lg bg-secondary px-3 py-2"><Text class="text-secondary-foreground">{props.text}</Text></View>;
}
function Preview(props: { dark: boolean; renderer: OrbRenderer; variant: OrbVariant; regular: boolean; live: boolean }) {
  const speed = () => presets.find(([name]) => name === props.variant)![props.regular ? 2 : 3];
  return (
    <View class={props.dark ? "gap-2 rounded-xl bg-[#151922] p-4" : "gap-2 rounded-2xl bg-[#f4f5f6] p-4"}>
      <Text class={props.dark ? "text-white" : "text-black"}>{`${props.dark ? "Dark" : "Light"} · ${props.renderer}`}</Text>
      <View style={{ width: props.regular ? 136 : 52, height: props.regular ? 94 : 32 }}>
        <ThinkingOrb
          fill
          darkSurface={props.dark}
          variant={props.variant}
          renderer={props.renderer}
          phase={props.live ? undefined : 1.7 / speed()}
          label={`${props.dark ? "Dark" : "Light"} ${props.renderer} preview`}
          size={props.regular ? "regular" : "small"}
        />
      </View>
    </View>
  );
}
function App(): JSX.Element {
  const renderer = signal<OrbRenderer>("shader");
  const variant = signal<OrbVariant>("searching");
  const quantity = signal(1);
  const items = computed(() => Array.from({ length: quantity() }, (_, i) => i));
  const frozen = signal(false);
  const regular = signal(true);
  const compare = signal(true);
  const active = signal(true);
  const playComparison = signal(false);
  const overview = signal(false);
  const page = signal<"orbs" | "dither" | "ring" | "beam">("orbs");
  const effective = () => renderer() === "shader" && canUseShader(variant()) ? "shader" : "canvas";
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-5">
        <Text class="text-2xl font-semibold text-foreground">Thinking Orbs Lab</Text>
        <If when={page() !== "orbs" || !overview()}>
          <View class="flex-row flex-wrap gap-2">
            <If when={page() !== "orbs"}>
              <Action text="Back to Orbs" onPress={() => page.set("orbs")} />
            </If>
            <If when={page() !== "dither"}>
              <Action text="Voice Dither" onPress={() => page.set("dither")} />
            </If>
            <If when={page() !== "ring"}>
              <Action text="Voice Ring" onPress={() => page.set("ring")} />
            </If>
            <If when={page() !== "beam"}>
              <Action text="Border Beam" onPress={() => page.set("beam")} />
            </If>
          </View>
        </If>
        <If when={page() !== "orbs"} else={
          <View class="gap-4">
            <Text class="text-muted-foreground">{overview() ? "Nine original states · light and dark · select any card"
              : !compare() ? `${effective()} · ${variant()} · ${quantity()} orbs`
              : canUseShader(variant()) ? (playComparison() ? "Live Shader and Canvas on light and dark surfaces"
                  : "Same phase, two engines, on light and dark surfaces")
              : `${variant()} · Rust Canvas on light and dark surfaces`}</Text>
            <If when={!overview()}>
              <Text class="text-muted-foreground">{canUseShader(variant()) ? "Shader available"
                : "Rust Canvas · reference geometry"}</Text>
            </If>
            <View class="flex-row flex-wrap gap-2">
              <Action text={overview() ? "Back" : "All effects"} onPress={() => overview.set(!overview())} />
              <If when={!overview()}>
                <Action text="Compare" onPress={() => compare.set(!compare())} />
                <Action text="Shader" onPress={() => { renderer.set("shader"); compare.set(false); overview.set(false); }} />
                <Action text="Canvas" onPress={() => { renderer.set("canvas"); compare.set(false); overview.set(false); }} />
                <Action text="1 orb" onPress={() => { quantity.set(1); compare.set(false); overview.set(false); }} />
                <Action text="16 orbs" onPress={() => { quantity.set(16); compare.set(false); overview.set(false); }} />
                <Action text="64 orbs" onPress={() => { quantity.set(64); compare.set(false); overview.set(false); }} />
                <Action text="Size" onPress={() => regular.set(!regular())} />
                <Action text={compare() ? (playComparison() ? "Still" : "Play") : "Freeze"}
                  onPress={() => compare() ? playComparison.set(!playComparison()) : frozen.set(!frozen())} />
                <Action text="Visibility" onPress={() => active.set(!active())} />
              </If>
            </View>
            <If when={!overview()}>
              <View class="flex-row flex-wrap gap-2">
                <Each of={presets}>{(preset) => <Action text={preset()[1]} onPress={() => { variant.set(preset()[0]); overview.set(false); }} />}</Each>
              </View>
            </If>
            <If when={!overview()} else={
              <View class="flex-row flex-wrap gap-3">
                <Each of={presets}>{(preset) =>
                  <View class="gap-2 rounded-xl bg-secondary p-3" style={{ width: 192 }}
                    role="button" accessibilityLabel={`Open ${preset()[1]}`}
                    onPress={() => { variant.set(preset()[0]); compare.set(true); overview.set(false); }}>
                    <Text class="font-semibold text-secondary-foreground">{preset()[1]}</Text>
                    <View class="flex-row gap-2">
                      <View class="items-center rounded-lg bg-[#f4f5f6] p-1.5" style={{ width: 78 }}>
                        <ThinkingOrb variant={preset()[0]} renderer="canvas" phase={1.7 / preset()[2]} darkSurface={false} />
                      </View>
                      <View class="items-center rounded-lg bg-[#151922] p-1.5" style={{ width: 78 }}>
                        <ThinkingOrb variant={preset()[0]} renderer="canvas" phase={1.7 / preset()[2]} darkSurface />
                      </View>
                    </View>
                  </View>
                }</Each>
              </View>
            }>
              <If when={compare()} else={
                <View class="flex-row flex-wrap gap-2" style={{ maxWidth: regular() ? 570 : 318 }}>
                  <Each of={items()}>
                    {(i) => <View testID={`orb-${i()}`}><ThinkingOrb variant={variant()} renderer={renderer()} size={regular() ? "regular" : "small"} phase={frozen() ? 0.4 : undefined} visible={active()} /></View>}
                  </Each>
                </View>
              }>
                <If when={canUseShader(variant())} else={
                  <View class="flex-row flex-wrap gap-4">
                    <Preview dark={false} renderer="canvas" variant={variant()} regular={regular()} live={playComparison()} />
                    <Preview dark renderer="canvas" variant={variant()} regular={regular()} live={playComparison()} />
                  </View>
                }>
                  <View class="gap-3">
                    <View class="flex-row flex-wrap gap-4">
                      <Preview dark={false} renderer="shader" variant={variant()} regular={regular()} live={playComparison()} />
                      <Preview dark={false} renderer="canvas" variant={variant()} regular={regular()} live={playComparison()} />
                    </View>
                    <View class="flex-row flex-wrap gap-4">
                      <Preview dark renderer="shader" variant={variant()} regular={regular()} live={playComparison()} />
                      <Preview dark renderer="canvas" variant={variant()} regular={regular()} live={playComparison()} />
                    </View>
                  </View>
                </If>
            </If>
            </If>
          </View>
        }>
          <If when={page() === "beam"} else={
            <If when={page() === "ring"} else={<VoiceDemo />}>
              <RingDemo />
            </If>
          }>
            <BeamDemo />
          </If>
        </If>
      </View>
    </Scroll>
  );
}
mount(App);
