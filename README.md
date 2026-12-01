# NSH Thinking Orbs

Shader-driven dotted status indicators for [Native Shell](https://nsh.dev/).
This first version has a scanning globe (`searching`) and a breathing ring
(`breathing`), at 32 or 64 pt. No native extension or npm runtime dependency.
These are original implementations inspired by the references below, not
pixel-for-pixel ports of their nine designs.

```sh
nsh add github:brookqin/nsh-thinking-orbs@0.1.0
```

```tsx
import { ThinkingOrb } from "nsh-thinking-orbs";

<ThinkingOrb variant="searching" size="small" label="Searching…" />
<ThinkingOrb variant="breathing" color="#38bdf8" />
```

| Prop | Default | Behavior |
| --- | --- | --- |
| `variant` | `"searching"` | Scanning globe or `"breathing"` ring |
| `size` | `"regular"` | 64 pt; `"small"` is 32 pt |
| `color` | Theme ink | Optional CSS color |
| `renderer` | `"auto"` | Prefer Shader; `"canvas"` forces Canvas. `"shader"` also falls back if the host cannot draw shaders. |
| `active`, `visible` | `true` | Either false freezes motion. For custom or non-virtualized lists, pass the owner's actual visibility. |
| `phase` | — | Render a fixed time in seconds, handy for comparing both renderers |
| `label` | — | Optional accessible image label. Leave unset when adjacent status text already describes the orb. |

Reduce Motion renders a representative static pose. The app's background state
pauses both paths. The component does not compute scroll visibility itself:
Canvas releases its shared display callback when its last active instance
unmounts or pauses; pass `visible` if offscreen Canvas rows stay mounted.
Native Shader culling is backend-dependent. For long logs, prefer static orbs
except for active rows.

## Demo and verification

[Searching preview on macOS](docs/searching-macos.png) · [Breathing preview on macOS](docs/breathing-macos.png)

Use NSH **0.7.2** or later; this package was checked against 0.7.2. The demo imports
the local package via its manifest. There are no changes to NSH itself.

```sh
cd demo
nsh check
nsh test App.test.tsx
nsh run --window-size 720x860 .
# On a graphical host that supports the chosen target:
nsh test --target macos platform/Render.test.ts
# Optional: take one case per run, compare after warmup.
nsh test --target macos --fps -v --filter 'Shader 16 searching' platform/Bench.test.ts
nsh test --target macos --fps -v --filter 'Canvas 16 searching' platform/Bench.test.ts
```

The demo opens on a fixed-pose comparison, with Shader on the left and Canvas
on the right. Select a renderer to enter load mode. Use 1, 16 or 64 instances,
the same variant, point size, display scaling and visible viewport each time.
Use the `ORB_BENCH_ACTIVE` and `ORB_BENCH_PAUSED` markers to separate warmup
and idle from active samples. Record frame p95, missed frames, CPU and GPU where
the host exposes them; do not compare an active renderer with a paused one or
with a fallback. NSH's FPS diagnostics are platform-dependent. On a real device,
measure repeated runs for each backend of interest; there is no speed claim
without a matched measurement. See the [first measured AppKit comparison](docs/benchmark-macos.md).

Run deterministic CPU geometry tests from the repo root with recent Node:
`node --test tests/geometry.test.ts`.

## Rendering

One `<Shader>` view per orb. The globe finds candidate dot columns by inverse
projection, and checks at most 15 candidates for a fragment. The ring uses the
three nearest angular indices. Time advances on the platform, with no per-frame
JS or per-dot view objects in Shader mode. Canvas iterates the same dot
positions and ink formulas; antialiasing and overlap blending are not
pixel-identical. A many-orb view still incurs one composition per orb.
AppKit and GPUI have different composition paths, so measure them separately.

Inspired by [Jakub Antalik's thinking-orbs](https://github.com/Jakubantalik/thinking-orbs)
and [Haplo's faithful SwiftUI port](https://github.com/haplollc/ThinkingOrbs),
both MIT licensed. No upstream code or assets are bundled.
