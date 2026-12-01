#!/usr/bin/env python3
"""Summarize NSH --fps -v samples between the benchmark markers."""
import re
import sys
from pathlib import Path
from statistics import median

SAMPLE = re.compile(
    r"fps (\d+)/(\d+) frame [\d.]+/[\d.]+/([\d.]+)/[\d.]+ "
    r"gap [\d.]+/[\d.]+/([\d.]+)/[\d.]+ over (\d+)% "
    r".*? commits (\d+) .*? cpu (\d+)% gpu (\d+)% mem ([\d.]+)"
)
windows = []
active = None
for line in Path(sys.argv[1]).read_text().splitlines():
    if "ORB_BENCH_ACTIVE " in line:
        active = (line.split("ORB_BENCH_ACTIVE ", 1)[1], [])
    elif "ORB_BENCH_PAUSED " in line:
        if active and active[0] == line.split("ORB_BENCH_PAUSED ", 1)[1]:
            windows.append(active)
        active = None
    elif active and (match := SAMPLE.search(line)):
        active[1].append(tuple(map(float, match.groups())))

print("case | samples | FPS | Hz | frame p95 ms | gap p95 ms | over budget % | commits/s | CPU % | GPU % | MB")
for case, samples in windows:
    samples = samples[1:-1]  # log ticks can straddle the benchmark markers
    if samples:
        print(" | ".join([case, str(len(samples)), *(f"{median(x):g}" for x in zip(*samples))]))
