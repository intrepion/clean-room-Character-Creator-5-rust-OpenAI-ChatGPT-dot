"""Bake original linear vertex skin pigment into an optional sRGB paint cage GLB.

Only original opt-in tinted paint cages are accepted. No renderer state or
normal editor exports change. The neutral-reference atlas uses a 2048 grid.
"""
import argparse
import copy
import io
import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image

from compare_added_toenails import accessor, load

SIZE = 2048
PADDING = 4


def linear_to_srgb(rgb):
    rgb = np.clip(rgb, 0., 1.)
    return np.where(rgb <= .0031308, 12.92*rgb, 1.055*rgb**(1/2.4)-.055)


def srgb_to_linear(rgb):
    rgb = np.clip(rgb, 0., 1.)
    return np.where(rgb <= .04045, rgb/12.92, ((rgb+.055)/1.055)**2.4)


def rasterize(uv, indices, linear, size=SIZE):
    image=np.zeros((size,size,3),dtype=np.float32)
    covered=np.zeros((size,size),dtype=bool)
    empty_triangles=0
    for ids in indices:
        t=uv[ids].astype(np.float64)*size
        lo=np.maximum(np.floor(t.min(axis=0)).astype(int),0)
        hi=np.minimum(np.ceil(t.max(axis=0)).astype(int),size-1)
        if np.any(hi<lo):
            empty_triangles+=1;continue
        x,y=np.meshgrid(np.arange(lo[0],hi[0]+1)+.5,np.arange(lo[1],hi[1]+1)+.5)
        d=t[1]-t[0];e=t[2]-t[0];det=d[0]*e[1]-d[1]*e[0]
        if det<=0:raise ValueError('paint UV triangle is degenerate or reversed')
        dx=x-t[0,0];dy=y-t[0,1]
        w1=(dx*e[1]-dy*e[0])/det;w2=(d[0]*dy-d[1]*dx)/det;w0=1.-w1-w2
        inside=(w0>=-1e-10)&(w1>=-1e-10)&(w2>=-1e-10)
        if not inside.any():empty_triangles+=1;continue
        patch=image[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
        mask=covered[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
        # Shared triangle edges interpolate the same pigment. Choose the
        # first triangle deterministically on inclusive raster boundaries.
        write=inside&~mask
        color=w0[...,None]*linear[ids[0]]+w1[...,None]*linear[ids[1]]+w2[...,None]*linear[ids[2]]
        patch[write]=color[write];mask[write]=True
    return image,covered,empty_triangles


def seed_vertex_footprints(image, covered, uv, linear):
    """Cover the four bilinear texels at very thin island tips.

    Keep all interior raster values. The chart gutter is wider than the
    one-texel footprint, so seeds do not enter another chart's interior.
    """
    size=covered.shape[0]
    anchors=np.clip(np.floor(uv.astype(np.float64)*size-.5).astype(int),0,size-2)
    seeded=0
    for (x,y),color in zip(anchors,linear,strict=True):
        for dy in (0,1):
            for dx in (0,1):
                if not covered[y+dy,x+dx]:
                    image[y+dy,x+dx]=color;covered[y+dy,x+dx]=True;seeded+=1
    return seeded


def complete_triangle_footprints(image, covered, uv, indices, linear):
    """Fill remaining bilinear footprints for arbitrary points on thin faces.

    A bilinear sample uses centers at distance at most sqrt(2) texels.
    Preserve every existing texel; interpolate missing ones at the closest
    point on the source triangle. The atlas's minimum gutter is eight texels.
    """
    size=covered.shape[0];new_texels=0
    for ids in indices:
        t=uv[ids].astype(np.float64)*size
        low=np.maximum(np.floor(t.min(axis=0)-1.5).astype(int),0)
        high=np.minimum(np.ceil(t.max(axis=0)+1.5).astype(int),size-1)
        region=covered[low[1]:high[1]+1,low[0]:high[0]+1]
        yy,xx=np.nonzero(~region)
        if not len(xx):continue
        q=np.column_stack([xx+low[0]+.5,yy+low[1]+.5])
        a=t[1]-t[0];b=t[2]-t[0];d=q-t[0];det=a[0]*b[1]-a[1]*b[0]
        w1=(d[:,0]*b[1]-d[:,1]*b[0])/det
        w2=(a[0]*d[:,1]-a[1]*d[:,0])/det
        weights=np.column_stack([1-w1-w2,w1,w2])
        inside=(weights>=0).all(axis=1)
        distance=np.where(inside,0.,np.inf)
        pigment=weights@linear[ids]
        for i,j in ((0,1),(1,2),(2,0)):
            edge=t[j]-t[i]
            fraction=np.clip((q-t[i])@edge/(edge@edge),0,1)
            nearest=t[i]+fraction[:,None]*edge
            candidate=((q-nearest)**2).sum(axis=1)
            update=candidate<distance
            distance[update]=candidate[update]
            pigment[update]=linear[ids[i]]+(linear[ids[j]]-linear[ids[i]])*fraction[update,None]
        take=distance<=2.+1e-8
        x=xx[take]+low[0];y=yy[take]+low[1]
        image[y,x]=pigment[take];covered[y,x]=True;new_texels+=int(take.sum())
    return new_texels


def dilate(image,covered,padding=PADDING):
    """Fill only unoccupied texels, preserving the original bake exactly."""
    h,w=covered.shape
    for _ in range(padding):
        prior=covered.copy()
        for dy,dx in [(-1,0),(0,-1),(0,1),(1,0),(-1,-1),(-1,1),(1,-1),(1,1)]:
            sy=slice(max(0,-dy),min(h,h-dy));sx=slice(max(0,-dx),min(w,w-dx))
            ty=slice(max(0,dy),min(h,h+dy));tx=slice(max(0,dx),min(w,w+dx))
            available=prior[sy,sx]&~covered[ty,tx]
            image[ty,tx][available]=image[sy,sx][available]
            covered[ty,tx][available]=True
    return image,covered


def read_tinted_paint(path):
    doc,data=load(path)
    if doc['asset']['generator']!='Formwright experimental paint cage atlas' or doc.get('skins') or doc.get('textures'):
        raise ValueError('expected an original unposed tinted paint cage with no existing texture')
    mesh,=doc['meshes'];primitive,=mesh['primitives'];material,=doc['materials']
    if primitive.get('targets') or 'COLOR_0' not in primitive['attributes']:
        raise ValueError('expected a static tinted paint cage, not morph targets')
    cm,c=accessor(doc,data,primitive['attributes']['COLOR_0']);um,u=accessor(doc,data,primitive['attributes']['TEXCOORD_0']);im,i=accessor(doc,data,primitive['indices'])
    if (cm['componentType'],cm['type'],cm.get('normalized'))!=(5121,'VEC4',True) or (um['componentType'],um['type'])!=(5126,'VEC2') or (im['componentType'],im['type'])!=(5125,'SCALAR'):
        raise ValueError('unexpected paint cage accessor layout')
    rgba=np.frombuffer(c,dtype='u1').reshape(-1,4);uv=np.frombuffer(u,dtype='<f4').reshape(-1,2);indices=np.frombuffer(i,dtype='<u4').reshape(-1,3)
    if len(rgba)!=len(uv) or (rgba[:,3]!=255).any():raise ValueError('expected opaque original skin pigment')
    factor=np.asarray(material['pbrMetallicRoughness']['baseColorFactor'],dtype=np.float64)
    if len(factor)!=4 or factor[3]!=1 or not np.all((factor>=0)&(factor<=1)):raise ValueError('invalid original skin base color')
    return doc,data,uv,indices,rgba[:,:3].astype(np.float64)/255.*factor[:3]


def bake(input_path,output_path,preview_path=None,complete_footprints=False):
    if Path(output_path).exists() or (preview_path and (Path(preview_path).exists() or Path(preview_path).resolve()==Path(output_path).resolve())):
        raise FileExistsError("output GLB or preview path already exists")
    doc,data,uv,idx,linear=read_tinted_paint(input_path)
    image,mask,empty=rasterize(uv,idx,linear)
    if empty:raise ValueError(f'{empty} UV triangles had no texel centers')
    original=int(mask.sum());seeded=seed_vertex_footprints(image,mask,uv,linear);image,mask=dilate(image,mask)
    triangle_seeded=complete_triangle_footprints(image,mask,uv,idx,linear) if complete_footprints else 0
    pixel=np.zeros((SIZE,SIZE,4),dtype=np.uint8)
    pixel[:,:,:3]=np.rint(linear_to_srgb(image)*255.).astype(np.uint8)
    pixel[:,:,3]=np.where(mask,255,0)
    buffer=io.BytesIO();Image.fromarray(pixel).save(buffer,format='PNG');png=buffer.getvalue()
    new=copy.deepcopy(doc);new['asset']['generator']='Formwright experimental baked skin paint cage';primitive=new['meshes'][0]['primitives'][0]
    color_accessor=primitive['attributes'].pop('COLOR_0')
    # Retain all existing binary views/accessors except the now-unused final
    # color accessor and its view. The paint exporter appends them last.
    color_view=new['accessors'][color_accessor]['bufferView']
    if color_accessor!=len(new['accessors'])-2 or color_view!=len(new['bufferViews'])-2:
        raise ValueError('unexpected tinted paint accessor ordering')
    # Remove COLOR_0 and rebuild referenced indices/views, preserving exact
    # binary bytes for the surviving vertex attributes and index buffer.
    old_indices=primitive['indices'];selected=[i for i in range(len(new['accessors'])) if i!=color_accessor];mapping={old:i for i,old in enumerate(selected)}
    binary=bytearray();views=[];accessors=[]
    for i in selected:
        meta,raw=accessor(doc,data,i);original_view=doc['bufferViews'][doc['accessors'][i]['bufferView']]
        binary.extend(bytes((-len(binary))%4));start=len(binary);binary.extend(raw)
        views.append({'buffer':0,'byteOffset':start,'byteLength':len(raw),'target':original_view['target']});accessors.append({**meta,'bufferView':len(views)-1})
    primitive['attributes']={k:mapping[v] for k,v in primitive['attributes'].items()};primitive['indices']=mapping[old_indices]
    binary.extend(bytes((-len(binary))%4));start=len(binary);binary.extend(png);views.append({'buffer':0,'byteOffset':start,'byteLength':len(png)})
    new['accessors']=accessors;new['bufferViews']=views;new['images']=[{'bufferView':len(views)-1,'mimeType':'image/png'}];new['samplers']=[{'magFilter':9729,'minFilter':9729,'wrapS':33071,'wrapT':33071}];new['textures']=[{'sampler':0,'source':0}]
    pbr=new['materials'][0]['pbrMetallicRoughness'];pbr['baseColorFactor']=[1.,1.,1.,1.];pbr['baseColorTexture']={'index':0,'texCoord':0}
    new['buffers']=[{'byteLength':len(binary)}];payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4);binary.extend(bytes((-len(binary))%4));length=28+len(payload)+len(binary)
    result=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    with Path(output_path).open('xb') as f:f.write(result)
    if preview_path:
        with Path(preview_path).open('xb') as f:f.write(png)
    return {'size':SIZE,'triangles':len(idx),'uncovered_triangles':empty,'painted_texels':original,'vertex_seed_texels':seeded,'padded_texels':int(mask.sum()),'triangle_seed_texels':triangle_seeded,'png_bytes':len(png),'glb_bytes':len(result)}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('tinted_paint_cage',type=Path);parser.add_argument('output_glb',type=Path);parser.add_argument('--preview',type=Path);parser.add_argument('--complete-footprints',action='store_true');args=parser.parse_args();print(json.dumps(bake(args.tinted_paint_cage,args.output_glb,args.preview,args.complete_footprints)))
