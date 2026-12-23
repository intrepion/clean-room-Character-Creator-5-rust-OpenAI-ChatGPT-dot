"""Apply an original canonical pigment variation to an optional textured GLB."""
import argparse
import copy
import hashlib
import io
import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image
from compare_added_toenails import accessor,load
from verify_textured_character import verify as verify_character
from render_character_texture import linear,encoded


def field_data(reference,path):
    with np.load(path,allow_pickle=False) as f:
        if str(f['reference_sha256'])!=hashlib.sha256(Path(reference).read_bytes()).hexdigest():
            raise ValueError('canonical field reference mismatch')
        offset=f['offset'];mask=f['opaque']
    if offset.dtype!=np.int16 or offset.shape!=(2048,2048,3) or mask.shape!=(2048,2048) or mask.dtype!=np.bool_:
        raise ValueError('unexpected pigment field layout')
    if (abs(offset.astype(np.int32))>500).any() or (offset[~mask]!=0).any():
        raise ValueError('pigment field outside bounded range')
    return 1.+offset.astype(np.float64)/10000.,mask


def image_view(doc,data,i):
    view=doc['images'][i]['bufferView'];v=doc['bufferViews'][view]
    return view,data[v['byteOffset']:v['byteOffset']+v['byteLength']]


def apply_pixels(raw,factor,mask):
    before=np.asarray(Image.open(io.BytesIO(raw)).convert("RGBA"))
    if before.shape!=(2048,2048,4):raise ValueError('unexpected original texture size')
    opaque=before[:,:,3]==255
    if not np.all(mask[opaque]):raise ValueError('pigment does not cover all original texels')
    after=before.copy()
    after[opaque,:3]=np.rint(encoded(linear(before[opaque,:3].astype(np.float64)/255.)*factor[opaque])*255).astype(np.uint8)
    return before,after


def encode_png_exact(pixels):
    """Choose a lossless indexed PNG when its exact palette fits 256 colors."""
    direct=io.BytesIO();Image.fromarray(pixels).save(direct,format='PNG')
    values,index=np.unique(np.ascontiguousarray(pixels).view('<u4').reshape(-1),return_inverse=True)
    if len(values)>256:return direct.getvalue()
    palette=values.astype('<u4').view('u1').reshape(-1,4)
    im=Image.fromarray(index.reshape(pixels.shape[:2]).astype('u1'),mode='P')
    im.putpalette(palette[:,:3].ravel().tolist())
    encoded=io.BytesIO();im.save(encoded,format='PNG',transparency=palette[:,3].tobytes())
    result=encoded.getvalue()
    assert np.array_equal(np.asarray(Image.open(io.BytesIO(result)).convert('RGBA')),pixels)
    return result if len(result)<len(direct.getvalue()) else direct.getvalue()


def attach(reference,cage,field,atlas,baked,textured,output):
    verify_character(atlas,baked,textured)
    ref,a=load(reference);own,b=load(cage);rp,=ref['meshes'][0]['primitives'];cp,=own['meshes'][0]['primitives']
    for k in ('TEXCOORD_0','TEXCOORD_1'):
        if accessor(ref,a,rp['attributes'][k])!=accessor(own,b,cp['attributes'][k]):raise ValueError('canonical paint coordinate mismatch')
    if accessor(ref,a,rp['indices'])!=accessor(own,b,cp['indices']):raise ValueError('canonical paint index mismatch')
    d,bd=load(baked);bp,=d['meshes'][0]['primitives']
    for k in ('POSITION','NORMAL','TEXCOORD_0','TEXCOORD_1'):
        if accessor(own,b,cp['attributes'][k])!=accessor(d,bd,bp['attributes'][k]):raise ValueError('pigment bake cage mismatch')
    if accessor(own,b,cp['indices'])!=accessor(d,bd,bp['indices']):raise ValueError('pigment bake index mismatch')
    factor,mask=field_data(reference,field)
    doc,data=load(textured);skin=doc['meshes'][0]['primitives'][0]
    pbr=doc['materials'][skin['material']]['pbrMetallicRoughness']
    if pbr['baseColorFactor']!=[1.,1.,1.,1.] or 'COLOR_0' in skin['attributes']:raise ValueError('expected baked white-factor pigment')
    tex=pbr['baseColorTexture']['index'];img=doc['textures'][tex]['source'];view,raw=image_view(doc,data,img)
    before,after=apply_pixels(raw,factor,mask)
    new_png=encode_png_exact(after)
    new=copy.deepcopy(doc);binary=bytearray()
    # Replace the one image buffer view without retaining a duplicate old PNG.
    for i,v in enumerate(doc['bufferViews']):
        payload=new_png if i==view else data[v['byteOffset']:v['byteOffset']+v['byteLength']]
        binary.extend(bytes((-len(binary))%4));offset=len(binary);binary.extend(payload)
        new['bufferViews'][i]={**v,'byteOffset':offset,'byteLength':len(payload)}
    new['asset']['generator']=doc['asset']['generator']+' with original pigment variation'
    new['buffers']=[{'byteLength':len(binary)}]
    payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4)
    binary.extend(bytes((-len(binary))%4));length=28+len(payload)+len(binary)
    glb=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    with Path(output).open('xb') as f:f.write(glb)
    delta=abs(after[:,:,:3].astype(int)-before[:,:,:3].astype(int))
    return {'png_bytes_before':len(raw),'png_bytes_after':len(new_png),'glb_bytes':len(glb),'changed_pixels':int((delta>0).any(axis=2).sum()),'max_display_channel_change':int(delta.max())}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('reference','cage','field','atlas','baked','textured','output'):parser.add_argument(name)
    args=parser.parse_args();print(json.dumps(attach(args.reference,args.cage,args.field,args.atlas,args.baked,args.textured,args.output)))
