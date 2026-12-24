"""Independent expression-target and skeletal deformation comparison."""
import argparse
import json
import numpy as np
from compare_added_toenails import load
from expression_targets import check_expression
from verify_textured_rig_pose import bone_matrices,deform,verify


def check(static,original,textured):
    # First independently reconstruct the ordinary saved pose.
    base=verify(static,original,textured)
    a,ad=load(original);b,bd=load(textured)
    check_expression(a);check_expression(b)
    # Explicit weights in the imported file, including simultaneous targets.
    blends=([1,0,0],[0,1,0],[0,0,1],[.25,.5,.25],[.35,.1,.55])
    result=[]
    for edit in (None,'Left elbow'):
        ma=bone_matrices(a,ad,edit);mb=bone_matrices(b,bd,edit)
        for blend in blends:
            poserr=normerr=0.;changed=0;by_part={}
            for x,y in zip(a['meshes'][0]['primitives'],b['meshes'][0]['primitives'],strict=True):
                pa,na=deform(a,ad,x,ma,blend);pb,nb=deform(b,bd,y,mb,blend)
                p0,n0=deform(a,ad,x,ma)
                assert len(pa)==len(pb)
                poserr=max(poserr,float(abs(pa-pb).max()));normerr=max(normerr,float(abs(na-nb).max()))
                moved=int((np.linalg.norm(pa-p0,axis=1)>1e-5).sum())
                if moved:
                    name=a['materials'][x['material']]['name']
                    assert name in ('Eyelid skin','Upper lashes','Lower lashes'),name
                    by_part[name]=moved;changed+=moved
            assert poserr<1e-10 and normerr<1e-10
            # A target may coincide with the source expression, legitimately.
            result.append({'weights':blend,'edited_joint':edit,'moved_corners':changed,'parts':by_part,'position_error_m':poserr,'normal_error':normerr})
    assert any(row['moved_corners']>100 for row in result)
    return {'base_pose':base,'expression_comparisons':result}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('static','original','textured'):parser.add_argument(name)
    args=parser.parse_args();print(json.dumps(check(args.static,args.original,args.textured)))
