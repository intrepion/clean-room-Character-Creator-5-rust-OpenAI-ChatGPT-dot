"""Enforce coverage of authored native ABI and preview, not dependencies/tests."""
import json
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1] / "src"
floors = {root / "lib.rs": (127, 32), root / "preview.rs": (56, 24)}
report = json.loads(Path(sys.argv[1]).read_text())
for path, (lines, branches) in floors.items():
    files = [f for data in report["data"] for f in data["files"]
             if Path(f["filename"]).resolve() == path]
    if len(files) != 1:
        raise SystemExit(f"Missing or duplicate mobile coverage: {path.name}")
    for metric, minimum in (("lines", lines), ("branches", branches)):
        result = files[0]["summary"][metric]
        count, covered = result["count"], result["covered"]
        if count < minimum or covered != count:
            raise SystemExit(f"{path.name} {metric} regression: {covered}/{count}")
        print(f"{path.name} {metric}: {covered}/{count}")
