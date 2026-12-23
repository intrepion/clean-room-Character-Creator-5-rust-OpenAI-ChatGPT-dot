"""Confirm that only original fitted-garment vertex color data changed."""
import struct
import sys
from compare_added_toenails import load, accessor


def compare(before, after):
    old, old_bin = load(before)
    new, new_bin = load(after)
    a, b = old["meshes"][0]["primitives"], new["meshes"][0]["primitives"]
    assert len(a) == len(b) == 14
    assert old["materials"] == new["materials"] and old["nodes"] == new["nodes"]
    for i, (x, y) in enumerate(zip(a, b)):
        assert x["material"] == y["material"]
        assert accessor(old, old_bin, x["indices"]) == accessor(new, new_bin, y["indices"])
        for name, index in x["attributes"].items():
            assert accessor(old, old_bin, index) == accessor(new, new_bin, y["attributes"][name]), (i, name)
        if i in (8, 9):
            assert set(y["attributes"]) == set(x["attributes"]) | {"COLOR_0"}
            assert "COLOR_0" not in x["attributes"]
            meta, raw = accessor(new,new_bin,y["attributes"]["COLOR_0"])
            assert meta["componentType"] == 5121 and meta["normalized"] is True
            assert meta["count"] == new["accessors"][y["attributes"]["POSITION"]]["count"]
            colors = list(struct.iter_unpack("<4B", raw))
            assert len(colors) == meta["count"]
            assert all(190 <= r <= 255 and r == g == b and a == 255 for r,g,b,a in colors)
            assert sum(r < 210 for r,_,_,_ in colors)>40
            assert sum(r >= 245 for r,_,_,_ in colors)>len(colors)//3
        else:
            assert set(x["attributes"]) == set(y["attributes"])
    if "skins" in old:
        sa,sb=old["skins"][0],new["skins"][0]
        assert {k:v for k,v in sa.items() if k!="inverseBindMatrices"} == {k:v for k,v in sb.items() if k!="inverseBindMatrices"}
        assert accessor(old,old_bin,sa["inverseBindMatrices"]) == accessor(new,new_bin,sb["inverseBindMatrices"])


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_garment_tints.py BEFORE.glb AFTER.glb")
    compare(sys.argv[1],sys.argv[2])
    print("Every original GLB geometry/material/rig attribute exact; only two clothing COLOR_0 attributes added")
