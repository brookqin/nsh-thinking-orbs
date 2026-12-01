# NSH Thinking Orbs

Transparent, depth-shaded activity indicators for [Native Shell](https://nsh.dev/).
The implementation is a Rust nshm. Rust and TSX use the same component, and
both renderers leave all surrounding UI to the caller.

- `searching`: a rotating 3D dot globe with a sweeping meridian.
- `breathing`: layered strands forming a slowly deforming ring.
- GPU: WGSL selects a bounded set of local candidates. There is no per-frame
  TSX work or view per dot. It approximates depth compositing near overlaps.
- Canvas: the original projected geometry, back-to-front drawing and matte
  depth shading. Also serves as the automatic fallback when shaders are off.

## TSX

On NSH 0.7.2 (the tested host version), with a Rust toolchain installed:

```sh
nsh add github:brookqin/nsh-thinking-orbs@0.2.0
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
| `variant` | `"searching"` (default) or `"breathing"` |
| `size`, `edge`, `fill` | `"regular"` = 64 pt, `"small"` = 32 pt, `"compact"` = 20 pt. `edge` sets a custom square size; `fill` uses the parent box. The two compact sizes share the compact tuning. |
| `orbStyle` | Inline style of the Orb's own box, not the parent. |
| `color`, `farColor` | Optional near/far depth colors (CSS color strings); unset uses matte ink. |
| `darkSurface` | Override system light/dark shading when the container has its own color scheme. |
| `renderer` | `"auto"` (default) and `"shader"` prefer GPU and fall back to Canvas; `"canvas"` forces the reference-geometry renderer. |
| `active`, `visible` | Either false pauses. Pass the actual visibility for a non-virtualized custom list; the Orb does not observe arbitrary ancestors. |
| `phase` | Fix the frame at an unscaled time in seconds, for snapshots and comparisons. |
| `label` | Optional accessible image label; omit when a nearby label already describes it. |

The component respects Reduce Motion and the app background state. With a
Rust nshm the TSX host is rebuilt with the crate linked in; upgrading an old
TSX-only bundle to this version requires a new host, not just a TSX OTA update.
Use `v0.1.0` if you need the old TSX-only package.

## Rust

Use the Git dependency with your app's matching NSH version:

```toml
nsh-thinking-orbs = { git = "https://github.com/brookqin/nsh-thinking-orbs", tag = "v0.2.0" }
```

```rust
use nsh_core::prelude::*;
use nsh_thinking_orbs::thinking_orb;

fn status_card() -> impl IntoElement {
    view().w(px(128.)).h(px(84.)).rounded(px(16.))
        .child(thinking_orb().fill(true).phase(Some(0.6)))
}
```

For an **existing Canvas** instead of a child element, use
`paint_frame(painter, bounds, variant, detail, seconds, palette)`. It appends
the Orb draw operations to the supplied NSH `Painter`; it adds no UI node.
Use `frame(variant, detail, seconds)` and `Palette::dot_color` to consume the
z-sorted geometry in a different renderer. Coordinates use the reference
20 pt or 64 pt square, available via `detail.edge()`.

## Visual comparison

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

## Verification

```sh
cargo test
cd demo
nsh check
nsh test App.test.tsx
nsh run --window-size 720x740 .
nsh test --target macos platform/Render.test.ts
```

`cargo test` validates the shader through NSH, compiles the Rust example and
checks both presets and reference sizes against all 16 upstream sample frames.
The gallery places GPU and Canvas side by side at the same phase on both
backgrounds. The [v0.2.0 AppKit benchmark](docs/benchmark-macos.md) compares
Shader and Canvas with 1, 16 and 64 active Orbs for both effects. On the test
Mac, 64 Orbs held about 60 FPS on Shader versus 50 (Searching) or 26
(Breathing) on Canvas, with higher Shader memory use.

Geometry and test data adapted from
[Jakub Antalik's thinking-orbs](https://github.com/Jakubantalik/thinking-orbs/tree/de85557ca220332586d070d8788c0e1d6e877a0d)
under the [upstream MIT license](LICENSE-UPSTREAM). The
[Haplo SwiftUI port](https://github.com/haplollc/ThinkingOrbs) was a reference
for verification strategy. This crate is [MIT licensed](LICENSE).
