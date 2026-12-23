"""Compare original pinna sculpting against the previous GLB export."""
import struct
import sys

from compare_added_toenails import accessor, load


def read(doc, data, index):
    metadata = doc["accessors"][index]
    if "bufferView" not in metadata:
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
    hair_delta = None
    for x, y in zip(old["meshes"][0]["primitives"], new["meshes"][0]["primitives"], strict=True):
        assert x.keys() == y.keys()
        part = old["materials"][x["material"]]["name"]
        assert old["materials"][x["material"]] == new["materials"][y["material"]]
        old_groups = [x["attributes"], *x.get("targets", [])]
        new_groups = [y["attributes"], *y.get("targets", [])]
        indices = read(old, a, x["indices"]), read(new, b, y["indices"])
        if part == "Original sculpted hair":
            counts = tuple(v[0]["count"] for v in indices)
            assert abs(counts[1] - counts[0]) <= 192, (part, counts)
            v0 = old["accessors"][x["attributes"]["POSITION"]]["count"]
            v1 = new["accessors"][y["attributes"]["POSITION"]]["count"]
            assert abs(v1-v0) <= 64, (v0,v1)
            hair_delta = (v1-v0, (counts[1]-counts[0])//3)
        else:
            assert indices[0] == indices[1], part
        for g0,g1 in zip(old_groups,new_groups,strict=True):
            assert g0.keys() == g1.keys()
            for attr in g0:
                m0,v0=read(old,a,g0[attr])
                m1,v1=read(new,b,g1[attr])
                if (m0,v0)==(m1,v1):
                    continue
                if part == "Original sculpted hair":
                    # Scalp shell is clipped/re-anchored against changed neutral skin.
                    changed.add((part,attr))
                    continue
                assert part == "Skin palette", (part, attr)
                assert attr in ("POSITION","NORMAL","COLOR_0"), (part,attr)
                assert {k:v for k,v in m0.items() if k not in ("min","max")} == {k:v for k,v in m1.items() if k not in ("min","max")}
                assert v0 is not None and v1 is not None
                if attr == "POSITION":
                    for p,q in zip(struct.iter_unpack("<3f",v0),struct.iter_unpack("<3f",v1),strict=True):
                        delta=sum((i-j)**2 for i,j in zip(p,q))**0.5
                        maximum=max(maximum,delta)
                        assert delta < 0.009, (part,delta)
                changed.add((part,attr))
    assert ("Skin palette","POSITION") in changed
    return sorted(changed),maximum,hair_delta


if __name__ == "__main__":
    print(compare(*sys.argv[1:]))
