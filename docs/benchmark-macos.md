# v0.2.0 (Rust nshm): AppKit Shader versus Canvas

Measured on December 1, 2026 on an Apple M4 Mac mini (24 GB), macOS 27.2.1,
with a 60 Hz display at 2× backing scale. NSH 0.7.2, Rust 1.98.1,
AppKit development host built with `--release`. The renderer under test is
the one tagged `v0.2.0`; the fixtures import its Rust component from TSX.
There was one fixed 720 × 800 pt window per case, with 1, 16, or 64
64 pt Orbs. Each case verified that every expected view ID was mounted
before recording, and Shader cases also checked that shaders were available.
The regular Canvas reference uses 204 dots per Searching orb and 484 per
Breathing orb. WGSL approximates depth compositing by sampling nearby
candidates, so this is not a pixel-identical comparison.

Values are medians of the retained active samples (roughly one second each),
discarding the first and last readings of each active interval. The frame p95
is UI frame work reported by the host, not time to finish GPU rendering;
gap p95 is the time between host frames. Both are medians of per-sample p95s,
not pooled frame percentiles. CPU is the host process as a percentage of one
core; GPU is the host process' accelerator time as a percentage of elapsed
wall time, not total device utilization. Memory is the host's physical
footprint in decimal MB.

## Searching

| Orbs | Renderer | Samples | FPS | UI frame p95 | Frame gap p95 | Over budget | Commits/s | CPU | GPU | Footprint |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Shader | 6 | 59.5 | 0.89 ms | 17.11 ms | 0% | 0 | 9% | 4% | 125.5 MB |
| 16 | Shader | 7 | 59 | 3.83 ms | 18.58 ms | 0% | 0 | 28% | 15% | 176.8 MB |
| 64 | Shader | 6 | 59.5 | 4.80 ms | 19.04 ms | 0% | 0 | 46.5% | 50% | 320.9 MB |
| 1 | Canvas | 6 | 59 | 2.74 ms | 16.73 ms | 0% | 60 | 21% | 5% | 84.3 MB |
| 16 | Canvas | 7 | 59 | 6.28 ms | 16.74 ms | 0% | 60 | 53% | 23% | 97.5 MB |
| 64 | Canvas | 6 | 50 | 18.73 ms | 35.83 ms | 94% | 49 | 134% | 72.5% | 125.7 MB |

## Breathing

| Orbs | Renderer | Samples | FPS | UI frame p95 | Frame gap p95 | Over budget | Commits/s | CPU | GPU | Footprint |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Shader | 6 | 60 | 0.92 ms | 17.15 ms | 0% | 0 | 9% | 3.5% | 124.1 MB |
| 16 | Shader | 7 | 60 | 3.91 ms | 18.70 ms | 0% | 0 | 28% | 14% | 177.4 MB |
| 64 | Shader | 6 | 60 | 5.54 ms | 20.65 ms | 0% | 0 | 46.5% | 48% | 323.9 MB |
| 1 | Canvas | 6 | 59 | 3.68 ms | 16.73 ms | 0% | 60 | 27.5% | 4% | 85.1 MB |
| 16 | Canvas | 6 | 59 | 9.04 ms | 16.73 ms | 0% | 60 | 76% | 27% | 106.1 MB |
| 64 | Canvas | 6 | 26 | 34.72 ms | 67.48 ms | 92.5% | 26 | 129.5% | 47% | 139.6 MB |

## Takeaways

- At 1 or 16 Orbs both renderers approached 60 FPS. Canvas had tighter
  frame intervals in these cases and a smaller process footprint; Shader
  used less CPU and did not need ongoing engine commits.
- At 64 Orbs Shader held approximately 60 FPS for both effects. Canvas
  reached 50 FPS for Searching and 26 FPS for Breathing. Shader used about
  184–195 MB more process memory than Canvas at this count.
- All 12 cases ended at zero submitted frames per second after pause.
  Prefer pausing or virtualizing hidden Orbs to keeping a large list animated.
- This is one pass on one Mac, not a cross-platform result, a benchmark
  against upstream, or a language-only comparison with
  [v0.1.0](https://github.com/brookqin/nsh-thinking-orbs/blob/v0.1.0/docs/benchmark-macos.md).
  Geometry, draw costs and the build path changed between releases.

## Reproduce

On a Mac with NSH 0.7.2, a Rust toolchain and an active display, run:

```sh
cd demo
set -o pipefail
nsh test --target macos --release --fps -v platform/Bench.test.ts 2>&1 | tee bench.log
python3 ../tools/summarize-bench.py bench.log
```
