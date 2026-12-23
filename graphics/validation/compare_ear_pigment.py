"""Verify localized ear pigmentation changes only original skin COLOR_0 bytes."""
import struct
import sys
from compare_added_toenails import load, accessor


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    assert old == new and len(a) == len(b), "GLB structure changed"
    primitive = new["meshes"][0]["primitives"][0]
    assert new["materials"][primitive["material"]]["name"] == "Skin palette"
    color_id = primitive["attributes"]["COLOR_0"]
    attribute = new["accessors"][color_id]
    assert attribute["componentType"] == 5121 and attribute["normalized"]
    view = new["bufferViews"][attribute["bufferView"]]
    start = view.get("byteOffset", 0)
    end = start + view["byteLength"]
    assert a[:start] == b[:start] and a[end:] == b[end:], "unrelated GLB bytes"
    _, uv = accessor(new, b, primitive["attributes"]["TEXCOORD_0"])
    count = 0
    for old_c, new_c, (u, v) in zip(
        struct.iter_unpack("<4B", a[start:end]),
        struct.iter_unpack("<4B", b[start:end]),
        struct.iter_unpack("<2f", uv),
    ):
        if old_c == new_c:
            continue
        assert 0.19 < min(u, 1-u) < 0.26 and 0.62 < v < 0.72, (u, v)
        assert new_c[3] == old_c[3] == 255
        assert 0 <= old_c[0] - new_c[0] <= 14
        assert 0 <= old_c[1] - new_c[1] <= 8
        assert 0 <= old_c[2] - new_c[2] <= 2
        count += 1
    assert 0 < count < 100, count
    return count


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_ear_pigment.py BEFORE.glb AFTER.glb")
    print(f"{compare(*sys.argv[1:])} original ear skin vertices changed; all other GLB bytes exact")
