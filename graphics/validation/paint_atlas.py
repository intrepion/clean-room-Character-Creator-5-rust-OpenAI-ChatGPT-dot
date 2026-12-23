"""Experimental deterministic planar UV paint atlas for original rest cages.

Offline developer tool only. Existing semantic UVs, positions and morph data
are preserved, and no shipping editor state or renderer is changed.
"""
from collections import defaultdict, deque
from pathlib import Path
import argparse,copy,itertools,json,math,struct
import numpy as np
from PIL import Image,ImageDraw
from compare_added_toenails import accessor, load

EPS=1e-10

def overlap(a,b):
    # Separating-axis test for strict interior intersection of convex triangles.
    for t in (a,b):
        for i in range(3):
            dx=t[(i+1)%3][0]-t[i][0];dy=t[(i+1)%3][1]-t[i][1]
            al=[-dy*x+dx*y for x,y in a];bl=[-dy*x+dx*y for x,y in b]
            if min(max(al),max(bl))-max(min(al),min(bl))<=EPS*math.hypot(dx,dy):return False
    return True

def chart_mesh(p, idx):
    triangles = p[idx]
    normals = np.cross(triangles[:,1]-triangles[:,0], triangles[:,2]-triangles[:,0])
    length = np.linalg.norm(normals, axis=1)
    if not np.all(length > 0):
        raise ValueError('degenerate reference geometry')
    normal = normals / length[:,None]
    axis = np.argmax(abs(normals), axis=1)
    direction = axis*2 + (normals[np.arange(len(idx)),axis] > 0)
    # Weld only for adjacency; keep source triangle and vertex order.
    _, weld = np.unique(np.rint(p/1e-6).astype(np.int64), axis=0, return_inverse=True)
    edges = defaultdict(list)
    for t,row in enumerate(weld[idx]):
        for i in range(3):
            edges[tuple(sorted((int(row[i]),int(row[(i+1)%3]))))].append(t)
    adjacent = [[] for _ in idx]
    for items in edges.values():
        for a,b in itertools.combinations(items,2):
            adjacent[a].append(b)
            adjacent[b].append(a)
    chart = np.full(len(idx), -1, dtype=np.int32)
    uv = np.empty((len(idx),3,2), dtype=np.float64)
    charts = []
    # Seed large faces first. Admit connected faces whose projection keeps
    # at least half their area (within 60° of the chart's normal), subject
    # to strict non-overlap. This avoids needless axis-boundary islands.
    projections = []
    for d in range(6):
        a = d//2
        x,y = (a+1)%3,(a+2)%3
        projected = triangles[:,:,[x,y] if d%2 else [y,x]]
        eligible = normal[:,a]*(1 if d%2 else -1) >= .5
        projections.append((projected,eligible))
    cell = .035
    for seed in sorted(range(len(idx)), key=lambda i: (-length[i],i)):
        if chart[seed]>=0:
            continue
        projected,eligible = projections[int(direction[seed])]
        queue,seen = deque([seed]),{seed}
        active,grid,cache = [],defaultdict(list),{}
        ci=len(charts)
        while queue:
            t=queue.popleft()
            if chart[t]>=0 or not eligible[t]:
                continue
            coordinates=projected[t].tolist()
            low=np.floor(projected[t].min(axis=0)/cell).astype(int)
            high=np.floor(projected[t].max(axis=0)/cell).astype(int)
            keys=list(itertools.product(range(low[0],high[0]+1),range(low[1],high[1]+1)))
            nearby={b for key in keys for b in grid.get(key,())}
            if any(overlap(coordinates,cache[b]) for b in nearby):
                continue
            chart[t]=ci;active.append(t);uv[t]=projected[t];cache[t]=coordinates
            for key in keys:
                grid[key].append(t)
            for b in sorted(adjacent[t]):
                if b not in seen and chart[b]<0:
                    seen.add(b);queue.append(b)
        charts.append(np.array(active))
    assert (chart>=0).all()
    return uv,charts


def pack(uv,charts,px=2048,padding=4):
    rect=[]
    for i,ids in enumerate(charts):
        lo=uv[ids].min(axis=(0,1));hi=uv[ids].max(axis=(0,1));size=hi-lo
        rect.append((i,lo,size))
    # MaxRects, short-side fit. All placements retain a fixed pixel gutter.
    ordered=sorted(rect,key=lambda r:(-r[2][0]*r[2][1],-max(r[2]),r[0]))
    def place(scale):
        free=[(0,0,px,px)];layout={}
        for i,minimum,size in ordered:
            orig=np.ceil(size*scale).astype(int)+2*padding
            options=[]
            for fx,fy,fw,fh in free:
                for rotated in (False,True):
                    w,h=orig[::-1] if rotated else orig
                    if w<=fw and h<=fh:options.append((min(fw-w,fh-h),max(fw-w,fh-h),fy,fx,rotated,int(w),int(h)))
            if not options:return None
            _,_,y,x,rotated,w,h=min(options)
            layout[i]=(x+padding,y+padding,minimum,size,rotated)
            next_free=[]
            for a,b,c,d in free:
                if x>=a+c or x+w<=a or y>=b+d or y+h<=b:next_free.append((a,b,c,d));continue
                if x>a:next_free.append((a,b,x-a,d))
                if x+w<a+c:next_free.append((x+w,b,a+c-x-w,d))
                if y>b:next_free.append((a,b,c,y-b))
                if y+h<b+d:next_free.append((a,y+h,c,b+d-y-h))
            unique=sorted(set(next_free))
            free=[r for r in unique if not any(r!=s and r[0]>=s[0] and r[1]>=s[1] and r[0]+r[2]<=s[0]+s[2] and r[1]+r[3]<=s[1]+s[3] for s in unique)]
        return layout
    lo,hi=0.,px/max(max(r[2]) for r in rect)
    assert place(lo) is not None
    for _ in range(26):
        mid=(lo+hi)*.5
        if place(mid) is None:hi=mid
        else:lo=mid
    layout=place(lo);out=np.empty_like(uv)
    for i,ids in enumerate(charts):
        x,y,minimum,size,rotated=layout[i];local=uv[ids]-minimum
        if rotated:local=np.stack([size[1]-local[...,1],local[...,0]],axis=-1)
        out[ids]=(local*lo+[x,y])/px
    return out,lo

def read_cage(path, *, reference=False):
    doc,data=load(path)
    generator=doc['asset']['generator']
    allowed=('Formwright original standing body pilot',) if reference else ('Formwright original standing body pilot','Formwright editable shape cage','Formwright original tinted body cage')
    if generator not in allowed or doc.get('skins'):
        raise ValueError('expected an original unposed body cage')
    mesh,=doc['meshes'];primitive,=mesh['primitives']
    expected={'POSITION','NORMAL','TEXCOORD_0'}
    if generator=='Formwright original tinted body cage':expected.add('COLOR_0')
    if set(primitive['attributes'])!=expected:
        raise ValueError('unexpected rest cage attributes')
    def read(index,shape,dtype,component,kind):
        meta,raw=accessor(doc,data,index)
        if (meta['componentType'],meta['type'])!=(component,kind):raise ValueError('unexpected accessor layout')
        array=np.frombuffer(raw,dtype=dtype).reshape(-1,shape)
        if len(array)!=meta['count']:raise ValueError('accessor length mismatch')
        return array
    position=read(primitive['attributes']['POSITION'],3,'<f4',5126,'VEC3')
    uv=read(primitive['attributes']['TEXCOORD_0'],2,'<f4',5126,'VEC2')
    indices=read(primitive['indices'],1,'<u4',5125,'SCALAR').reshape(-1,3)
    if not (np.isfinite(position).all() and np.isfinite(uv).all() and indices.min()>=0 and indices.max()<len(position)):
        raise ValueError('invalid cage topology or coordinates')
    return doc,data,position,uv,indices


def make_atlas(reference):
    _,_,p,old,idx=read_cage(reference,reference=True)
    uv,charts=chart_mesh(p,idx);packed,scale=pack(uv,charts)
    packed=packed.astype('<f4')
    def area(a):
        return .5*((a[:,1,0]-a[:,0,0])*(a[:,2,1]-a[:,0,1])-(a[:,1,1]-a[:,0,1])*(a[:,2,0]-a[:,0,0]))
    ar=area(packed.astype(np.float64));orig=area(old[idx].astype(np.float64))
    if not (np.min(ar)>0 and np.min(packed)>=0 and np.max(packed)<=1):
        raise ValueError('packed atlas has invalid or degenerate UV triangles')
    chart_id=np.empty(len(idx),dtype=np.int32)
    for i,ids in enumerate(charts):chart_id[ids]=i
    mapping={};source=[];coords=[];new_indices=[]
    for row,c,tri in zip(idx,chart_id,packed):
        for v,uv in zip(row,tri):
            key=int(v),int(c)
            if key not in mapping:
                mapping[key]=len(source);source.append(int(v));coords.append(uv)
            else: assert np.array_equal(coords[mapping[key]],uv)
            new_indices.append(mapping[key])
    if set(source)!=set(range(len(p))):raise ValueError('atlas lost a source vertex')
    metrics={'triangles':len(idx),'vertices':len(p),'charts':len(charts),'singleton_charts':sum(len(x)==1 for x in charts),'max_chart_triangles':max(map(len,charts)),'chart_vertex_count':len(source),'old_degenerate':int(np.count_nonzero(abs(orig)<=5e-13)),'old_summed_area':float(abs(orig).sum()),'new_degenerate':int(np.count_nonzero(ar<=5e-13)),'new_summed_area':float(ar.sum()),'pixels_per_meter':scale}
    return idx,old,np.asarray(source),np.asarray(coords,dtype='<f4'),np.asarray(new_indices,dtype='<u4'),packed,chart_id,metrics


def export(reference,input_path,output_path):
    idx,old,source,coords,new_indices,packed,chart_id,metrics=make_atlas(reference)
    doc,data,p,uv,old_idx=read_cage(input_path)
    if not (np.array_equal(old_idx,idx) and np.array_equal(old,uv) and len(p)==metrics['vertices']):
        raise ValueError('input cage topology or semantic UVs differ from neutral reference')
    # GLB accessor layout is rebuilt with exact per-vertex source tuples.
    # The original UV channel is retained as TEXCOORD_1; all shape target
    # deltas are duplicated with the same stable map and target order.
    new=copy.deepcopy(doc);new['asset']['generator']='Formwright experimental paint cage atlas';new['accessors']=[];new['bufferViews']=[];binary=bytearray()
    primitive=new['meshes'][0]['primitives'][0];original=doc['meshes'][0]['primitives'][0]
    def add(array,meta,target):
        binary.extend(bytes((-len(binary))%4));start=len(binary);raw=array.tobytes();binary.extend(raw)
        index=len(new['accessors']);view=len(new['bufferViews']);new['bufferViews'].append({'buffer':0,'byteOffset':start,'byteLength':len(raw),'target':target})
        item={k:v for k,v in meta.items() if k not in ('bufferView','byteOffset','min','max')};item['count']=len(array);item['bufferView']=view
        if 'min' in meta:item['min']=array.min(axis=0).tolist()
        if 'max' in meta:item['max']=array.max(axis=0).tolist()
        new['accessors'].append(item);return index
    def duplicate(index):
        meta,raw=accessor(doc,data,index)
        if meta['componentType']==5126 and meta['type'] in ('VEC2','VEC3'):
            array=np.frombuffer(raw,dtype='<f4').reshape(-1,{'VEC2':2,'VEC3':3}[meta['type']])
        elif meta['componentType']==5121 and meta['type']=='VEC4' and meta.get('normalized') is True:
            array=np.frombuffer(raw,dtype='u1').reshape(-1,4)
        else:
            raise ValueError('unexpected vertex attribute or target')
        if len(array)!=len(p):raise ValueError('invalid vertex accessor count')
        return add(array[source],meta,34962)
    primitive['attributes']={'POSITION':duplicate(original['attributes']['POSITION']),'NORMAL':duplicate(original['attributes']['NORMAL']),'TEXCOORD_0':add(coords,{'componentType':5126,'type':'VEC2'},34962),'TEXCOORD_1':duplicate(original['attributes']['TEXCOORD_0'])}
    if 'COLOR_0' in original['attributes']:
        primitive['attributes']['COLOR_0']=duplicate(original['attributes']['COLOR_0'])
    primitive['indices']=add(new_indices,{'componentType':5125,'type':'SCALAR'},34963)
    if original.get('targets'):primitive['targets']=[{attr:duplicate(index) for attr,index in target.items()} for target in original['targets']]
    new['buffers']=[{'byteLength':len(binary)}]
    payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4)
    binary.extend(bytes((-len(binary))%4));length=12+8+len(payload)+8+len(binary)
    result=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    with Path(output_path).open('xb') as file:file.write(result)
    return metrics,packed,chart_id


def preview(path,packed,chart_id):
    im=Image.new('RGB',(1024,1024),(24,29,38));draw=ImageDraw.Draw(im)
    for i in sorted(set(chart_id.tolist())):
        color=(55+(i*73)%170,55+(i*93)%170,55+(i*37)%170)
        for t in packed[chart_id==i]:draw.polygon([tuple(v*1024) for v in t],fill=color)
    with Path(path).open('xb') as file:im.save(file,format='PNG')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('neutral_reference',type=Path);parser.add_argument('input_cage',type=Path);parser.add_argument('output_glb',type=Path);parser.add_argument('--preview',type=Path)
    args=parser.parse_args()
    metrics,packed,chart_id=export(args.neutral_reference,args.input_cage,args.output_glb)
    if args.preview:preview(args.preview,packed,chart_id)
    print(json.dumps(metrics))
