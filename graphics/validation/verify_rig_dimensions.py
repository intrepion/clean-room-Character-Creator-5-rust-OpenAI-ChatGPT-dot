"""Independently measure rest-joint distances from a rigged GLB."""
import json
import math
import struct
import sys
from compare_added_toenails import load, accessor


def measure(path):
    doc, data = load(path)
    skin, = doc["skins"]
    meta, matrices = accessor(doc, data, skin["inverseBindMatrices"])
    assert meta["componentType"] == 5126 and meta["type"] == "MAT4"
    # The authored bind matrices use identity rotational bases and
    # negative world translations; don't use posed node transforms.
    pivots = {}
    for node, m in zip(skin["joints"], struct.iter_unpack("<16f", matrices), strict=True):
        assert m[:12] == (1,0,0,0,0,1,0,0,0,0,1,0) and m[15] == 1
        name=doc["nodes"][node]["name"]
        assert name not in pivots
        pivots[name]=tuple(-x for x in m[12:15])
    def distance(a,b):
        return math.dist(pivots[a],pivots[b])
    quantities = [
        distance("Left shoulder","Right shoulder"),
        distance("Left hip","Right hip"),
        distance("Left shoulder","Left elbow")+distance("Left elbow","Left wrist"),
        distance("Left hip","Left knee")+distance("Left knee","Left ankle"),
    ]
    return [math.floor(metres*1000+0.5) for metres in quantities]


if __name__ == "__main__":
    if len(sys.argv)!=3:
        raise SystemExit("verify_rig_dimensions.py CHARACTER.glb MEASUREMENTS_JSON")
    actual=measure(sys.argv[1])
    expected=json.loads(sys.argv[2])
    assert actual==expected,(actual,expected)
    print(json.dumps({"rig_mm":actual,"matched":True}))
