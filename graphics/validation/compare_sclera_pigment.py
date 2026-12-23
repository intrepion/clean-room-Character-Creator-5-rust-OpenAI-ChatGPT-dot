"""Verify sclera-only COLOR_0 addition while preserving all geometry and rig data."""
import struct
import sys
from compare_added_toenails import load, accessor


def read(doc, data, index):
    meta = doc["accessors"][index]
    if "bufferView" not in meta:
        return meta, None
    return accessor(doc, data, index)


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    ignore = {"bufferViews", "accessors", "buffers", "meshes", "skins"}
    assert {k:v for k,v in old.items() if k not in ignore} == {k:v for k,v in new.items() if k not in ignore}
    assert len(old["meshes"]) == len(new["meshes"]) == 1
    m0, m1 = old["meshes"][0], new["meshes"][0]
    assert {k:v for k,v in m0.items() if k!="primitives"} == {k:v for k,v in m1.items() if k!="primitives"}
    if "skins" in old:
        for s,t in zip(old["skins"],new["skins"],strict=True):
            assert {k:v for k,v in s.items() if k!="inverseBindMatrices"} == {k:v for k,v in t.items() if k!="inverseBindMatrices"}
            assert read(old,a,s["inverseBindMatrices"]) == read(new,b,t["inverseBindMatrices"])
    else:
        assert "skins" not in new
    count=0
    for x,y in zip(m0["primitives"],m1["primitives"],strict=True):
        skip={"indices","attributes","targets"}
        assert {k:v for k,v in x.items() if k not in skip} == {k:v for k,v in y.items() if k not in skip}
        assert read(old,a,x["indices"]) == read(new,b,y["indices"])
        part=old["materials"][x["material"]]["name"]
        expected=set(x["attributes"])
        if part=="Sclera":
            assert "COLOR_0" not in expected
            expected.add("COLOR_0")
            metadata, colors=read(new,b,y["attributes"]["COLOR_0"])
            assert metadata["componentType"]==5121 and metadata["normalized"] and metadata["type"]=="VEC4"
            assert metadata["count"]==old["accessors"][x["attributes"]["POSITION"]]["count"]
            for color in struct.iter_unpack("<4B",colors):
                assert color[3]==255 and min(color[:3])>=220
                count+=1
        assert set(y["attributes"])==expected
        for k,i in x["attributes"].items():
            assert read(old,a,i)==read(new,b,y["attributes"][k]),(part,k)
        for t0,t1 in zip(x.get("targets",[]),y.get("targets",[]),strict=True):
            assert t0.keys()==t1.keys()
            for k,i in t0.items():
                assert read(old,a,i)==read(new,b,t1[k]),(part,k)
    assert count>0
    return count


if __name__=="__main__":
    if len(sys.argv)!=3: raise SystemExit("compare_sclera_pigment.py BEFORE.glb AFTER.glb")
    print(f"{compare(*sys.argv[1:])} sclera tint vertices; all original geometry, materials and rig exact")
