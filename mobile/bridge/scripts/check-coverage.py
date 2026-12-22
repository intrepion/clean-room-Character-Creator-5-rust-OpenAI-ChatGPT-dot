"""Enforce coverage of authored native ABI, not linked dependencies or tests."""
import json
from pathlib import Path
import sys

path = Path(__file__).resolve().parents[1] / "src/lib.rs"
files = [f for data in json.loads(Path(sys.argv[1]).read_text())["data"]
         for f in data["files"] if Path(f["filename"]).resolve() == path]
if len(files) != 1:
    raise SystemExit("Missing or duplicate native ABI coverage")
for metric, minimum in (("lines", 90), ("branches", 22)):
    result = files[0]["summary"][metric]
    count, covered = result["count"], result["covered"]
    if count < minimum or covered != count:
        raise SystemExit(f"Native ABI {metric} regression: {covered}/{count}")
    print(f"{metric}: {covered}/{count}")
