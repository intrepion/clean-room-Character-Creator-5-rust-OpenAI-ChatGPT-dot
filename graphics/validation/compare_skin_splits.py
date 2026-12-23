"""Independent check: skin loses only redundant vertices; all other parts exact."""
import sys
from collections import Counter
from compare_added_toenails import accessor, load


def read(doc, data, idx):
    m = doc["accessors"][idx]
    return accessor(doc, data, idx) if "bufferView" in m else (m, None)


def skin_rows(doc, data, primitive):
    groups = [primitive["attributes"], *primitive.get("targets", [])]
    cols = []
    count = doc["accessors"][groups[0]["POSITION"]]["count"]
    for group in groups:
        for key, idx in sorted(group.items()):
            meta, raw = read(doc, data, idx)
            assert meta["count"] == count
            if raw is None:
                # The expression exporter uses implicit zero float VEC3 deltas.
                assert meta["componentType"] == 5126 and meta["type"] == "VEC3"
                raw = bytes(count * 12)
            stride = len(raw) // count
            assert stride * count == len(raw)
            cols.append([raw[i:i+stride] for i in range(0,len(raw),stride)])
    return Counter(zip(*cols,strict=True))


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    for key in ("materials","nodes","scenes"):
        assert old.get(key)==new.get(key),key
    for x,y in zip(old.get("skins",[]),new.get("skins",[]),strict=True):
        assert {k:v for k,v in x.items() if k!="inverseBindMatrices"}=={k:v for k,v in y.items() if k!="inverseBindMatrices"}
        assert read(old,a,x["inverseBindMatrices"])==read(new,b,y["inverseBindMatrices"])
    delta = None
    for x,y in zip(old["meshes"][0]["primitives"],new["meshes"][0]["primitives"],strict=True):
        assert x["material"]==y["material"]
        part=old["materials"][x["material"]]["name"]
        groups0,groups1=[x["attributes"],*x.get("targets",[])],[y["attributes"],*y.get("targets",[])]
        for g0,g1 in zip(groups0,groups1,strict=True):assert g0.keys()==g1.keys()
        if part=="Skin palette" and "standing body pilot" not in old["asset"]["generator"]:
            c0,c1=skin_rows(old,a,x),skin_rows(new,b,y)
            assert not c1-c0, "new or modified skin vertex attribute"
            n0=sum(c0.values());n1=sum(c1.values())
            i0=old["accessors"][x["indices"]]["count"]//3;i1=new["accessors"][y["indices"]]["count"]//3
            assert n0>=n1 and i0>=i1
            delta=(n0-n1,i0-i1)
            assert delta[1]==2*delta[0],delta
        else:
            assert read(old,a,x["indices"])==read(new,b,y["indices"]),part
            for g0,g1 in zip(groups0,groups1,strict=True):
                for k in g0:assert read(old,a,g0[k])==read(new,b,g1[k]),(part,k)
    return delta


if __name__=="__main__":
    if len(sys.argv)!=3:raise SystemExit("compare_skin_splits.py BEFORE.glb AFTER.glb")
    print(compare(*sys.argv[1:]))
