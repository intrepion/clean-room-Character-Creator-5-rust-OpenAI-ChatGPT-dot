"""Experimental transfer of rest-cage painting coordinates to a cut skin mesh.

This tool targets the original exported static character and its corresponding
unposed painted cage, including the bind mesh of a rigged character.
It never modifies the normal editor exports.
"""
from collections import defaultdict
import itertools

import numpy as np


def transfer_triangles(source_pos, source_uv, source_idx, scene_pos, scene_uv, scene_idx):
    """Locate each cut triangle inside one original cage triangle.

    Use a bounded spatial index, and verify all three corners in both physical
    and semantic UV space. Never use nearest-vertex extrapolation.
    """
    if not (np.isfinite(source_pos).all() and np.isfinite(source_uv).all()
            and np.isfinite(scene_pos).all() and np.isfinite(scene_uv).all()):
        raise ValueError('nonfinite surface input')
    if not len(source_idx) or not len(scene_idx):
        raise ValueError('empty surface')
    p = source_pos.astype(np.float64)[source_idx]
    uv = source_uv.astype(np.float64)[source_idx]
    q = scene_pos.astype(np.float64)[scene_idx]
    quv = scene_uv.astype(np.float64)[scene_idx]
    cell = .025
    tolerance = 3e-7
    low = np.floor((p.min(axis=1)-tolerance)/cell).astype(int)
    high = np.floor((p.max(axis=1)+tolerance)/cell).astype(int)
    grid = defaultdict(list)
    for i,(lo,hi) in enumerate(zip(low,high,strict=True)):
        for key in itertools.product(*(range(a,b+1) for a,b in zip(lo,hi,strict=True))):
            grid[key].append(i)
    ab=p[:,1]-p[:,0];ac=p[:,2]-p[:,0]
    cross=np.cross(ab,ac)
    axis=np.argmax(np.abs(cross),axis=1)
    a1=(axis+1)%3;a2=(axis+2)%3
    rows=np.arange(len(p))
    det=cross[rows,axis]
    if np.any(det==0):raise ValueError('degenerate source surface')
    result=np.empty(len(q),dtype=int);weights=np.empty((len(q),3,3))
    misses=[]
    for i,(corners,sem) in enumerate(zip(q,quv,strict=True)):
        key=tuple(np.floor(corners.mean(axis=0)/cell).astype(int))
        c=np.asarray(grid.get(key,[]),dtype=int)
        if not len(c):
            misses.append(i);continue
        delta=corners[None,:,:]-p[c,0,None,:]
        row=np.arange(len(c))
        dx=delta[row,:,a1[c]];dy=delta[row,:,a2[c]]
        b=(dx*ac[c,a2[c],None]-dy*ac[c,a1[c],None])/det[c,None]
        t=(ab[c,a1[c],None]*dy-ab[c,a2[c],None]*dx)/det[c,None]
        w=np.stack([1-b-t,b,t],axis=-1)
        reconstructed=w@p[c]
        physical=np.max(np.abs(reconstructed-corners),axis=(1,2))
        semantic=np.max(np.abs(w@uv[c]-sem),axis=(1,2))
        valid=(physical<=tolerance)&(semantic<=2e-5)&(w.min(axis=(1,2))>=-0.0005)&(w.max(axis=(1,2))<=1.0005)
        direction=np.cross(corners[1]-corners[0],corners[2]-corners[0])
        valid &= cross[c]@direction>0
        choices=np.flatnonzero(valid)
        if not len(choices):
            misses.append(i);continue
        # Prefer the containing face over its near-coplanar neighbor.
        # The tiny clamped opening triangles make this ordering essential.
        violation=np.maximum(-w,0).sum(axis=(1,2))
        best=min(choices,key=lambda j:(violation[j],physical[j]+semantic[j]*.01,int(c[j])))
        result[i]=c[best];weights[i]=w[best]
    if misses:raise ValueError(f'{len(misses)} cut triangles do not match cage: {misses[:10]}')
    return result,weights


def transfer_coordinates(scene_idx, source_triangles, barycentric, paint_idx, paint_uv):
    # Components are connected by shared paint vertices; seams have separate
    # indices in the paint cage even when the physical vertices coincide.
    parent=list(range(len(paint_uv)))
    def root(i):
        while parent[i]!=i:
            parent[i]=parent[parent[i]]
            i=parent[i]
        return i
    for a,b,c in paint_idx:
        a=root(a);parent[root(b)]=a;parent[root(c)]=a
    chart=np.array([root(row[0]) for row in paint_idx])
    bounded=np.clip(barycentric,0,1)
    bounded/=bounded.sum(axis=2,keepdims=True)
    coords=bounded@paint_uv[paint_idx[source_triangles]].astype(np.float64)
    new_indices=[];new_uv=[];source=[];mapping={}
    for ids,region,triangle in zip(scene_idx,chart[source_triangles],coords,strict=True):
        for i,uv in zip(ids,triangle,strict=True):
            key=int(i),int(region)
            if key not in mapping:
                mapping[key]=len(source);source.append(i);new_uv.append(uv)
            elif np.max(np.abs(new_uv[mapping[key]]-uv))>1e-5:
                raise ValueError(f'inconsistent UVs within one chart: {key}, {uv}, {new_uv[mapping[key]]}, {np.max(np.abs(new_uv[mapping[key]]-uv))}')
            new_indices.append(mapping[key])
    uv=np.asarray(new_uv,dtype='<f4');indices=np.asarray(new_indices,dtype='<u4')
    tri=uv[indices.reshape(-1,3)].astype(np.float64)
    a=tri[:,1]-tri[:,0];b=tri[:,2]-tri[:,0]
    if not (np.isfinite(uv).all() and uv.min()>=0 and uv.max()<=1 and (a[:,0]*b[:,1]-a[:,1]*b[:,0]>0).all()):
        raise ValueError('transfer produced invalid or reversed paint coordinates')
    return np.asarray(source),uv,indices


def read_primitive(doc,data,primitive,attr):
    from compare_paint_cage import read
    return read(doc,data,primitive['attributes'][attr] if attr!='indices' else primitive['indices'])


def transfer(tinted_path,paint_path,scene_path,output_path):
    import copy,json,struct
    from pathlib import Path
    from compare_added_toenails import accessor,load
    from compare_paint_cage import compare
    compare(tinted_path,paint_path)
    tinted,tdata=load(tinted_path);paint,pdata=load(paint_path);scene,sdata=load(scene_path)
    from expression_targets import check_expression,is_expression
    expression=scene['asset']['generator']=='Formwright original expression rig'
    rigged=scene['asset']['generator'] in ('Formwright original skeleton','Formwright original expression rig')
    if (scene['asset']['generator'] not in ('Formwright connected digit pilot','Formwright original skeleton','Formwright original expression rig')
            or bool(scene.get('skins'))!=rigged or (rigged and len(scene['skins'])!=1)
            or scene.get('textures') or len(scene['meshes'])!=1):
        raise ValueError('expected original static or rigged character')
    t,=tinted['meshes'][0]['primitives'];p,=paint['meshes'][0]['primitives']
    if is_expression(scene)!=expression:raise ValueError('expression target layout does not match exporter')
    if expression:check_expression(scene)
    s=scene['meshes'][0]['primitives'][0]
    expected={'POSITION','NORMAL','TEXCOORD_0','COLOR_0'}
    if rigged:expected|={'JOINTS_0','WEIGHTS_0'}
    if set(s['attributes'])!=expected or scene['materials'][s['material']]!=tinted['materials'][t['material']]:
        raise ValueError('skin layout or palette mismatch')
    def geometry(doc,data,pr):
        return [read_primitive(doc,data,pr,a) for a in ('POSITION','TEXCOORD_0')]+[read_primitive(doc,data,pr,'indices').reshape(-1,3)]
    source_p,source_uv,source_idx=geometry(tinted,tdata,t)
    scene_p,scene_uv,scene_idx=geometry(scene,sdata,s)
    where,barycentric=transfer_triangles(source_p,source_uv,source_idx,scene_p,scene_uv,scene_idx)
    source,coords,indices=transfer_coordinates(scene_idx,where,barycentric,read_primitive(paint,pdata,p,'indices').reshape(-1,3),read_primitive(paint,pdata,p,'TEXCOORD_0'))
    # Compactly rebuild only referenced accessors; all the other material
    # primitives keep their original bytes and metadata.
    new=copy.deepcopy(scene)
    new['asset']['generator']='Formwright experimental expression character skin atlas' if expression else ('Formwright experimental rigged character skin atlas' if rigged else 'Formwright experimental character skin atlas')
    new['accessors']=[];new['bufferViews']=[];binary=bytearray()
    def add(raw,meta,target):
        binary.extend(bytes((-len(binary))%4));start=len(binary);binary.extend(raw)
        index=len(new['accessors']);view=len(new['bufferViews'])
        new['bufferViews'].append({'buffer':0,'byteOffset':start,'byteLength':len(raw)})
        if target is not None:new['bufferViews'][-1]['target']=target
        new['accessors'].append({**meta,'bufferView':view})
        return index
    def append_array(array,meta,target):
        original_meta=meta
        meta={k:v for k,v in meta.items() if k not in ('byteOffset','min','max','count')}
        meta['count']=len(array)
        if target==34962 and 'min' in original_meta:
            meta['min']=array.min(axis=0).tolist();meta['max']=array.max(axis=0).tolist()
        return add(array.tobytes(),meta,target)
    for orig,dst in zip(scene['meshes'][0]['primitives'],new['meshes'][0]['primitives'],strict=True):
        for attr,index in orig['attributes'].items():
            meta,raw=accessor(scene,sdata,index)
            if orig is s:
                attr_dest='TEXCOORD_1' if attr=='TEXCOORD_0' else attr
                dst['attributes'][attr_dest]=append_array(read_primitive(scene,sdata,s,attr)[source],meta,34962)
            else:dst['attributes'][attr]=add(raw,meta,34962)
        meta,raw=accessor(scene,sdata,orig['indices'])
        if orig is s:
            dst['attributes']['TEXCOORD_0']=append_array(coords,{'componentType':5126,'type':'VEC2'},34962)
            dst['indices']=append_array(indices,meta,34963)
        else:dst['indices']=add(raw,meta,34963)
        if expression:
            dst['targets']=[]
            for t in orig['targets']:
                target={}
                for key,index in t.items():
                    meta=scene['accessors'][index]
                    if 'bufferView' not in meta:
                        target[key]=len(new['accessors'])
                        new['accessors'].append({**meta,'count':len(source)} if orig is s else dict(meta))
                    elif orig is s:raise ValueError('skin expression delta must be implicit zero')
                    else:
                        m,raw=accessor(scene,sdata,index);target[key]=add(raw,m,34962)
                dst['targets'].append(target)
    if rigged:
        meta,raw=accessor(scene,sdata,scene['skins'][0]['inverseBindMatrices'])
        new['skins'][0]['inverseBindMatrices']=add(raw,meta,None)
    new['buffers']=[{'byteLength':len(binary)}]
    payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4)
    binary.extend(bytes((-len(binary))%4));length=28+len(payload)+len(binary)
    result=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    with Path(output_path).open('xb') as f:f.write(result)
    return {'triangles':len(scene_idx),'source_triangles':len(set(where)), 'original_vertices':len(scene_p),'paint_vertices':len(source),'glb_bytes':len(result)}


if __name__=='__main__':
    import argparse,json
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('tinted','paint','scene','output'):parser.add_argument(name)
    args=parser.parse_args()
    print(json.dumps(transfer(args.tinted,args.paint,args.scene,args.output)))
