"""Report strict interior triangle crossings in original unposed rest cages.

This is a bounded diagnostic, not a manifold/collision proof: coplanar
overlap, touching edges/vertices, crossings involving a shared welded
vertex and near-boundary intersections are deliberately excluded.
"""
import argparse
import itertools
import json
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np

from compare_added_toenails import accessor, load


def strict_crossings(positions, indices, cell=0.035):
    """Return sorted triangle-index pairs with a strict edge/interior hit."""
    pos=np.asarray(positions,dtype=np.float64)
    idx=np.asarray(indices,dtype=np.int64)
    assert pos.ndim==2 and pos.shape[1]==3 and np.isfinite(pos).all()
    assert idx.ndim==2 and idx.shape[1]==3 and idx.size and idx.min()>=0 and idx.max()<len(pos)
    assert np.isfinite(cell) and cell>0
    triangles=pos[idx]
    # Join close atlas seam duplicates only for adjacency exclusion.
    _,weld=np.unique(np.rint(pos/1e-6).astype(np.int64),axis=0,return_inverse=True)
    welded=weld[idx]
    lo,hi=triangles.min(axis=1),triangles.max(axis=1)
    grid=defaultdict(list)
    for i,(a,b) in enumerate(zip(np.floor(lo/cell).astype(int),np.floor(hi/cell).astype(int))):
        for key in itertools.product(*(range(x,y+1) for x,y in zip(a,b))):
            grid[key].append(i)
    candidates=set()
    for bucket in grid.values():
        for i,j in itertools.combinations(bucket,2):
            candidates.add((i,j))
    if not candidates:
        return []
    pairs=np.array(sorted(candidates))
    a,b=pairs.T
    overlap=np.all((lo[a]<=hi[b]+1e-8)&(lo[b]<=hi[a]+1e-8),axis=1)
    adjacent=np.any(welded[a,:,None]==welded[b,None,:],axis=(1,2))
    pairs=pairs[overlap & ~adjacent]

    def edge_hits(src,dst):
        # Vectorized Möller–Trumbore test along each source edge.
        e1,e2=dst[:,1]-dst[:,0],dst[:,2]-dst[:,0]
        hits=np.zeros(len(src),dtype=bool)
        for k in range(3):
            d=src[:,(k+1)%3]-src[:,k]
            h=np.cross(d,e2)
            det=np.einsum('ij,ij->i',e1,h)
            valid=np.abs(det)>1e-15
            inv=np.divide(1.,det,out=np.zeros_like(det),where=valid)
            s=src[:,k]-dst[:,0]
            u=inv*np.einsum('ij,ij->i',s,h)
            q=np.cross(s,e1)
            v=inv*np.einsum('ij,ij->i',d,q)
            t=inv*np.einsum('ij,ij->i',e2,q)
            eps=1e-6
            hits |= valid & (u>eps) & (v>eps) & (u+v<1-eps) & (t>eps) & (t<1-eps)
        return hits

    crossings=[]
    for start in range(0,len(pairs),8192):
        batch=pairs[start:start+8192]
        a,b=triangles[batch[:,0]],triangles[batch[:,1]]
        hits=edge_hits(a,b)|edge_hits(b,a)
        crossings.extend(map(tuple,batch[hits].tolist()))
    return crossings


def read_cage(path):
    doc,data=load(path)
    assert doc['asset']['generator']=='Formwright original standing body pilot'
    assert not doc.get('skins') and len(doc['meshes'])==1
    primitive,=doc['meshes'][0]['primitives']
    meta,position=accessor(doc,data,primitive['attributes']['POSITION'])
    assert meta['componentType']==5126 and meta['type']=='VEC3'
    im,raw=accessor(doc,data,primitive['indices'])
    assert im['type']=='SCALAR'
    return np.frombuffer(position,dtype='<f4').reshape(-1,3),np.frombuffer(raw,dtype={5123:'<u2',5125:'<u4'}[im['componentType']]).reshape(-1,3)


def report(path):
    pos,idx=read_cage(path)
    pairs=strict_crossings(pos,idx)
    centers=pos[idx].mean(axis=1)
    # Normalized vertical bands describe locations, not exact anatomy.
    top=float(pos[:,1].max())
    bands=Counter()
    examples=[]
    for a,b in pairs:
        y=float((centers[a,1]+centers[b,1])*0.5/top)
        bands[f'{int(y*10)/10:.1f}–{(int(y*10)+1)/10:.1f}']+=1
        if len(examples)<12:
            examples.append({'triangles':[a,b],'mean_center_m':((centers[a]+centers[b])*0.5).tolist()})
    return {'file':str(path),'vertices':len(pos),'triangles':len(idx),
            'strict_crossing_pairs':len(pairs),'normalized_height_bands':dict(sorted(bands.items())),
            'examples':examples}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('cages',type=Path,nargs='+')
    args=parser.parse_args()
    print(json.dumps([report(p) for p in args.cages],indent=2))
