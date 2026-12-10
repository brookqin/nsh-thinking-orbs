import { shadersAvailable, signal, Text, View } from "nsh";
import { Input } from "nsh/base";
import { BorderBeam } from "nsh-thinking-orbs";

const sizes = [["md", "Travel"], ["sm", "Compact"], ["line", "Bottom line"],
  ["pulse-inner", "Inward pulse"], ["pulse-outside", "Outward pulse"]] as const;
const palettes = [["colorful", "Colorful"], ["mono", "Mono"], ["ocean", "Ocean"], ["sunset", "Sunset"]] as const;
type BeamSize = typeof sizes[number][0];
type Palette = typeof palettes[number][0];

function Action(props: { label: string; selected?: boolean; onPress: () => void }) {
  return <View role="button" accessibilityLabel={props.label} onPress={props.onPress}
    class={props.selected ? "rounded-lg bg-[#4634ab] px-3 py-2" : "rounded-lg bg-secondary px-3 py-2"}>
    <Text class={props.selected ? "text-white" : "text-secondary-foreground"}>{props.label}</Text>
  </View>;
}

export function BeamDemo() {
  const size = signal<BeamSize>("md");
  const palette = signal<Palette>("colorful");
  const renderer = signal<"auto" | "canvas">("auto");
  const moving = signal(true);
  const still = signal<number | undefined>(undefined);
  const light = signal(false);
  const draft = signal("");
  const sent = signal("");
  const gpu = () => renderer() === "auto" && shadersAvailable();
  const surface = () => light() ? "light" : "dark";
  const card = () => light() ? "#f6f7ff" : "#14172b";
  const ink = () => light() ? "#1c1a32" : "#f5f3ff";
  const sub = () => light() ? "#57566f" : "#aaaac8";
  return <View class="gap-4">
    <Text class="text-xl font-semibold text-foreground">Border Beam</Text>
    <Text class="text-muted-foreground">{gpu() ? "WGSL Shader" : "Rust Canvas"}</Text>
    <View class="flex-row flex-wrap gap-2">
      <Each of={sizes}>{(item) => <Action label={item()[1]} selected={size() === item()[0]} onPress={() => size.set(item()[0])} />}</Each>
    </View>
    <View class="flex-row flex-wrap gap-2">
      <Each of={palettes}>{(item) => <Action label={item()[1]} selected={palette() === item()[0]} onPress={() => palette.set(item()[0])} />}</Each>
    </View>
    <View class="flex-row flex-wrap gap-2">
      <Action label="Shader" selected={renderer() === "auto"} onPress={() => renderer.set("auto")} />
      <Action label="Canvas" selected={renderer() === "canvas"} onPress={() => renderer.set("canvas")} />
      <Action label={moving() ? "Pause beam" : "Resume beam"} onPress={() => { still.set(undefined); moving.set(!moving()); }} />
      <Action label="Phase A" onPress={() => still.set(0.25)} />
      <Action label="Phase B" onPress={() => still.set(1.65)} />
      <Action label={light() ? "Dark surface" : "Light surface"} onPress={() => light.set(!light())} />
    </View>
    <View class="gap-4 rounded-2xl px-6 py-5" style={{ backgroundColor: light() ? "#e8e9fa" : "#090b16" }}>
      <View testID="beam-card" class="relative gap-2 p-5"
        style={{ borderRadius: 20, backgroundColor: card(), borderWidth: 1, borderColor: light() ? "#ced0e7" : "#303454" }}>
        <Text class="text-lg font-semibold" style={{ color: ink() }}>Generating a draft</Text>
        <Text style={{ color: sub() }}>The light follows the border. Your content stays untouched.</Text>
        <BorderBeam size={size()} colorVariant={palette()} borderRadius={20}
          theme={surface()} renderer={renderer()} active={moving()} phase={still()} />
      </View>
      <View class="relative flex-row items-center gap-3 px-3 py-2"
        style={{ borderRadius: 14, backgroundColor: card(), borderWidth: 1, borderColor: light() ? "#ced0e7" : "#303454" }}>
        <View class="flex-1">
          <Input testID="beam-input" value={draft()} onChange={({ value }) => draft.set(value)}
            placeholder="Type through the glow…" style={{ color: ink() }} />
        </View>
        <Action label="Send draft" onPress={() => sent.set(draft())} />
        <BorderBeam size="line" colorVariant={palette()} borderRadius={14}
          theme={surface()} renderer={renderer()} active={moving()} phase={still()} />
      </View>
    </View>
    <If when={sent() !== ""}><Text>{`Sent: ${sent()}`}</Text></If>
  </View>;
}
