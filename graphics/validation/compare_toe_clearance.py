"""Independently verify bounded toe-only changes in original GLB exports."""
import sys
import struct
from compare_added_toenails import accessor, load


def read(doc, data, idx):
    meta = doc["accessors"][idx]
    return accessor(doc, data, idx) if "bufferView" in meta else (meta, None)


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    for key in ("materials", "nodes", "skins", "scenes"):
        assert old.get(key) == new.get(key), key
    if "skins" in old:
        i = old["skins"][0]["inverseBindMatrices"]
        assert read(old, a, i) == read(new, b, i)
    cage = old["asset"]["generator"] == "Formwright original standing body pilot"
    changes = set()
    max_hem = 0.0
    for x, y in zip(old["meshes"][0]["primitives"], new["meshes"][0]["primitives"], strict=True):
        assert x == y
        assert read(old, a, x["indices"]) == read(new, b, y["indices"])
        part = old["materials"][x["material"]]["name"]
        groups = [x["attributes"], *x.get("targets", [])]
        uv = list(struct.iter_unpack("<2f", read(old, a, x["attributes"]["TEXCOORD_0"])[1]))
        for group in groups:
            for attr, idx in group.items():
                m0, v0 = read(old, a, idx)
                m1, v1 = read(new, b, idx)
                if (m0, v0) == (m1, v1):
                    continue
                assert {k:v for k,v in m0.items() if k not in ("min","max")} == {k:v for k,v in m1.items() if k not in ("min","max")}
                assert v0 is not None and v1 is not None
                if part == "Fitted bottoms":
                    # The foot arch comparator already tolerates float-level
                    # sampling differences at the interpolated trouser hem.
                    assert attr in ("POSITION","NORMAL","WEIGHTS_0"), (part,attr)
                    limit = 1e-4 if attr == "NORMAL" else 1e-6
                    diff = max(abs(p-q) for (p,),(q,) in zip(struct.iter_unpack("<f",v0),struct.iter_unpack("<f",v1),strict=True))
                    assert diff < limit, (part,attr,diff)
                    max_hem = max(max_hem, diff)
                else:
                    assert cage or part in ("Skin palette","Natural toenail plates"), (part,attr)
                    assert attr in ("POSITION","NORMAL"), (part,attr)
                    if attr == "POSITION":
                        for (p,q,(_,v)) in zip(struct.iter_unpack("<3f",v0),struct.iter_unpack("<3f",v1),uv,strict=True):
                            if p == q:
                                continue
                            distance=sum((i-j)**2 for i,j in zip(p,q))**0.5
                            assert distance < 0.0015, (part,distance)
                            if cage or part == "Skin palette":
                                assert abs(v-.43)<1e-6, (part,p,q,v)
                                if cage or "skins" in old:
                                    assert (group is not x["attributes"]) or p[1]<.12, (part,p)
                changes.add((part,attr))
    return sorted(changes), max_hem


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_toe_clearance.py BEFORE.glb AFTER.glb")
    print(compare(*sys.argv[1:]))
