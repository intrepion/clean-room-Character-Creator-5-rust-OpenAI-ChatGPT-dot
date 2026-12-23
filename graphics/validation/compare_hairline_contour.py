"""Independent GLB comparison: only clipped scalp hair may change."""
import struct
import sys
from pathlib import Path
from compare_added_toenails import load, accessor


def read(doc, data, index):
    meta = doc["accessors"][index]
    return accessor(doc, data, index) if "bufferView" in meta else (meta, None)


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    assert old["materials"] == new["materials"]
    assert old["nodes"] == new["nodes"]
    assert old.get("scenes") == new.get("scenes")
    skins0, skins1 = old.get("skins", []), new.get("skins", [])
    for x, y in zip(skins0, skins1, strict=True):
        assert {k:v for k,v in x.items() if k!="inverseBindMatrices"} == {k:v for k,v in y.items() if k!="inverseBindMatrices"}
        assert read(old,a,x["inverseBindMatrices"]) == read(new,b,y["inverseBindMatrices"])
    changed = False
    m0, m1 = old["meshes"][0], new["meshes"][0]
    assert {k:v for k,v in m0.items() if k!="primitives"} == {k:v for k,v in m1.items() if k!="primitives"}
    for x, y in zip(m0["primitives"], m1["primitives"], strict=True):
        assert x.keys()==y.keys() and x["material"]==y["material"]
        assert x.get("mode")==y.get("mode")
        part=old["materials"][x["material"]]["name"]
        groups0,groups1=[x["attributes"],*x.get("targets",[])],[y["attributes"],*y.get("targets",[])]
        if part!="Original sculpted hair":
            assert read(old,a,x["indices"])==read(new,b,y["indices"]),part
            for g0,g1 in zip(groups0,groups1,strict=True):
                assert g0.keys()==g1.keys()
                for k in g0:
                    assert read(old,a,g0[k])==read(new,b,g1[k]),(part,k)
        else:
            changed |= read(old,a,x["indices"])!=read(new,b,y["indices"])
            for g0,g1 in zip(groups0,groups1,strict=True):
                assert g0.keys()==g1.keys()
                for k in g0:
                    (meta0,v0),(meta1,v1)=read(old,a,g0[k]),read(new,b,g1[k])
                    assert meta0["componentType"]==meta1["componentType"] and meta0["type"]==meta1["type"]
                    if k=="JOINTS_0":
                        assert set(struct.iter_unpack("<4H",v0))==set(struct.iter_unpack("<4H",v1))
                    if k=="WEIGHTS_0":
                        assert set(struct.iter_unpack("<4f",v0))==set(struct.iter_unpack("<4f",v1))
                    changed |= (meta0,v0)!=(meta1,v1)
                    if v0 is None or v1 is None:
                        assert v0 is None and v1 is None
    if not changed:
        assert Path(before).read_bytes()==Path(after).read_bytes()
    return changed


if __name__=="__main__":
    print("Only hair topology and attached attributes changed" if compare(*sys.argv[1:]) else "GLB byte-exact")
