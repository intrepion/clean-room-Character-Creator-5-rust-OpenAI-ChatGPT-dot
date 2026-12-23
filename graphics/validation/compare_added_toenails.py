"""Confirm the original GLB primitives and rig are unchanged; only toenails are added."""
import json
import struct
import sys
from pathlib import Path


def load(path):
    raw = Path(path).read_bytes()
    size = struct.unpack_from("<I", raw, 12)[0]
    return json.loads(raw[20:20+size]), raw[28+size:]


def accessor(doc, data, index):
    a = doc["accessors"][index]
    view = doc["bufferViews"][a["bufferView"]]
    start = view.get("byteOffset", 0)
    return {k: v for k, v in a.items() if k != "bufferView"}, data[start:start+view["byteLength"]]


def compare(before, after):
    old, old_bin = load(before)
    new, new_bin = load(after)
    a, b = old["meshes"][0]["primitives"], new["meshes"][0]["primitives"]
    assert len(a) == 13 and len(b) == 14
    for x, y in zip(a, b):
        assert x.keys() == y.keys() and x["attributes"].keys() == y["attributes"].keys()
        assert old["materials"][x["material"]] == new["materials"][y["material"]]
        for key in x["attributes"]:
            assert accessor(old, old_bin, x["attributes"][key]) == accessor(new, new_bin, y["attributes"][key]), key
        assert accessor(old, old_bin, x["indices"]) == accessor(new, new_bin, y["indices"])
    assert old["nodes"] == new["nodes"]
    toe = b[-1]
    assert new["materials"][toe["material"]]["name"] == "Natural toenail plates"
    assert new["accessors"][toe["attributes"]["POSITION"]]["count"] == 180
    assert new["accessors"][toe["indices"]]["count"] == 960
    if "skins" in old:
        sk_a, sk_b = old["skins"][0], new["skins"][0]
        assert {k:v for k,v in sk_a.items() if k!="inverseBindMatrices"} == {k:v for k,v in sk_b.items() if k!="inverseBindMatrices"}
        assert accessor(old, old_bin, sk_a["inverseBindMatrices"]) == accessor(new, new_bin, sk_b["inverseBindMatrices"])
        jm,joints = accessor(new,new_bin,toe["attributes"]["JOINTS_0"])
        wm,weights = accessor(new,new_bin,toe["attributes"]["WEIGHTS_0"])
        assert jm["componentType"]==5123 and wm["componentType"]==5126
        for i,(js,ws) in enumerate(zip(struct.iter_unpack("<4H",joints),struct.iter_unpack("<4f",weights))):
            assert [(j,w) for j,w in zip(js,ws) if w] == [(13 if i<90 else 14,1.)], (i,js,ws)
    else:
        assert "skins" not in new


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("compare_added_toenails.py BEFORE.glb AFTER.glb")
    compare(sys.argv[1],sys.argv[2])
    print("Original 13 primitives exact; 180 new ankle-weighted toe vertices")
