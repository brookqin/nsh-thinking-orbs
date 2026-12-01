#!/usr/bin/env python3
"""Summarize NSH --fps -v samples between the benchmark markers."""
import argparse
import re
from pathlib import Path
from statistics import median

SAMPLE = re.compile(
    r"fps (\d+)/(\d+) frame [\d.]+/[\d.]+/([\d.]+)/[\d.]+ "
    r"gap [\d.]+/[\d.]+/([\d.]+)/[\d.]+ over (\d+)% "
    r".*? commits (\d+) .*? cpu (\d+)% gpu (\d+)% mem ([\d.]+)"
)
cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("log", type=Path)
cli.add_argument("--suite", choices=("orbs", "ring"), default="orbs")
cli.add_argument("--case", help="Only this named scene, for an isolated repeat")
args = cli.parse_args()
if args.suite == "ring":
    marker_prefix = "RING"
    SCENES = {
        f"{variant} {renderer} {count}"
        for renderer in ("Shader", "Canvas")
        for variant, count in (("Ring", 1), ("Ring", 16), ("Mono", 16))
    }
else:
    marker_prefix = "ORB"
    SCENES = {
        f"{variant} {renderer} {count}"
        for variant in ("searching", "breathing")
        for renderer in ("Shader", "Canvas")
        for count in (1, 16, 64)
    }
MARKER = re.compile(rf"{marker_prefix}_BENCH_(ACTIVE|PAUSED) (.+)$")
if args.case:
    if args.case not in SCENES:
        cli.error(f"Unknown {args.suite} case: {args.case}")
    SCENES = {args.case}

windows = {}
case = None
state = None
for line in args.log.read_text().splitlines():
    if marker := MARKER.search(line):
        state, key = marker.groups()
        if args.case and key != args.case:
            case = None
            continue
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
    # A saturated host may emit fewer samples. Keep counts visible in the
    # output and use a longer isolated repeat when the comparison needs it.
    if len(active) < (2 if args.suite == "ring" else 4) or not paused:
        raise SystemExit(f"Insufficient samples: {case}")
    columns = [case, str(len(active)), *(f"{median(x):g}" for x in zip(*active)), f"{paused[-1][0]:g}"]
    print(" | ".join(columns))
