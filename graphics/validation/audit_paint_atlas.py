"""Independent 2D strict-interior overlap audit of actual exported paint UVs."""
import argparse
import itertools
import json
from collections import defaultdict
from pathlib import Path

import numpy as np
from compare_added_toenails import accessor, load


def cross(a,b,c):
    return (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])


def intersection_area(a,b):
    # Clip convex polygon A against the oriented half-planes of B.
    polygon=list(a)
    for k in range(3):
        if not polygon:return 0.0
        x,y=b[k],b[(k+1)%3];new=[];last=polygon[-1];dl=cross(x,y,last)
        for point in polygon:
            d=cross(x,y,point)
            if (d>=0)!=(dl>=0):
                t=dl/(dl-d);new.append((last[0]+t*(point[0]-last[0]),last[1]+t*(point[1]-last[1])))
            if d>=0:new.append(point)
            last,dl=point,d
        polygon=new
    if len(polygon)<3:return 0.0
    # Translation to the first point avoids cancellation in tiny triangles.
    return .5*abs(sum(cross(polygon[0],polygon[i],polygon[i+1]) for i in range(1,len(polygon)-1)))


def audit(path):
    doc,data=load(path)
    generator=doc['asset']['generator']
    if generator=='Formwright experimental paint cage atlas':
        primitive,=doc['meshes'][0]['primitives']
    elif generator in ('Formwright experimental character skin atlas','Formwright experimental rigged character skin atlas','Formwright experimental expression character skin atlas'):
        primitive=doc['meshes'][0]['primitives'][0]
    else:raise ValueError('not an original experimental paint atlas')
    _,raw=accessor(doc,data,primitive['attributes']['TEXCOORD_0']);uv=np.frombuffer(raw,dtype='<f4').astype(np.float64).reshape(-1,2)
    _,raw=accessor(doc,data,primitive['indices']);indices=np.frombuffer(raw,dtype='<u4').reshape(-1,3);tri=uv[indices]
    assert np.isfinite(uv).all() and uv.min()>=0 and uv.max()<=1
    d=tri[:,1]-tri[:,0];e=tri[:,2]-tri[:,0];areas=.5*(d[:,0]*e[:,1]-d[:,1]*e[:,0]);assert (areas>0).all(), 'degenerate or flipped UV'
    low=tri.min(axis=1);high=tri.max(axis=1);grid=defaultdict(list)
    for i,(a,b) in enumerate(zip(np.floor(low*128).astype(int),np.floor(high*128).astype(int))):
        for key in itertools.product(range(a[0],b[0]+1),range(a[1],b[1]+1)):grid[key].append(i)
    candidates={pair for bucket in grid.values() for pair in itertools.combinations(bucket,2)}
    triangles=tri.tolist();hits=[];maximum=0.
    for i,j in candidates:
        if high[i,0]<=low[j,0] or high[j,0]<=low[i,0] or high[i,1]<=low[j,1] or high[j,1]<=low[i,1]:continue
        overlap=intersection_area(triangles[i],triangles[j]);maximum=max(maximum,overlap)
        if overlap>1e-12:hits.append((i,j,overlap))
    # Recover chart components from actual seam-split index adjacency; no
    # dependence on the generator's chart IDs or packing metadata.
    parent=list(range(len(indices)))
    def root(i):
        while parent[i]!=i:
            parent[i]=parent[parent[i]];i=parent[i]
        return i
    # Existing source UV seam vertices can share the same new UV point.
    # Join exact coincident UV indices for chart-component accounting only.
    _,uv_ids=np.unique(uv,axis=0,return_inverse=True)
    edges={}
    for face,row in enumerate(uv_ids[indices]):
        for j in range(3):
            edge=tuple(sorted((int(row[j]),int(row[(j+1)%3]))))
            if edge in edges:
                a,b=root(face),root(edges[edge]);parent[a]=b
            else:edges[edge]=face
    components=defaultdict(list)
    for i in range(len(indices)):components[root(i)].append(i)
    boxes=[(low[ids].min(axis=0),high[ids].max(axis=0)) for ids in components.values()]
    border=min(float(uv.min()),float(1.-uv.max()))*2048
    gap=min((max(float(np.max(a-d)),float(np.max(c-b)))*2048 for (a,b),(c,d) in itertools.combinations(boxes,2)),default=2048.)
    return {'file':Path(path).name,'triangles':len(indices),'charts':len(components),'summed_area':float(areas.sum()),'minimum_triangle_area_texels':float(areas.min()*2048**2),'border_texels':border,'minimum_chart_bbox_gap_texels':gap,'candidate_pairs':len(candidates),'strict_overlap_pairs':len(hits),'maximum_overlap_area':maximum,'examples':hits[:10]}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('cage',type=Path);args=parser.parse_args();result=audit(args.cage);print(json.dumps(result));assert not result['strict_overlap_pairs']
