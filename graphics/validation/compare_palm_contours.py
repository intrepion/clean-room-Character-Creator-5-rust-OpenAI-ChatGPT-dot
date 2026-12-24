"""Verify a fixed-atlas palm-only sculpt against independent baseline GLBs."""
import math
import struct
import sys
from compare_added_toenails import accessor, load


def target(doc, data, idx):
    metadata = doc["accessors"][idx]
    if "bufferView" not in metadata:
        assert "sparse" not in metadata
        return metadata, None
    return accessor(doc, data, idx)


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    for key in ("materials", "nodes", "skins", "scenes"):
        assert old.get(key) == new.get(key), key
    if "skins" in old:
        i = old["skins"][0]["inverseBindMatrices"]
        assert accessor(old, a, i) == accessor(new, b, i)
    cage = old["asset"]["generator"] in ("Formwright original standing body pilot", "Formwright editable shape cage")
    rest = cage or "skins" in old
    count, max_shift = 0, 0.0
    for x, y in zip(old["meshes"][0]["primitives"], new["meshes"][0]["primitives"], strict=True):
        assert x == y
        assert accessor(old, a, x["indices"]) == accessor(new, b, y["indices"])
        part = old["materials"][x["material"]]["name"]
        uv = list(struct.iter_unpack("<2f", accessor(old, a, x["attributes"]["TEXCOORD_0"])[1]))
        positions = list(struct.iter_unpack("<3f", accessor(old, a, x["attributes"]["POSITION"])[1]))
        revised = list(struct.iter_unpack("<3f", accessor(new, b, y["attributes"]["POSITION"])[1]))
        changed = {i for i, (p, q) in enumerate(zip(positions, revised, strict=True)) if p != q}
        adjacent = set(changed)
        for triangle in struct.iter_unpack("<3I", accessor(old, a, x["indices"])[1]):
            if any(i in changed for i in triangle):
                adjacent.update(triangle)
        # Also allow a welded duplicate of a neighboring surface vertex.
        welded = {positions[i] for i in adjacent}
        adjacent.update(i for i, pos in enumerate(positions) if pos in welded)
        # Long sleeves subdivide a wrist edge at their cuff. The inserted
        # unchanged-position vertex interpolates normals from a neighboring
        # original vertex, one extra edge away from the displaced pad.
        cuff = set()
        if not cage and part == "Skin palette":
            for triangle in struct.iter_unpack("<3I", accessor(old, a, x["indices"])[1]):
                if any(i in adjacent for i in triangle):
                    cuff.update(i for i in triangle if 0.915 / 1.8 < uv[i][1] < 0.951 / 1.8)
        for ta, tb in zip(x.get("targets", []), y.get("targets", []), strict=True):
            assert ta == tb
            for name, idx in ta.items():
                m0, t0 = target(old, a, idx)
                m1, t1 = target(new, b, tb[name])
                if (m0, t0) == (m1, t1):
                    continue
                # Height scales Y and recomputes the original local normals.
                # Its position deltas remain exact; only the affected
                # neighboring normal deltas can differ.
                assert cage and old["meshes"][0].get("extras", {}).get("targetNames") == ["Height Minimum", "Height Maximum"] and name == "NORMAL", (part, "target", name)
                assert m0 == m1 and t0 is not None and t1 is not None
                for i, (n0, n1) in enumerate(zip(struct.iter_unpack("<3f", t0), struct.iter_unpack("<3f", t1), strict=True)):
                    if n0 != n1:
                        assert i in adjacent and math.dist(n0, n1) < 0.01, (part, "height target normal", i)
        for attr, idx in x["attributes"].items():
            m0, v0 = accessor(old, a, idx)
            m1, v1 = accessor(new, b, idx)
            if (m0, v0) == (m1, v1):
                continue
            assert {k:v for k,v in m0.items() if k not in ("min", "max")} == {k:v for k,v in m1.items() if k not in ("min", "max")}
            if part == "Fitted top":
                # The same sleeve-ring normals displace the cloth by its
                # existing 8 mm clearance. Only interpolated cuff vertices
                # can move, including tiny derived rig-weight rounding.
                assert attr in ("POSITION", "NORMAL", "WEIGHTS_0"), (part, attr)
                fmt = "<4f" if attr == "WEIGHTS_0" else "<3f"
                limit = {"POSITION": 0.00025, "NORMAL": 0.03, "WEIGHTS_0": 2e-6}[attr]
                for i, (p, q) in enumerate(zip(struct.iter_unpack(fmt, v0), struct.iter_unpack(fmt, v1), strict=True)):
                    if p != q:
                        assert 0.915 / 1.8 < uv[i][1] < 0.951 / 1.8 and math.dist(p, q) < limit, (part, attr, i)
                        if attr == "POSITION" and rest:
                            n0 = struct.unpack_from("<3f", accessor(old, a, x["attributes"]["NORMAL"])[1], i*12)
                            n1 = struct.unpack_from("<3f", accessor(new, b, y["attributes"]["NORMAL"])[1], i*12)
                            assert math.dist(tuple(q[j]-p[j] for j in range(3)), tuple(0.008*(n1[j]-n0[j]) for j in range(3))) < 1e-6
                        if attr == "WEIGHTS_0":
                            assert all((x == 0) == (y == 0) for x,y in zip(p,q)) and abs(sum(q)-1) < 1e-6
                continue
            assert cage or part == "Skin palette", (part, attr)
            assert attr in ("POSITION", "NORMAL"), (part, attr)
            if attr == "NORMAL":
                for i, (n0, n1) in enumerate(zip(struct.iter_unpack("<3f", v0), struct.iter_unpack("<3f", v1), strict=True)):
                    if n0 != n1:
                        assert i in adjacent or (i in cuff and math.dist(n0, n1) < 0.03), (part, "normal outside palm/cuff neighborhood", i)
            if attr == "POSITION":
                for p, q, (u, v) in zip(struct.iter_unpack("<3f", v0), struct.iter_unpack("<3f", v1), uv, strict=True):
                    if p == q:
                        continue
                    assert any(abs(v - row / 1.8) < 1e-6 for row in (0.890, 0.872)), (u, v, p, q)
                    assert not 2 <= round(u * 38) <= 6, (u, v)
                    shift = math.dist(p, q)
                    assert 0 < shift < 0.0037, (shift, p, q)
                    if rest:
                        assert p[:2] == q[:2] and 0 < p[2] < q[2], (p, q)
                    max_shift = max(max_shift, shift)
                    count += 1
    assert count > 0
    return count, max_shift


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_palm_contours.py BEFORE.glb AFTER.glb")
    print(compare(*sys.argv[1:]))
