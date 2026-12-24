import json
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
# main.rs is an OS/GPU event-loop adapter. It is exercised through the isolated
# Wayland smoke; it is deliberately not represented as session branch coverage.
floors = {
    root / "src/lib.rs": (("lines", 262, 262), ("branches", 20, 20)),
    root / "src/panel.rs": (("lines", 654, 654), ("branches", 112, 112)),
}
expected = set(floors)
assert set((root / "src").rglob("*.rs")) == expected | {root / "src/main.rs"}, "Desktop coverage inventory changed"
report = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
seen = set()
for data in report["data"]:
    for file in data["files"]:
        path = Path(file["filename"]).resolve()
        if path not in expected:
            continue
        assert path not in seen
        seen.add(path)
        for metric, covered, count in floors[path]:
            result = file["summary"][metric]
            assert result["count"] >= count and result["covered"] >= covered and result["covered"] * count >= covered * result["count"], (metric, result)
            print(f'{path.name} {metric}: {result["covered"]}/{result["count"]}')
assert seen == expected, "Missing editor session/panel coverage"
