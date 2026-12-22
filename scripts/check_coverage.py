#!/usr/bin/env python3
"""Fail on missing production files, missing metrics, or coverage regressions."""
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]


def check(report, floors, root=ROOT):
    expected = {p.relative_to(root).as_posix() for p in (root / "crates").glob("*/src/**/*.rs")}
    if set(floors) != expected:
        raise ValueError(f"production file inventory changed: {expected ^ set(floors)}")
    seen = set()
    for data in report["data"]:
        for file in data["files"]:
            path = Path(file["filename"]).resolve().relative_to(root).as_posix()
            if path not in expected:
                continue
            if path in seen:
                raise ValueError(f"duplicate coverage record: {path}")
            seen.add(path)
            for metric, (minimum, baseline_total) in floors[path].items():
                result = file["summary"][metric]
                covered, total = result["covered"], result["count"]
                if not 0 <= covered <= total or total < baseline_total or covered * baseline_total < minimum * total:
                    raise ValueError(f"{path} {metric}: {covered}/{total} below {minimum}/{baseline_total}")
                print(f"{path} {metric}: {covered}/{total}")
    if seen != expected:
        raise ValueError(f"missing coverage records: {expected - seen}")


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8") as report, (ROOT / "scripts/coverage-floors.json").open(encoding="utf-8") as floors:
        check(json.load(report), json.load(floors))
