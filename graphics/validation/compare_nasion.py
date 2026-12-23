"""Compare exports before and after the original nasion refinement."""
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
    for key in ("materials", "skins"):
        assert old.get(key) == new.get(key), key
    for x,y in zip(old["nodes"],new["nodes"],strict=True):
        if x==y:
            continue
        assert x.get("name") in ("Left eye","Right eye"), (x,y)
        assert {k:v for k,v in x.items() if k!="translation"} == {k:v for k,v in y.items() if k!="translation"}
        assert all(abs(i-j)<0.000001 for i,j in zip(x["translation"],y["translation"],strict=True))
    if "skins" in old:
        i = old["skins"][0]["inverseBindMatrices"]
        m0,v0=read(old,a,i)
        m1,v1=read(new,b,i)
        assert m0==m1
        assert all(abs(i[0]-j[0])<0.000001 for i,j in zip(struct.iter_unpack("<f",v0),struct.iter_unpack("<f",v1),strict=True))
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
                assert part in ("Skin palette", "Eyelid skin", "Eyebrows", "Upper lashes", "Sclera", "Iris", "Pupil", "Original sculpted hair"), (part, attr)
                assert attr in ("POSITION", "NORMAL", "COLOR_0") or (part=="Original sculpted hair" and attr=="TEXCOORD_0"), (part, attr)
                if part in ("Sclera", "Iris", "Pupil"):
                    assert attr == "POSITION", (part, attr)
                assert {k:v for k,v in m0.items() if k not in ("min", "max")} == {k:v for k,v in m1.items() if k not in ("min", "max")}
                assert v0 is not None and v1 is not None
                if attr == "POSITION":
                    for p, q in zip(struct.iter_unpack("<3f", v0), struct.iter_unpack("<3f", v1), strict=True):
                        distance = sum((i-j)**2 for i,j in zip(p,q))**0.5
                        maximum = max(maximum, distance)
                        limit = 0.0055 if part == "Skin palette" else 0.000001 if part in ("Sclera", "Iris", "Pupil") else 0.003
                        assert distance < limit, (part, distance)
                changed.add((part, attr))
    assert ("Skin palette", "POSITION") in changed
    return sorted(changed), maximum


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_nasion.py BEFORE.glb AFTER.glb")
    print(compare(*sys.argv[1:]))
