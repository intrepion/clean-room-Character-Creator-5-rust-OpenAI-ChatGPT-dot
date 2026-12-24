import json
import sys
from pathlib import Path

root=Path(__file__).resolve().parent
# The GPU/DOM boundary is exercised in the real browser, not the native model report.
assert {p.name for p in (root/"src").glob("*.rs")} == {"lib.rs","studio.rs"}
reports=[f for item in json.loads(Path(sys.argv[1]).read_text())["data"] for f in item["files"] if Path(f["filename"]).resolve()==root/"src/lib.rs"]
assert len(reports)==1
for metric, minimum in [("lines",153),("branches",14)]:
    x=reports[0]["summary"][metric]
    assert x["count"]>=minimum and x["covered"]==x["count"], (metric,x)
    print(f"{metric}: {x['covered']}/{x['count']}")
