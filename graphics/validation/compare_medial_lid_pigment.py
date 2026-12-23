"""Require an exact GLB structure and only localized medial lid color changes."""
import math
import struct
import sys
from compare_added_toenails import accessor, load


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    assert old == new and len(a) == len(b), "GLB structure changed"
    primitive, = [p for p in new["meshes"][0]["primitives"]
                  if new["materials"][p["material"]]["name"] == "Eyelid skin"]
    attr = new["accessors"][primitive["attributes"]["COLOR_0"]]
    assert attr["componentType"] == 5121 and attr["normalized"]
    view = new["bufferViews"][attr["bufferView"]]
    start = view.get("byteOffset", 0)
    end = start + view["byteLength"]
    assert a[:start] == b[:start] and a[end:] == b[end:], "Unrelated GLB bytes changed"
    _, uv = accessor(new, b, primitive["attributes"]["TEXCOORD_0"])
    count = [0, 0]
    assert attr["count"] % 2 == 0
    for i, (old_c, new_c, (u, t)) in enumerate(zip(
        struct.iter_unpack("<4B", a[start:end]),
        struct.iter_unpack("<4B", b[start:end]),
        struct.iter_unpack("<2f", uv), strict=True,
    )):
        if old_c == new_c:
            continue
        side = int(i >= attr["count"] // 2)
        # The bind-space left medial corner is u=0/1, the right is u=.5.
        assert math.cos(math.tau * u) * (1 - 2 * side) > 0 and t < 1, (side, u, t)
        assert old_c[0] == new_c[0] and old_c[3] == new_c[3] == 255
        assert 0 <= old_c[1] - new_c[1] <= 31
        assert 0 <= old_c[2] - new_c[2] <= 41
        assert min(new_c[:3]) >= 155
        count[side] += 1
    assert min(count) > 0, count
    return count


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_medial_lid_pigment.py BEFORE.glb AFTER.glb")
    print(f"{compare(*sys.argv[1:])} bilateral medial lid tint vertices; all other GLB bytes exact")
