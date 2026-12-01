# Voice Ring performance on AppKit

December 1, 2026, Apple M4 Mac mini, macOS 27.2.1, display at 60 Hz and 2×,
NSH 0.7.2 AppKit development host built with `--release`. Each ring was 128 pt,
speaking at a constant level of 0.64 on a dark surface. Every expected ID
was checked before measuring. The 16-ring scene is a fully mounted 4×4 grid.
The final before/after Canvas runs were serial with the interactive demo closed.

| Scene | v0.5.0 host FPS | v0.5.1 host FPS | v0.5.0 UI frame p95 | v0.5.1 UI frame p95 | Active samples before / after |
| --- | ---: | ---: | ---: | ---: | ---: |
| Spectrum · Canvas · 1 | 13.5 | 59.5 | 126.68 ms | 2.89 ms | 4 / 6 |
| Spectrum · Canvas · 16 | 1 | 59 | 699.52 ms | 8.99 ms | 10 / 12 |
| Mono · Canvas · 16 | 59 | 59 | 8.60 ms | 9.25 ms | 6 / 6 |

FPS counts submitted **host** frames, not distinct animation poses. The
optimized Canvas animation submits about 30 engine commits/s, with the
display still near 60 FPS; when paused, it settles to zero submitted frames.
The p95 shown here is the median of the monitor's per-sample UI frame p95s,
not a pooled frame percentile or GPU latency. This is one machine, not a
cross-platform figure.

Spectrum's previous conic strokes took the AppKit emulation path, which
draws 360 clipped wedges per gradient. The new fallback keeps six curves,
samples their shared geometry once per angle, draws the core in 16 batched
linear-gradient sectors, and lays overlapping radial gradients underneath
for the halo. It preserves the intended curvature and color palette but is
not pixel-identical. [Canvas screenshot](voice-ring-canvas-macos.png).

WGSL already reached about 59–60 host FPS at 1 and 16 Spectrum rings and 16
Mono rings, at roughly 0.9 ms (1) and 3.9 ms (16) UI frame p95. An experimental
fragment rewrite showed no consistent gain in this workload, so the released
WGSL is unchanged. Use the default automatic renderer first; the improvement
here targets the Spectrum Canvas fallback, not Mono or Voice Dither.

## Reproduce

From this checkout, with a connected Mac display:

```sh
cd demo
set -o pipefail
nsh test --target macos --release --fps -v platform/RingBench.test.ts 2>&1 | tee ring.log
python3 ../tools/summarize-bench.py --suite ring ring.log
```

For the original Canvas comparison, copy `RingBench.test.ts` and its
`ring-bench.tsx` / `Voice{Shader,Canvas}*.tsx` fixture files into a separate
v0.5.0 checkout. Use the same command with `--filter Canvas` and summarize a
case with `--suite ring --case "Ring Canvas 16"`. We used a 12-second active
window for 16 Spectrum Canvas rings because the saturated original emits
fewer samples, and 6.3 seconds for the other scenes; host readings that
straddle either active marker are discarded.
