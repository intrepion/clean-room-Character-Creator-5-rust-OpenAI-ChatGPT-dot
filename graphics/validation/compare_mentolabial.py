"""Compare exports before and after the original mentolabial refinement."""
import struct
import sys

from compare_added_toenails import accessor, load


def read(doc, data, index):
    metadata = doc["accessors"][index]
    if "bufferView" not in metadata:
        # The exporter uses implicit zero accessors for unaffected targets.
        return metadata, None
    return accessor(doc, data, index)


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    for key in ("materials", "nodes", "skins"):
        assert old.get(key) == new.get(key), key
    if "skins" in old:
        i = old["skins"][0]["inverseBindMatrices"]
        assert read(old, a, i) == read(new, b, i)
    changed = set()
    maximum = 0.0
    for x, y in zip(old["meshes"][0]["primitives"], new["meshes"][0]["primitives"], strict=True):
        assert x == y
        assert read(old, a, x["indices"]) == read(new, b, y["indices"])
        part = old["materials"][x["material"]]["name"]
        groups = [x["attributes"], *x.get("targets", [])]
        for group in groups:
            for attr, idx in group.items():
                m0, v0 = read(old, a, idx)
                m1, v1 = read(new, b, idx)
                if (m0, v0) == (m1, v1):
                    continue
                assert part in ("Skin palette", "Lips", "Lip division", "Mouth interior", "Lower teeth", "Tongue"), (part, attr)
                assert attr in ("POSITION", "NORMAL", "COLOR_0"), (part, attr)
                assert {k:v for k,v in m0.items() if k not in ("min", "max")} == {k:v for k,v in m1.items() if k not in ("min", "max")}
                assert v0 is not None and v1 is not None
                if attr == "POSITION":
                    for p, q in zip(struct.iter_unpack("<3f", v0), struct.iter_unpack("<3f", v1), strict=True):
                        distance = sum((i-j)**2 for i,j in zip(p,q))**0.5
                        maximum = max(maximum, distance)
                        assert distance < 0.003, (part, distance)
                changed.add((part, attr))
    assert ("Skin palette", "POSITION") in changed
    return sorted(changed), maximum


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_mentolabial.py BEFORE.glb AFTER.glb")
    print(compare(*sys.argv[1:]))
