"""Verify swept hair sculpture changes positions/normals, not other assets."""
from pathlib import Path
import sys
from compare_added_toenails import load, accessor


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    assert len(a) == len(b)
    assert old["materials"] == new["materials"]
    assert old["nodes"] == new["nodes"]
    assert old.get("skins") == new.get("skins")
    if "skins" in old:
        assert accessor(old, a, old["skins"][0]["inverseBindMatrices"]) == accessor(new, b, new["skins"][0]["inverseBindMatrices"])
    changed = []
    for i, (x, y) in enumerate(zip(old["meshes"][0]["primitives"], new["meshes"][0]["primitives"], strict=True)):
        assert x == y
        assert accessor(old, a, x["indices"]) == accessor(new, b, y["indices"])
        for name, idx in x["attributes"].items():
            attr0, v0 = accessor(old, a, idx)
            attr1, v1 = accessor(new, b, idx)
            if v0 == v1:
                assert attr0 == attr1
                continue
            assert old["materials"][x["material"]]["name"] == "Original sculpted hair"
            assert name in ("POSITION", "NORMAL")
            assert {k:v for k,v in attr0.items() if k not in ("min","max")} == {k:v for k,v in attr1.items() if k not in ("min","max")}
            changed.append((i, name))
    assert not changed or {n for _,n in changed} == {"POSITION","NORMAL"}
    if not changed:
        assert Path(before).read_bytes() == Path(after).read_bytes()
    return bool(changed)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_hair_part.py BEFORE.glb AFTER.glb")
    print("Only hair positions/normals changed" if compare(*sys.argv[1:]) else "GLB byte-exact")
