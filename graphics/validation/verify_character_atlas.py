"""Independent comparison of character atlas geometry and interpolated UV provenance."""
import argparse
from collections import defaultdict
import itertools
import json

import numpy as np
from compare_added_toenails import accessor,load
from compare_paint_cage import read


def verify(original,painted,cage):
    old,a=load(original);new,b=load(painted);ref,c=load(cage)
    from expression_targets import compare_targets,is_expression,check_expression
    expression=is_expression(old)
    rigged=bool(old.get('skins'))
    assert new['asset']['generator']==('Formwright experimental expression character skin atlas' if expression else ('Formwright experimental rigged character skin atlas' if rigged else 'Formwright experimental character skin atlas'))
    if expression:
        check_expression(old);check_expression(new)
        for k in ('weights','extras'):assert old['meshes'][0][k]==new['meshes'][0][k]
    assert bool(new.get('skins'))==rigged
    if rigged:
        x,=old['skins'];y,=new['skins']
        assert {k:v for k,v in x.items() if k!='inverseBindMatrices'}=={k:v for k,v in y.items() if k!='inverseBindMatrices'}
        assert accessor(old,a,x['inverseBindMatrices'])==accessor(new,b,y['inverseBindMatrices'])
    for k in ('scene','scenes','nodes','materials'):assert old[k]==new[k],k
    before=old['meshes'][0]['primitives'];after=new['meshes'][0]['primitives'];p=ref['meshes'][0]['primitives'][0]
    assert len(before)==len(after)
    for i,(x,y) in enumerate(zip(before,after,strict=True)):
        assert x['material']==y['material']
        compare_targets(old,a,x,new,b,y,skin=(i==0))
        if i:
            assert x['attributes'].keys()==y['attributes'].keys()
            for k in x['attributes']:assert accessor(old,a,x['attributes'][k])==accessor(new,b,y['attributes'][k]),k
            assert accessor(old,a,x['indices'])==accessor(new,b,y['indices'])
        else:
            ii=read(old,a,x['indices']).ravel();jj=read(new,b,y['indices']).ravel()
            assert len(ii)==len(jj)
            assert set(y['attributes'])==set(x['attributes'])|{'TEXCOORD_1'}
            for k in x['attributes']:
                attr='TEXCOORD_1' if k=='TEXCOORD_0' else k
                assert np.array_equal(read(old,a,x['attributes'][k])[ii],read(new,b,y['attributes'][attr])[jj]),k
    # Reverse the transfer: look up triangles in paint UV space only, then
    # reconstruct both physical and semantic coordinates. This does not use
    # the generator's source-triangle IDs, spatial grid or barycentric code.
    ri=read(ref,c,p['indices']).reshape(-1,3)
    lookup=read(ref,c,p['attributes']['TEXCOORD_0']).astype(np.float64)[ri]
    physical=read(ref,c,p['attributes']['POSITION']).astype(np.float64)[ri]
    semantic=read(ref,c,p['attributes']['TEXCOORD_1']).astype(np.float64)[ri]
    skin=after[0];si=read(new,b,skin['indices']).reshape(-1,3)
    uv=read(new,b,skin['attributes']['TEXCOORD_0']).astype(np.float64)[si]
    pos=read(new,b,skin['attributes']['POSITION']).astype(np.float64)[si]
    olduv=read(new,b,skin['attributes']['TEXCOORD_1']).astype(np.float64)[si]
    grid=defaultdict(list);tol=1e-5
    for i,(lo,hi) in enumerate(zip(np.floor((lookup.min(axis=1)-tol)*128).astype(int),np.floor((lookup.max(axis=1)+tol)*128).astype(int),strict=True)):
        for key in itertools.product(*(range(x,y+1) for x,y in zip(lo,hi,strict=True))):grid[key].append(i)
    matrix=np.concatenate([lookup.transpose(0,2,1),np.ones((len(lookup),1,3))],axis=1)
    inverses=np.linalg.inv(matrix)
    max_pos=0.;max_sem=0.;max_outside=0.
    for triangle,target,sem in zip(uv,pos,olduv,strict=True):
        ids=grid[tuple(np.floor(triangle.mean(axis=0)*128).astype(int))]
        homogeneous=np.column_stack([triangle,np.ones(3)])
        weights=homogeneous@inverses[ids].transpose(0,2,1)
        pos_error=np.max(abs(weights@physical[ids]-target),axis=(1,2))
        sem_error=np.max(abs(weights@semantic[ids]-sem),axis=(1,2))
        outside=np.maximum(-weights,0).max(axis=(1,2))
        good=np.flatnonzero((pos_error<4e-6)&(sem_error<1e-4)&(outside<.001))
        assert len(good), 'no matching atlas triangle'
        best=min(good,key=lambda j:(pos_error[j]+sem_error[j]*.01,outside[j]))
        max_pos=max(max_pos,pos_error[best]);max_sem=max(max_sem,sem_error[best]);max_outside=max(max_outside,outside[best])
    return {'preserved_primitives':len(before)-1,'skin_triangles':len(si),'max_position_error_m':max_pos,'max_semantic_uv_error':max_sem,'max_outside_weight':max_outside}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('original','painted','cage'):parser.add_argument(name)
    args=parser.parse_args();print(json.dumps(verify(args.original,args.painted,args.cage)))
