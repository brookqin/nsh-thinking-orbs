import { mount, shadersAvailable, signal, Text, View } from "nsh";
import { ThinkingOrb, type OrbRenderer } from "nsh-thinking-orbs";

export function mountBench(renderer: OrbRenderer, n: number) {
  const indices = Array.from({ length: n }, (_, i) => i);
  mount(() => {
    const visible = signal(true);
    return (
      <View class="flex-1 gap-4 p-5 bg-background">
        <View role="button" accessibilityLabel="Pause orbs" onPress={() => visible.set(false)}>
          <Text class="text-foreground">{visible() ? "Pause orbs" : "Paused"}</Text>
        </View>
        <Text class="text-foreground">{shadersAvailable() ? "Shader available" : "Shader unavailable"}</Text>
        <View class="flex-row flex-wrap gap-2" style={{ width: 568 }}>
          <Each of={indices}>
            {(i) => <ThinkingOrb renderer={renderer} variant="searching" visible={visible()} testID={`orb-${i()}`} />}
          </Each>
        </View>
      </View>
    );
  });
}
