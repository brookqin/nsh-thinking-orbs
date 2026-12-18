# NSH Thinking Orbs

Transparent, depth-shaded activity indicators for [Native Shell](https://nsh.dev/).
The implementation is a Rust nshm. Rust and TSX use the same component, and
both renderers leave all surrounding UI to the caller.

| Variant | Motion |
| --- | --- |
| `working` | Particles on tilted orbits with dotted trails |
| `searching` (default) | A rotating globe with a sweeping meridian |
| `solving` | A globe whose bands scramble, then unwind |
| `listening` | Two waves rolling through the rings of a sphere |
| `connecting` | Drifting constellation nodes, edges and travelling pulses |
| `weaving` | Three intertwined, drifting strands |
| `composing` | An undulating sash of parallel strands |
| `breathing` | A slowly deforming, layered ring |
| `shaping` | A dotted circle, triangle and square that morph into one another |

All nine variants have a Rust Canvas renderer that follows upstream draw
geometry. Searching and Breathing also have dedicated WGSL renderers with
bounded local sampling and no per-frame TSX work; they approximate depth
compositing near overlaps. The other seven use Canvas even when GPU is
requested, instead of scanning every dot and line at every fragment.

## TSX

Version 0.8.0 uses the same TSX import and Rust renderer on NSH 0.9 and
0.10 (tested on macOS AppKit with NSH 0.9.0 and 0.10.0). The NSH CLI rebuilds
the native module against its own runtime when needed. Switching NSH
series still requires rebuilding the host, not just a TSX OTA. The published v0.7.0 was tested on macOS AppKit with NSH 0.9.0.
For an app on NSH 0.8.x, use
[`v0.6.0`](https://github.com/brookqin/nsh-thinking-orbs/releases/tag/v0.6.0).
Install with a Rust toolchain available:

```sh
nsh add github:brookqin/nsh-thinking-orbs@0.8.0
```

```tsx
import { Text, View } from "nsh";
import { ThinkingOrb } from "nsh-thinking-orbs";

<View class="flex-row items-center gap-3 rounded-2xl bg-[#151922] p-4">
  <View style={{ width: 120, height: 64 }}>
    <ThinkingOrb fill variant="searching" darkSurface />
  </View>
  <Text class="text-white">Searching…</Text>
</View>
```

The same transparent child works in a button, a square icon slot, a HUD or an
absolutely-positioned overlay. Give the parent real dimensions when using
`fill` and set alignment or position outside the Orb. Inside a rectangular box
the effect is centered and fits its shortest dimension.

| Option | Behavior |
| --- | --- |
| `variant` | Any of the nine names above |
| `size`, `edge`, `fill` | `"regular"` = 64 pt, `"small"` = 32 pt, `"compact"` = 20 pt. `edge` sets a custom square size; `fill` uses the parent box. The two compact sizes share the compact tuning. |
| `orbStyle` | Inline style of the Orb's own box, not the parent. |
| `color`, `farColor` | Optional near/far depth colors (CSS color strings); unset uses matte ink. |
| `darkSurface` | Override system light/dark shading when the container has its own color scheme. |
| `renderer` | `"auto"` (default) and `"shader"` prefer GPU for Searching and Breathing, with Canvas fallback; `"canvas"` forces the reference-geometry renderer. |
| `active`, `visible` | Either false pauses. Pass the actual visibility for a non-virtualized custom list; the Orb does not observe arbitrary ancestors. |
| `phase` | Fix the frame at an unscaled time in seconds, for snapshots and comparisons. |
| `label` | Optional accessible image label; omit when a nearby label already describes it. |

The component respects Reduce Motion and the app background state. With a
Rust nshm the TSX host is rebuilt with the crate linked in; upgrading an old
TSX-only bundle or moving a host from NSH 0.8 to 0.9 requires a native
host rebuild, not just a TSX OTA update.
Use `v0.1.0` if you need the old TSX-only package.

## Rust

For an app built directly with Cargo, select the package matching your
host's NSH series. Both packages compile the same Rust source and expose
the same API; no animation code is duplicated. For NSH 0.8.x use
`v0.6.0`; for NSH 0.7.x (0.7.2 or newer) use `v0.5.1`.

```toml
nsh-thinking-orbs = { git = "https://github.com/brookqin/nsh-thinking-orbs", tag = "v0.8.0" }
```

For a plain Cargo app on NSH 0.10, select the separate Cargo adapter. Its package
name is different so Cargo cannot silently select an incompatible NSH
series. The dependency key keeps existing Rust imports unchanged:

```toml
nsh-thinking-orbs = { package = "nsh-thinking-orbs-nsh010", git = "https://github.com/brookqin/nsh-thinking-orbs", tag = "v0.8.0" }
```

The adapter is distributed from Git as part of this repository, not as a
separate crates.io release. For a local checkout, replace `git` and `tag`
with `path = "../nsh-thinking-orbs/adapters/nsh-010"`. In a mixed app,
choose one installation route: both packages export the same NSH module,
so do not install them together.
Commit the app's `Cargo.lock` and use
`cargo tree -i nsh-core` to confirm a single host version. This is source
compatibility, not a native binary ABI guarantee.

```rust
use nsh_core::prelude::*;
use nsh_thinking_orbs::{OrbVariant, thinking_orb};

fn status_card() -> impl IntoElement {
    view().w(px(128.)).h(px(84.)).rounded(px(16.))
        .child(thinking_orb().fill(true).variant(Some(OrbVariant::Connecting.as_str().into())))
}
```

For an **existing Canvas** instead of a child element, use
`paint_frame(painter, bounds, variant, detail, seconds, palette)`. It appends
the Orb draw operations to the supplied NSH `Painter`; it adds no UI node.
Use `frame_geometry(variant, detail, seconds)` and the palette helpers in a
different renderer. Draw its `lines` first, then its depth-sorted `dots`. The
older `frame` function returns only dots. Coordinates use the reference
20 pt or 64 pt square, available via `detail.edge()`.

## Visual comparison

[All nine effects on light and dark surfaces](docs/all-effects-macos.png)
(AppKit, Rust Canvas).

Rust component imported by the TSX demo on AppKit:
[searching](docs/rust-searching-macos.png) ·
[breathing](docs/rust-breathing-macos.png) ·
[32 pt preset](docs/rust-compact-macos.png).

[Searching on light and dark](docs/reference-searching.png) ·
[Breathing on light and dark](docs/reference-breathing.png)

These AppKit screenshots compare the new WGSL program on the left against
the original project's golden draw lists rendered to a Canvas on the right.
Both sides use the same phase. The golden test below separately verifies
the Rust Canvas geometry against those lists.

## Voice Dither

A separate, non-interactive overlay for a chat input, recording card or HUD.
Give the parent explicit dimensions and clip its rounded corners. This effect
takes a normalized amplitude `level`; use a smoothed RMS/peak envelope from
your app, or drive it yourself. The component never reads a microphone.

```tsx
import { View } from "nsh";
import { VoiceDither } from "nsh-thinking-orbs";

<View class="relative overflow-hidden rounded-2xl bg-[#171b24]"
  style={{ width: 360, height: 104 }}>
  <VoiceDither level={0.6} darkSurface pixelSize={2.8}
    overlayStyle={{ position: "absolute", top: 0, right: 0, bottom: 0, left: 0 }} />
  <ChatInput />
</View>
```

The Rust builder is `voice_dither().level(Some(0.6))`. Set `pixelSize` in
points, `reach` to scale the height, `strength` for opacity, and `leftColor`,
`midColor`, `rightColor` for custom anchor colors (`left_color`, etc. in
Rust). `variation` (0–1, default 0.85) controls irregularity in the moving
peaks and in the fixed pixel pattern; use `0` for the v0.4.0 contour.
Set `seed` (0–65535) and `phase` for reproducible frames. The random changes
are interpolated over time; the pixel grid itself does not shake.
`glow` (0–1, default 0.72) controls the halo behind the crisp grid in both
renderers. The meter follows the target amplitude with `attackMs` / `releaseMs`
(default 65 / 180, exponential time constants); set either to zero if your
audio pipeline already smooths that direction. Zero target level fades to
transparent and stops the idle redraw. `paused` freezes the pattern, not the
meter response, and `phase` is a
fixed time in seconds, and `active={false}` hides the effect and stops its
clock. Like the Orbs, it respects reduced motion and app backgrounding.

WGSL renders the colored 4×4 Bayer grid, lifted band and soft halo in one
layer. `renderer="canvas"` forces the bounded, batched Rust fallback; it
composes a low-count gradient halo under the dither rather than rasterizing
a second image. This is an adaptation of
[Voice Glow's free Dither look](https://libraries.dev/voice), not a pixel-exact
port or an implementation of Studio features. [Source reference](https://github.com/Jakubantalik/Libraries.dev/blob/4eb9191ded60c1384ee100ae4c5ecf3c92fcba58/packages/voice-glow/src/pixel.ts)
· [MIT notice](LICENSE-VOICE-GLOW).

[AppKit preview](docs/voice-dither-macos.png). In the lab select **Voice
Dither**, then **Play demo** or move **Voice level**. Toggle **Organic** and
**Classic** at the same level to compare; **New pattern** changes the seed.
Switch **Halo on / off** to see what the halo adds, or use **Silence** to
watch the tail decay. The demo uses only synthetic levels.

## Voice Ring

A transparent voice visualizer with two looks inspired by the public MIT
[Voice Ring](https://libraries.dev/voice-ring): a layered, glassy spectrum
with bloom, and a pair of gray tubes that open into a turning globe.

![Voice Ring animation on macOS: Spectrum in processing mode and Mono in speaking mode](docs/voice-ring-preview.gif)

*AppKit capture with synthetic levels. No microphone required.*

```tsx
import { VoiceRing } from "nsh-thinking-orbs";

<VoiceRing variant="ring" size={240} state="listening"
  level={0.55} direction={-0.35} darkSurface />
```

Rust: `voice_ring().size(Some(240.0)).state(Some("speaking".into())).level(Some(0.55))`.

- `variant`: `ring` (default) or `mono`.
- `state`: `idle` (default), `listening`, `speaking`, or `processing`.
  Listening and speaking react to the app's normalized `level`; processing
  smoothly changes into a tighter ring with a moving highlight. Level, state
  and direction transitions are smoothed in Rust.
- `direction`: −1 to 1 while listening or speaking. `tint` is an optional
  CSS color from the app. No microphone, voice position or emotion model is
  included or required.
- `size`: square edge in points (default 240). Use `fill` in a sized parent
  to fit its shortest side. Supports `darkSurface`, `glow`, `strength`,
  `speed`, `phase`, `paused`, `active`, `ringStyle`, and `label`.
- A single WGSL pass is preferred; `renderer="canvas"` forces the Rust
  Canvas fallback. The fallback uses batched linear-gradient sectors for
  Spectrum and depth-sorted shaded strokes for Mono. This is an adaptation, not a
  pixel-exact port; it does not sample or refract the underlying app.

Open **Voice Ring → Play demo** for synthetic speech, or switch to
**Processing** to see autonomous motion. [AppKit preview](docs/voice-ring-macos.png)
· [Upstream geometry reference](https://github.com/Jakubantalik/Libraries.dev/tree/4eb9191ded60c1384ee100ae4c5ecf3c92fcba58/packages/voice-ring/src/engine)
· [MIT notice](LICENSE-VOICE-RING).
See the [Voice Ring performance notes](docs/voice-ring-benchmark-macos.md)
for the AppKit optimization and how to reproduce the measurements.

## Border Beam (development branch)

An animated glow for an existing card, button, or input, inspired by
[Libraries.dev Border Beam](https://libraries.dev/beam). Put it **last** in a
sized parent and give it the same corner radius. It is an absolutely positioned,
pointer-transparent overlay: it does not wrap, resize or clip your content.

Try it on NSH 0.9 with
`nsh add https://github.com/brookqin/nsh-thinking-orbs.git --rev feat/border-beam`.
Rebuild the native host; a TSX-only update cannot load the new component.

```tsx
import { Text, View } from "nsh";
import { BorderBeam } from "nsh-thinking-orbs";

<View class="relative gap-2 p-4" style={{ borderRadius: 16, backgroundColor: "#151922" }}>
  <Text class="text-white">Generating a draft…</Text>
  <BorderBeam borderRadius={16} colorVariant="ocean" strength={0.85} />
</View>
```

Rust: `border_beam().border_radius(Some(16.)).strength(Some(0.85))`.
Use the builder as the last child of your existing View.

| Option | Behavior |
| --- | --- |
| `size` | `md` traveling glow, `sm` compact glow, `line` bottom-only sweep, `pulse-inner` or `pulse-outside` breathing halos. |
| `colorVariant`, `theme` | Colorful, mono, ocean or sunset; auto, light or dark surface. |
| `duration`, `strength` | Seconds per lap or breath, and opacity from 0 to 1. |
| `active`, `visible`, `phase` | Pause in place, hide and stop the clock, or fix the time in seconds. Also respects Reduce Motion and app background state. |
| `outset`, `beamStyle` | Drawing space outside the parent's box and optional overlay style. Outward pulse reserves 14 pt by default; leave room and avoid clipping it with an ancestor. |
| `renderer` | Auto or shader prefers WGSL; Canvas is the fallback and can be forced. |

Open **Border Beam** in the demo for animation, fixed phases, palette switching,
and a real input with the overlay above it. [AppKit preview](docs/border-beam-macos.png).
This is the glow effect, not a port
of the upstream interactive pixel-dither or Pro success animations.
[MIT notice](LICENSE-BORDER-BEAM).

## Verification

```sh
cargo test
cd demo
nsh check
nsh test --target macos App.test.tsx
nsh run --window-size 720x740 .
nsh test --target macos platform/Render.test.ts
nsh test --target macos platform/Voice.test.ts
nsh test --target macos platform/Ring.test.ts
nsh test --target macos platform/Beam.test.ts
```

On macOS, run the two-version check with local NSH 0.9 and 0.10 binaries:

```sh
./tools/check-nsh-compat.sh /path/to/nsh-0.9/bin/nsh /path/to/nsh-0.10/bin/nsh
```

`cargo test` validates the shaders through NSH and checks all nine presets
at both reference sizes against 72 upstream sample frames, including
Connecting strokes. Open **All effects** for nine stills on light and dark, then pick a card and
select **Play** to animate it. Searching and Breathing also show both
backends at the same phase when still. The [v0.2.0 AppKit benchmark](docs/benchmark-macos.md) compares
Shader and Canvas with 1, 16 and 64 active Orbs for both effects. On the test
Mac, 64 Orbs held about 60 FPS on Shader versus 50 (Searching) or 26
(Breathing) on Canvas, with higher Shader memory use.

Geometry and test data adapted from
[Jakub Antalik's thinking-orbs](https://github.com/Jakubantalik/thinking-orbs/tree/de85557ca220332586d070d8788c0e1d6e877a0d)
under the [upstream MIT license](LICENSE-UPSTREAM). The
[Haplo SwiftUI port](https://github.com/haplollc/ThinkingOrbs) was a reference
for verification strategy. This crate is [MIT licensed](LICENSE).
