"""Embed an independently verified cage texture into a transferred skin atlas.

Only the skin primitive's pigment representation changes. The material and
all geometry of other character parts are preserved.
"""
import argparse
import copy
import io
import itertools
import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image
from compare_added_toenails import accessor,load
from compare_paint_cage import read
from verify_baked_skin import verify as verify_cage
from verify_character_atlas import verify as verify_atlas


def sample_skin(doc,data,primitive,png):
    image=np.asarray(Image.open(io.BytesIO(png)))
    if image.shape!=(2048,2048,4):raise ValueError('unexpected skin texture dimensions')
    rgb=image[:,:,:3].astype(np.float64)/255.
    linear=np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)
    uv=read(doc,data,primitive['attributes']['TEXCOORD_0']).astype(np.float64)
    idx=read(doc,data,primitive['indices']).reshape(-1,3)
    pigment=read(doc,data,primitive['attributes']['COLOR_0'])
    material=doc['materials'][primitive['material']]['pbrMetallicRoughness']
    if not (pigment[:,3]==255).all():raise ValueError('nonopaque skin pigment')
    expected=pigment[:,:3].astype(np.float64)/255.*np.asarray(material['baseColorFactor'][:3])
    maximum=0.;total=0
    def check(q,target):
        nonlocal maximum,total
        pos=q*2048-.5;origin=np.floor(pos).astype(int);fraction=pos-origin;x,y=origin.T
        if x.min()<0 or y.min()<0 or x.max()>=2047 or y.max()>=2047:raise ValueError('skin UV outside texture')
        actual=np.zeros_like(target)
        for dy,dx in itertools.product((0,1),repeat=2):
            factor=(fraction[:,0] if dx else 1-fraction[:,0])*(fraction[:,1] if dy else 1-fraction[:,1])
            if (image[y+dy,x+dx,3]!=255).any():raise ValueError('unpainted skin bilinear footprint')
            actual+=factor[:,None]*linear[y+dy,x+dx]
        maximum=max(maximum,float(abs(actual-target).max()));total+=len(q)
    check(uv,expected)
    for bary in ([1/3]*3,[.8,.1,.1],[.1,.8,.1],[.1,.1,.8]):
        w=np.asarray(bary)[None,:,None]
        check((uv[idx]*w).sum(axis=1),(expected[idx]*w).sum(axis=1))
    if maximum>=.02:raise ValueError(f'skin pigment error {maximum} exceeds .02')
    return {'samples':total,'max_linear_rgb_error':maximum}


def attach(original_path,atlas_path,cage_path,baked_path,output):
    verify_cage(cage_path,baked_path)
    verify_atlas(original_path,atlas_path,cage_path)
    atlas,data=load(atlas_path);cage,_=load(cage_path);baked,bdata=load(baked_path)
    skin=atlas['meshes'][0]['primitives'][0];material=skin['material']
    if atlas['materials'][material]!=cage['materials'][0]:
        raise ValueError('skin palette mismatch')
    if sum(p['material']==material for p in atlas['meshes'][0]['primitives'])!=1:
        raise ValueError('skin material shared by another primitive')
    image,=baked['images'];view=baked['bufferViews'][image['bufferView']]
    png=bdata[view['byteOffset']:view['byteOffset']+view['byteLength']]
    result=sample_skin(atlas,data,skin,png)
    new=copy.deepcopy(atlas);rigged=bool(atlas.get('skins'))
    from expression_targets import is_expression
    expression=is_expression(atlas)
    new['asset']['generator']='Formwright experimental textured expression character skin' if expression else ('Formwright experimental textured rigged character skin' if rigged else 'Formwright experimental textured character skin')
    new_skin=new['meshes'][0]['primitives'][0]
    removed=new_skin['attributes'].pop('COLOR_0')
    # Remove just the
    # old skin color accessor and compact views without touching other bytes.
    new['accessors']=[];new['bufferViews']=[];binary=bytearray();mapping={}
    for i,meta in enumerate(atlas['accessors']):
        if i==removed:continue
        if 'bufferView' not in meta:
            mapping[i]=len(new['accessors']);new['accessors'].append(dict(meta));continue
        old_view=atlas['bufferViews'][meta['bufferView']]
        _,raw=accessor(atlas,data,i)
        binary.extend(bytes((-len(binary))%4));offset=len(binary);binary.extend(raw)
        mapping[i]=len(new['accessors'])
        new['accessors'].append({**meta,'bufferView':len(new['bufferViews'])})
        new['bufferViews'].append({**old_view,'byteOffset':offset})
    for primitive in new['meshes'][0]['primitives']:
        primitive['attributes']={name:mapping[i] for name,i in primitive['attributes'].items()}
        primitive['indices']=mapping[primitive['indices']]
        if 'targets' in primitive:
            primitive['targets']=[{k:mapping[i] for k,i in t.items()} for t in primitive['targets']]
    if rigged:new['skins'][0]['inverseBindMatrices']=mapping[atlas['skins'][0]['inverseBindMatrices']]
    binary.extend(bytes((-len(binary))%4));offset=len(binary);binary.extend(png)
    new['bufferViews'].append({'buffer':0,'byteOffset':offset,'byteLength':len(png)})
    new['images']=[{'bufferView':len(new['bufferViews'])-1,'mimeType':'image/png'}]
    new['samplers']=copy.deepcopy(baked['samplers']);new['textures']=copy.deepcopy(baked['textures'])
    new['materials'][material]=copy.deepcopy(baked['materials'][0]);new['buffers']=[{'byteLength':len(binary)}]
    payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4)
    binary.extend(bytes((-len(binary))%4));length=28+len(payload)+len(binary)
    raw=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    with Path(output).open('xb') as f:f.write(raw)
    return {**result,'png_bytes':len(png),'glb_bytes':len(raw)}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('original','atlas','cage','baked','output'):parser.add_argument(name)
    args=parser.parse_args();print(json.dumps(attach(args.original,args.atlas,args.cage,args.baked,args.output)))
