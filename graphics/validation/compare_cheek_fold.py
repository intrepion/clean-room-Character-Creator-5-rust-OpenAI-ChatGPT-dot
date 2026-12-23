"""Check original cheek-fold relief preserves topology, rig and unrelated geometry."""
import struct
import sys
from compare_added_toenails import load, accessor


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    assert old["materials"] == new["materials"] and old["nodes"] == new["nodes"]
    assert old.get("skins") == new.get("skins")
    if "skins" in old:
        idx = old["skins"][0]["inverseBindMatrices"]
        assert accessor(old, a, idx) == accessor(new, b, idx)
    changed = {}
    for x, y in zip(old["meshes"][0]["primitives"], new["meshes"][0]["primitives"], strict=True):
        assert x == y
        assert accessor(old, a, x["indices"]) == accessor(new, b, y["indices"])
        part = old["materials"][x["material"]]["name"]
        for attr, idx in x["attributes"].items():
            m0, v0 = accessor(old, a, idx)
            m1, v1 = accessor(new, b, idx)
            if v0 == v1:
                assert m0 == m1
                continue
            assert part in ("Skin palette", "Lips", "Lip division"), (part, attr)
            assert attr in ("POSITION", "NORMAL", "COLOR_0"), (part, attr)
            assert {k:v for k,v in m0.items() if k not in ("min","max")} == {k:v for k,v in m1.items() if k not in ("min","max")}
            if attr == "POSITION":
                _, uv = accessor(old, a, x["attributes"]["TEXCOORD_0"])
                for p,q,(u,v) in zip(struct.iter_unpack("<3f",v0),struct.iter_unpack("<3f",v1),struct.iter_unpack("<2f",uv)):
                    if p != q:
                        assert sum((a-b)**2 for a,b in zip(p,q)) < 0.009**2
                        if part == "Skin palette":
                            assert 0.50 < v < 0.65 and 0.30 < u < 0.70, (u,v)
            changed.setdefault(part,[]).append(attr)
    assert "POSITION" in changed.get("Skin palette",[])
    return changed


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_cheek_fold.py BEFORE.glb AFTER.glb")
    print(compare(*sys.argv[1:]))
