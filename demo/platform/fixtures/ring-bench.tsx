import { mount, shadersAvailable, signal, Text, View } from "nsh";
import { VoiceRing } from "nsh-thinking-orbs";

export function mountRingBench(renderer: "shader" | "canvas", n: number, variant: "ring" | "mono") {
  const indices = Array.from({ length: n }, (_, i) => i);
  mount(() => {
    const paused = signal(false);
    return <View class="flex-1 gap-3 p-4 bg-[#14161e]">
      <View role="button" accessibilityLabel="Pause rings" onPress={() => paused.set(true)}>
        <Text class="text-white">{paused() ? "Paused" : "Pause rings"}</Text>
      </View>
      <Text class="text-white">{shadersAvailable() ? "Shader available" : "Shader unavailable"}</Text>
      <View class="flex-row flex-wrap gap-2" style={{ width: 540 }}>
        <Each of={indices}>{(i) => <View testID={`voice-ring-${i()}`}>
          <VoiceRing variant={variant} renderer={renderer} state="speaking"
            level={0.64} size={128} darkSurface paused={paused()} />
        </View>}</Each>
      </View>
    </View>;
  });
}
