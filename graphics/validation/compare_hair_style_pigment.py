"""Verify hair-style appearance refinement changes only existing hair COLOR_0 and roughness."""
from pathlib import Path
import sys
from compare_added_toenails import load


def compare(before, after):
    if Path(before).read_bytes() == Path(after).read_bytes():
        return "byte-exact"
    old, a = load(before)
    new, b = load(after)
    assert len(a) == len(b)
    materials = old["materials"]
    index, = [i for i, x in enumerate(materials) if x["name"] == "Original sculpted hair"]
    original = materials[index]["pbrMetallicRoughness"]
    updated = new["materials"][index]["pbrMetallicRoughness"]
    roughness = updated["roughnessFactor"]
    assert original["roughnessFactor"] == 0.68 and roughness in (0.58, 0.80)
    updated["roughnessFactor"] = original["roughnessFactor"]
    assert old == new, "Unexpected metadata change"
    hair, = [x for x in old["meshes"][0]["primitives"] if x["material"] == index]
    acc = old["accessors"][hair["attributes"]["COLOR_0"]]
    view = old["bufferViews"][acc["bufferView"]]
    start = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
    end = start + acc["count"] * 4
    assert acc["componentType"] == 5121 and acc["type"] == "VEC4" and acc["normalized"]
    assert a[:start] == b[:start] and a[end:] == b[end:], "Non-hair-pigment binary change"
    changes = sum(x != y for x, y in zip(a[start:end:4], b[start:end:4], strict=True))
    assert changes > 0
    return f"{changes}/{acc['count']} hair tint vertices changed; roughness {roughness}"


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_hair_style_pigment.py BEFORE.glb AFTER.glb")
    print(compare(*sys.argv[1:]))
