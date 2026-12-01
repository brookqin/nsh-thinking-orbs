import { computed, mount, Scroll, shadersAvailable, signal, Text, View, type JSX } from "nsh";
import { ThinkingOrb } from "nsh-thinking-orbs";
type OrbRenderer = "shader" | "canvas";
type OrbVariant = "searching" | "breathing";
function Action(props: { text: string; onPress: () => void }) {
  return <View role="button" accessibilityLabel={props.text} onPress={props.onPress}
    class="rounded-lg bg-secondary px-3 py-2"><Text class="text-secondary-foreground">{props.text}</Text></View>;
}
function Preview(props: { dark: boolean; renderer: OrbRenderer; variant: OrbVariant; regular: boolean }) {
  return (
    <View class={props.dark ? "gap-2 rounded-xl bg-[#151922] p-4" : "gap-2 rounded-2xl bg-[#f4f5f6] p-4"}>
      <Text class={props.dark ? "text-white" : "text-black"}>{`${props.dark ? "Dark" : "Light"} · ${props.renderer}`}</Text>
      <View style={{ width: props.regular ? 136 : 52, height: props.regular ? 94 : 32 }}>
        <ThinkingOrb
          fill
          darkSurface={props.dark}
          variant={props.variant}
          renderer={props.renderer}
          phase={1.7 / (props.variant === "searching" ? (props.regular ? 2.015 : 2.665) : (props.regular ? 3.24 : 3.78))}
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
  return (
    <Scroll class="flex-1 bg-background">
      <View class="gap-4 p-5">
        <Text class="text-2xl font-semibold text-foreground">Thinking Orbs Lab</Text>
        <Text class="text-muted-foreground">{compare() ? "Same phase, two engines, on light and dark surfaces" : `${renderer()} · ${variant()} · ${quantity()} orbs`}</Text>
        <Text class="text-muted-foreground">{shadersAvailable() ? "Shader available" : "Shader unavailable · Canvas fallback"}</Text>
        <View class="flex-row flex-wrap gap-2">
          <Action text="Compare" onPress={() => compare.set(!compare())} />
          <Action text="Shader" onPress={() => { renderer.set("shader"); compare.set(false); }} />
          <Action text="Canvas" onPress={() => { renderer.set("canvas"); compare.set(false); }} />
          <Action text="Searching" onPress={() => variant.set("searching")} />
          <Action text="Breathing" onPress={() => variant.set("breathing")} />
          <Action text="1 orb" onPress={() => { quantity.set(1); compare.set(false); }} />
          <Action text="16 orbs" onPress={() => { quantity.set(16); compare.set(false); }} />
          <Action text="64 orbs" onPress={() => { quantity.set(64); compare.set(false); }} />
          <Action text="Size" onPress={() => regular.set(!regular())} />
          <Action text="Freeze" onPress={() => frozen.set(!frozen())} />
          <Action text="Visibility" onPress={() => active.set(!active())} />
        </View>
        <If when={compare()} else={
          <View class="flex-row flex-wrap gap-2" style={{ maxWidth: regular() ? 570 : 318 }}>
            <Each of={items()}>
              {(i) => <View testID={`orb-${i()}`}><ThinkingOrb variant={variant()} renderer={renderer()} size={regular() ? "regular" : "small"} phase={frozen() ? 0.4 : undefined} visible={active()} /></View>}
            </Each>
          </View>
        }>
          <View class="gap-3">
            <View class="flex-row flex-wrap gap-4">
              <Preview dark={false} renderer="shader" variant={variant()} regular={regular()} />
              <Preview dark={false} renderer="canvas" variant={variant()} regular={regular()} />
            </View>
            <View class="flex-row flex-wrap gap-4">
              <Preview dark renderer="shader" variant={variant()} regular={regular()} />
              <Preview dark renderer="canvas" variant={variant()} regular={regular()} />
            </View>
          </View>
        </If>
      </View>
    </Scroll>
  );
}
mount(App);
