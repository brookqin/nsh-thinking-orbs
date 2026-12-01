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
MARKER = re.compile(r"ORB_BENCH_(ACTIVE|PAUSED) (.+)$")
SCENES = {
    f"{variant} {renderer} {count}"
    for variant in ("searching", "breathing")
    for renderer in ("Shader", "Canvas")
    for count in (1, 16, 64)
}

windows = {}
case = None
state = None
for line in Path(sys.argv[1]).read_text().splitlines():
    if marker := MARKER.search(line):
        state, key = marker.groups()
        if state == "ACTIVE":
            if key in windows:
                raise SystemExit(f"Duplicate case: {key}")
            case = key
            windows[key] = {"ACTIVE": [], "PAUSED": []}
        elif key != case:
            raise SystemExit(f"Pause marker does not match the active case: {key}")
    elif case and "dev loading build" in line:
        case = None
    elif case and (sample := SAMPLE.search(line)):
        windows[case][state].append(tuple(map(float, sample.groups())))

if windows.keys() != SCENES:
    raise SystemExit(f"Missing cases: {sorted(SCENES - windows.keys())}; unexpected: {sorted(windows.keys() - SCENES)}")

print("case | samples | FPS | Hz | frame p95 ms | gap p95 ms | over budget % | commits/s | CPU % | GPU % | MB | last paused FPS")
for case, spans in windows.items():
    active = spans["ACTIVE"][1:-1]  # log ticks can straddle the markers
    paused = spans["PAUSED"]
    if len(active) < 4 or not paused:
        raise SystemExit(f"Insufficient samples: {case}")
    columns = [case, str(len(active)), *(f"{median(x):g}" for x in zip(*active)), f"{paused[-1][0]:g}"]
    print(" | ".join(columns))
