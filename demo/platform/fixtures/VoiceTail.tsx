import { mount, signal, Text, View } from "nsh";
import { VoiceDither } from "nsh-thinking-orbs";

mount(() => {
  const level = signal(0.82);
  return <View class="gap-4 p-4">
    <View accessibilityLabel="Fade shortly" role="button" onPress={() => setTimeout(() => level.set(0), 850)}>
      <Text>{level() > 0 ? "Fade shortly" : "Target is silent"}</Text>
    </View>
    <View class="overflow-hidden bg-[#171b24]" style={{ width: 410, height: 112 }}>
      <VoiceDither level={level()} phase={0.4} darkSurface />
    </View>
    <View class="overflow-hidden bg-[#171b24]" style={{ width: 410, height: 112 }}>
      <VoiceDither level={level()} phase={0.4} darkSurface renderer="canvas" />
    </View>
  </View>;
});
