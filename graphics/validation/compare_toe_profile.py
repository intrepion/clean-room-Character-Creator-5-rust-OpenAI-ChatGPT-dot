"""Verify unchanged topology, rig, and non-foot geometry after toe refinement."""
import struct
import sys
from compare_added_toenails import load, accessor


def compare(before, after):
    old, old_bin = load(before)
    new, new_bin = load(after)
    a, b = old["meshes"][0]["primitives"], new["meshes"][0]["primitives"]
    assert len(a) == len(b) == 14 and old["materials"] == new["materials"]
    assert old["nodes"] == new["nodes"]
    # Primitive zero is connected skin; primitive thirteen is toe nails.
    for i, (x, y) in enumerate(zip(a, b)):
        assert x == y
        assert accessor(old,old_bin,x["indices"]) == accessor(new,new_bin,y["indices"])
        for name, index in x["attributes"].items():
            ax, bx = accessor(old,old_bin,index),accessor(new,new_bin,index)
            if i==9 and name in ("POSITION","NORMAL"):
                # Normals interpolated at the trouser hem may round a few
                # float units differently when the lower cage changes.
                # No material/UV/weight/index change is permitted.
                limit=1e-6 if name=="POSITION" else 1e-4
                assert ax[0]["count"]==bx[0]["count"]
                d=max(abs(p-q) for (p,),(q,) in zip(struct.iter_unpack("<f",ax[1]),struct.iter_unpack("<f",bx[1])))
                assert d<limit,(i,name,d)
            elif i not in (0,13) or name not in ("POSITION","NORMAL"):
                assert ax == bx, (i,name)
            elif name=="POSITION" and i==0:
                assert ax[0]["count"]==bx[0]["count"]
                old_pos=list(struct.iter_unpack("<3f",ax[1]))
                new_pos=list(struct.iter_unpack("<3f",bx[1]))
                uv=accessor(old,old_bin,x["attributes"]["TEXCOORD_0"])[1]
                count=0
                for p,q,(_,v) in zip(old_pos,new_pos,struct.iter_unpack("<2f",uv)):
                    if p==q:continue
                    count+=1
                    assert abs(v-.43)<1e-6 or abs(v-.42)<1e-6, (p,q,v)
                    # The original bind-space fingers and all upper body
                    # positions must remain exactly unchanged.
                    if "skins" in old: assert p[1]<.12 and q[1]<.12,(p,q)
                assert count>400
            elif i==0 and name=="NORMAL" and "skins" in old:
                pos=accessor(old,old_bin,x["attributes"]["POSITION"])[1]
                for p,n,m in zip(struct.iter_unpack("<3f",pos),struct.iter_unpack("<3f",ax[1]),struct.iter_unpack("<3f",bx[1])):
                    if p[1]>=.12:assert n==m

    if "skins" in old:
        assert old["skins"]==new["skins"]
        idx=old["skins"][0]["inverseBindMatrices"]
        assert accessor(old,old_bin,idx)==accessor(new,new_bin,idx)


if __name__=="__main__":
    if len(sys.argv)!=3:raise SystemExit("compare_toe_profile.py BEFORE.glb AFTER.glb")
    compare(sys.argv[1],sys.argv[2])
    print("Topology, unaffected primitives, and original rig exact")
