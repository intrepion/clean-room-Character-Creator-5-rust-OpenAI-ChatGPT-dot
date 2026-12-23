"""Independent corner-space reconstruction of original and texture-split rigs.

Uses exported joint nodes, inverse-bind matrices and four influences; checks
ordinary static snapshot correspondence and equivalent imported joint edits.
"""
import argparse
import json

import numpy as np
from compare_added_toenails import accessor,load
from compare_paint_cage import read


def rotation(q):
    x,y,z,w=q
    assert abs(x*x+y*y+z*z+w*w-1)<1e-5
    return np.array([[1-2*(y*y+z*z),2*(x*y-z*w),2*(x*z+y*w)],
                     [2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w)],
                     [2*(x*z-y*w),2*(y*z+x*w),1-2*(x*x+y*y)]])


def bone_matrices(doc,data,edit=None):
    skin,=doc['skins'];meta,raw=accessor(doc,data,skin['inverseBindMatrices'])
    assert meta['type']=='MAT4' and meta['componentType']==5126
    inverse=np.frombuffer(raw,dtype='<f4').astype(np.float64).reshape(-1,4,4).transpose(0,2,1)
    nodes=doc['nodes'];parents={}
    for i,node in enumerate(nodes):
        for child in node.get('children',[]):
            assert child not in parents;parents[child]=i
    world={}
    for i,node in enumerate(nodes):
        assert not any(k in node for k in ('matrix','scale'))
    def visit(i):
        if i not in world:
            n=nodes[i];local=np.eye(4)
            local[:3,:3]=rotation(n.get('rotation',[0,0,0,1]))
            if edit and n.get('name')==edit:
                angle=np.pi/4
                local[:3,:3]=local[:3,:3]@rotation([np.sin(angle/2),0,0,np.cos(angle/2)])
            local[:3,3]=n.get('translation',[0,0,0])
            world[i]=visit(parents[i])@local if i in parents else local
        return world[i]
    assert len(skin['joints'])==len(inverse)
    if edit:assert sum(n.get('name')==edit for n in nodes)==1
    return np.array([visit(i) for i in skin['joints']])@inverse


def deform(doc,data,primitive,mats,blend=None):
    attr=primitive['attributes']
    p=read(doc,data,attr['POSITION']).astype(np.float64)
    n=read(doc,data,attr['NORMAL']).astype(np.float64)
    if blend is not None:
        for strength,target in zip(blend,primitive['targets'],strict=True):
            if not strength:continue
            for k,array in [('POSITION',p),('NORMAL',n)]:
                i=target[k]
                if 'bufferView' in doc['accessors'][i]:array+=strength*read(doc,data,i).astype(np.float64)
    joints=read(doc,data,attr['JOINTS_0'])
    weights=read(doc,data,attr['WEIGHTS_0']).astype(np.float64)
    assert np.allclose(weights.sum(axis=1),1,rtol=0,atol=1e-6)
    assert (weights>=0).all() and (joints<len(mats)).all()
    transformed=mats[joints]
    current=(transformed[:,:,:3,:3]@p[:,None,:,None]).squeeze(-1)+transformed[:,:,:3,3]
    normal=(transformed[:,:,:3,:3]@n[:,None,:,None]).squeeze(-1)
    current=(current*weights[:,:,None]).sum(axis=1)
    normal=(normal*weights[:,:,None]).sum(axis=1)
    normal/=np.linalg.norm(normal,axis=1)[:,None]
    idx=read(doc,data,primitive['indices']).ravel()
    return current[idx],normal[idx]


def verify(static_path,original_path,textured_path,edit='Left elbow'):
    s,sd=load(static_path);a,ad=load(original_path);b,bd=load(textured_path)
    assert a['nodes']==b['nodes']
    assert len(a['skins'][0]['joints'])==37
    matrices=[bone_matrices(a,ad),bone_matrices(b,bd)]
    edited=[bone_matrices(a,ad,edit),bone_matrices(b,bd,edit)]
    values={'triangles':0,'static_position_max_m':0.,'static_normal_max':0.,'textured_pose_position_max_m':0.,'textured_pose_normal_max':0.,'edited_position_max_m':0.,'edited_normal_max':0.,'edited_moved_corners':0}
    for sp,ap,bp in zip(s['meshes'][0]['primitives'],a['meshes'][0]['primitives'],b['meshes'][0]['primitives'],strict=True):
        ai=read(a,ad,ap['indices']).ravel();bi=read(b,bd,bp['indices']).ravel()
        si=read(s,sd,sp['indices']).ravel()
        # Confirm exact topology correspondence even though skin seam vertices
        # are duplicated. The ordinary posed export uses original corner order.
        assert len(ai)==len(bi)==len(si)
        assert np.array_equal(read(a,ad,ap['attributes']['TEXCOORD_0'])[ai],
                              read(b,bd,bp['attributes'].get('TEXCOORD_1',bp['attributes']['TEXCOORD_0']))[bi])
        pa,na=deform(a,ad,ap,matrices[0]);pb,nb=deform(b,bd,bp,matrices[1])
        pea,nea=deform(a,ad,ap,edited[0]);peb,neb=deform(b,bd,bp,edited[1])
        ps=read(s,sd,sp['attributes']['POSITION'])[si]
        ns=read(s,sd,sp['attributes']['NORMAL'])[si]
        values['triangles']+=len(si)//3
        for key,x,y in [('static_position_max_m',pa,ps),('static_normal_max',na,ns),('textured_pose_position_max_m',pa,pb),('textured_pose_normal_max',na,nb),('edited_position_max_m',pea,peb),('edited_normal_max',nea,neb)]:
            values[key]=max(values[key],float(np.abs(x-y).max()))
        values['edited_moved_corners']+=int((np.linalg.norm(pea-pa,axis=1)>.002).sum())
    assert values['static_position_max_m']<2e-5 and values['static_normal_max']<2e-5,values
    assert all(values[k]<1e-10 for k in ('textured_pose_position_max_m','textured_pose_normal_max','edited_position_max_m','edited_normal_max')),values
    assert values['edited_moved_corners']>100,values
    return values


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('static','original','textured'):parser.add_argument(name)
    parser.add_argument('--edit',default='Left elbow')
    args=parser.parse_args();print(json.dumps(verify(args.static,args.original,args.textured,args.edit)))
