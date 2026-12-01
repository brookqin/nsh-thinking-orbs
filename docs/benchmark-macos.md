# v0.1.0 (TSX): Searching orb AppKit comparison

One engineering pass, December 1, 2026. Apple M4 Mac mini, 24 GB, macOS 27.2.1,
60 Hz display, NSH 0.7.2 development host. Fixed scenes at 720 × 800 pt,
64 pt per orb, 216 dots per orb, same geometry and active motion on both
renderers. Each case verified all expected view IDs before logging.
The monitor reports a sample about once per second. Values below are medians
of the interior active samples (6–7 per case), not a pooled frame percentile.

| Orbs | Renderer | FPS / Hz | UI frame p95 | Frame gap p95 | Over a refresh budget | CPU (% of one core) | GPU | Footprint |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Shader | 59 / 60 | 0.79 ms | 17.08 ms | 0% | 8% | 4% | 126 MB |
| 1 | Canvas | 59 / 60 | 2.90 ms | 16.73 ms | 0% | 24.5% | 3% | 86 MB |
| 16 | Shader | 59 / 60 | 3.88 ms | 18.80 ms | 0% | 28% | 14% | 176 MB |
| 16 | Canvas | 59 / 60 | 5.47 ms | 16.70 ms | 0% | 59% | 22% | 109 MB |
| 64 | Shader | 60 / 60 | 5.55 ms | 20.98 ms | 0% | 48% | 49% | 323 MB |
| 64 | Canvas | 37 / 60 | 21.60 ms | 30.38 ms | 95.5% | 129% | 57% | 121 MB |

The Shader path had zero engine commits per second during the active samples.
The rest pose still paints when appearance changes; once paused, the host
reported zero ongoing submitted frames after it settled. Frame CPU cost is not
GPU completion latency; the frame gap and GPU readings are reported separately.
The Shader path is materially cheaper on the UI thread in this run, but
its memory cost makes 64 active effects a poor default for a list. These are
not GPUI, Windows, mobile or browser performance results. The Canvas comparator
re-records this exact scene each frame; this is not a benchmark against either
upstream implementation or all possible Canvas strategies.

```sh
cd demo
nsh test --target macos --fps -v platform/Bench.test.ts 2>&1 | tee bench.log
python3 ../tools/summarize-bench.py bench.log
```
