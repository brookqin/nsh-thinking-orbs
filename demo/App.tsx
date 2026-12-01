import { computed, mount, Scroll, shadersAvailable, signal, Text, View, type JSX } from "nsh";
import { ThinkingOrb, type OrbRenderer, type OrbVariant } from "nsh-thinking-orbs";
function Action(props: { text: string; onPress: () => void }) {
  return <View role="button" accessibilityLabel={props.text} onPress={props.onPress}
    class="rounded-lg bg-secondary px-3 py-2"><Text class="text-secondary-foreground">{props.text}</Text></View>;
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
        <Text class="text-muted-foreground">{compare() ? "Matched pose: left Shader, right Canvas" : `${renderer()} · ${variant()} · ${quantity()} orbs`}</Text>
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
              {(i) => <ThinkingOrb testID={`orb-${i()}`} variant={variant()} renderer={renderer()} size={regular() ? "regular" : "small"} phase={frozen() ? 0.4 : undefined} visible={active()} />}
            </Each>
          </View>
        }>
          <View class="flex-row gap-6">
            <ThinkingOrb variant={variant()} renderer="shader" phase={0.4} label="Shader preview" size={regular() ? "regular" : "small"} />
            <ThinkingOrb variant={variant()} renderer="canvas" phase={0.4} label="Canvas preview" size={regular() ? "regular" : "small"} />
          </View>
        </If>
      </View>
    </Scroll>
  );
}
mount(App);
