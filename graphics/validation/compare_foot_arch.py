"""Check that a new plantar ring per foot leaves the original body atlas intact."""
import struct
import sys
from compare_added_toenails import load, accessor


def records(doc, data, primitive, name):
    metadata, raw = accessor(doc, data, primitive["attributes"][name])
    stride = len(raw) // metadata["count"]
    return [raw[i:i+stride] for i in range(0, len(raw), stride)]


def triangles(doc, data, primitive):
    _, raw = accessor(doc, data, primitive["indices"])
    return list(struct.iter_unpack("<3I", raw))


def compare(before, after):
    old, old_bin = load(before)
    new, new_bin = load(after)
    a, b = old["meshes"][0]["primitives"], new["meshes"][0]["primitives"]
    assert len(a) == len(b) == 14
    assert old["materials"] == new["materials"] and old["nodes"] == new["nodes"]
    for i, (x, y) in enumerate(zip(a[1:], b[1:]), 1):
        assert x == y
        assert accessor(old, old_bin, x["indices"]) == accessor(new, new_bin, y["indices"])
        for name, index in x["attributes"].items():
            ax, bx = accessor(old, old_bin, index), accessor(new, new_bin, y["attributes"][name])
            if i == 9 and name in ("POSITION", "NORMAL", "WEIGHTS_0"):
                limit = 1e-4 if name == "NORMAL" else 1e-6
                assert ax[0]["count"] == bx[0]["count"]
                diff = max(abs(p-q) for (p,), (q,) in zip(struct.iter_unpack("<f", ax[1]), struct.iter_unpack("<f", bx[1])))
                assert diff < limit, (i, name, diff)
            else:
                assert ax == bx, (i, name)

    x, y = a[0], b[0]
    uv = [struct.unpack("<2f", r) for r in records(old,old_bin,x,"TEXCOORD_0")]
    # The last two original (0.5,0) caps are the left and right sole centers.
    caps = [i for i, value in enumerate(uv) if value == (0.5,0.)][-2:]
    assert len(caps) == 2
    def mapped(i):
        return i + 56 * sum(i >= cap for cap in caps)
    inserted = set()
    for cap in caps:
        inserted.update(range(mapped(cap)-56, mapped(cap)))
    assert len(inserted) == 112
    for name in x["attributes"]:
        previous = records(old,old_bin,x,name)
        current = records(new,new_bin,y,name)
        assert len(current) == len(previous) + 112
        for i, value in enumerate(previous):
            actual = current[mapped(i)]
            if value == actual:
                continue
            if name == "POSITION":
                assert i in caps or (abs(uv[i][1]-.015/1.8)<1e-6 and any(0<cap-i<600 for cap in caps)), (name,i,uv[i])
            elif name == "NORMAL":
                assert uv[i][1] < .065 and any(0<=cap-i<750 for cap in caps), (name,i,uv[i])
            else:
                raise AssertionError((name,i,uv[i]))
    old_tris = triangles(old,old_bin,x)
    new_tris = triangles(new,new_bin,y)
    assert len(new_tris) == len(old_tris) + 224
    # Only the two old flat fans are replaced, and every prior side/toe
    # triangle maps to the same exact vertex order as before.
    former = [tuple(mapped(i) for i in t) for t in old_tris if not any(i in caps for i in t)]
    latter = [t for t in new_tris if not any(i in inserted for i in t)]
    assert former == latter
    if "skins" in old:
        assert old["skins"] == new["skins"]
        idx = old["skins"][0]["inverseBindMatrices"]
        assert accessor(old,old_bin,idx) == accessor(new,new_bin,idx)
        weights = records(new,new_bin,y,"WEIGHTS_0")
        joints = records(new,new_bin,y,"JOINTS_0")
        for cap, joint in zip(caps,(13,14)):
            for i in range(mapped(cap)-56,mapped(cap)):
                js=struct.unpack("<4H",joints[i]);ws=struct.unpack("<4f",weights[i])
                assert [(j,w) for j,w in zip(js,ws) if w] == [(joint,1.)]


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_foot_arch.py BEFORE.glb AFTER.glb")
    compare(sys.argv[1],sys.argv[2])
    print("Original atlas, toes, nail plates, rig and all non-sole triangles preserved")
