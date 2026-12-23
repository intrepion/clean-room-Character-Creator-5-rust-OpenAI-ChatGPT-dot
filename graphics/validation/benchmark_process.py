"""Run an already-built Linux benchmark in an isolated process, no instrumentation."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--common", action="store_true")
    group.add_argument("--tank", action="store_true")
    args = parser.parse_args()
    if not sys.platform.startswith("linux"):
        parser.error("Linux resource units required")
    binary = args.binary.resolve(strict=True)
    output = args.output
    output.mkdir(parents=True, exist_ok=False)
    with (output / "samples.csv").open("w") as samples, (
        output / "fixture.txt"
    ).open("w") as fixture:
        start = time.perf_counter()
        command = [str(binary)] + (["--common"] if args.common else ["--tank"] if args.tank else [])
        process = subprocess.Popen(command, stdout=samples, stderr=fixture)
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.perf_counter() - start
    if process.returncode != 0:
        raise SystemExit(process.returncode)
    report = {
        "wall_seconds": elapsed,
        "user_cpu_seconds": usage.ru_utime,
        "system_cpu_seconds": usage.ru_stime,
        "peak_rss_kib": usage.ru_maxrss,
        "binary_bytes": binary.stat().st_size,
    }
    (output / "process.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
