"""Independently verify canonical seam consistency and the pigment image replacement."""
import argparse
import json
import io
import itertools
import numpy as np
from PIL import Image
from compare_added_toenails import load
from compare_paint_cage import read
from attach_skin_mottling import field_data,image_view
from skin_mottling import pigment_factor


def sample(field,mask,uv):
    q=uv.astype(np.float64)*2048-.5;cell=np.floor(q).astype(int);w=q-cell;x,y=cell.T
    assert x.min()>=0 and y.min()>=0 and x.max()<2047 and y.max()<2047
    actual=np.zeros((len(q),3))
    for dy,dx in itertools.product((0,1),repeat=2):
        assert mask[y+dy,x+dx].all()
        actual+=field[y+dy,x+dx]*(w[:,0] if dx else 1-w[:,0])[:,None]*(w[:,1] if dy else 1-w[:,1])[:,None]
    return actual


def verify_field(reference,path):
    doc,data=load(reference);p,=doc['meshes'][0]['primitives'];attrs=p['attributes']
    xyz=read(doc,data,attrs['POSITION']).astype(np.float64);uv=read(doc,data,attrs['TEXCOORD_0'])
    idx=read(doc,data,p['indices']).reshape(-1,3)
    field,mask=field_data(reference,path)
    reference_values=pigment_factor(xyz);actual=sample(field,mask,uv)
    err=float(abs(actual-reference_values).max());maxerr=err;samples=len(uv)
    for w in ([1/3]*3,[.8,.1,.1],[.1,.8,.1],[.1,.1,.8]):
        w=np.asarray(w)[None,:,None];coords=(uv[idx]*w).sum(axis=1);pos=(xyz[idx]*w).sum(axis=1)
        maxerr=max(maxerr,float(abs(sample(field,mask,coords)-pigment_factor(pos)).max()));samples+=len(coords)
    # Physical coincidence identifies the seam duplicates independent of UV.
    _,ids=np.unique(xyz,axis=0,return_inverse=True)
    groups={}
    for i,k in enumerate(ids):groups.setdefault(int(k),[]).append(i)
    duplicated=[g for g in groups.values() if len(g)>1]
    seam=max(float(np.ptp(actual[g],axis=0).max()) for g in duplicated)
    assert maxerr<.04 and seam<.04,(maxerr,seam)
    return {'samples':samples,'max_factor_error':maxerr,'vertex_factor_error':err,'coincident_groups':len(duplicated),'max_seam_factor_spread':seam}


def verify_character(original,changed,reference,path):
    a,ad=load(original);b,bd=load(changed)
    assert b['asset']['generator']==a['asset']['generator']+' with original pigment variation'
    for k in ('accessors','meshes','nodes','scenes','scene','skins','samplers','images','textures','materials'):assert a.get(k)==b.get(k),k
    skin=a['meshes'][0]['primitives'][0];pbr=a['materials'][skin['material']]['pbrMetallicRoughness']
    tex=pbr['baseColorTexture']['index'];img=a['textures'][tex]['source'];view,raw=image_view(a,ad,img);view2,raw2=image_view(b,bd,img);assert view==view2
    for i,(x,y) in enumerate(zip(a['bufferViews'],b['bufferViews'],strict=True)):
        if i!=view:
            assert {k:v for k,v in x.items() if k!='byteOffset'}=={k:v for k,v in y.items() if k!='byteOffset'}
            assert ad[x['byteOffset']:x['byteOffset']+x['byteLength']]==bd[y['byteOffset']:y['byteOffset']+y['byteLength']]
    original_image=np.asarray(Image.open(io.BytesIO(raw)).convert('RGBA'));new_image=np.asarray(Image.open(io.BytesIO(raw2)).convert('RGBA'))
    assert np.array_equal(original_image[:,:,3],new_image[:,:,3])
    opaque=original_image[:,:,3]==255
    assert np.array_equal(original_image[~opaque],new_image[~opaque])
    factor,mask=field_data(reference,path);assert mask[opaque].all()
    # Independent scalar equations for the sRGB decode and encode.
    srgb=original_image[opaque,:3].astype(np.float64)/255.
    decoded=np.where(srgb<=.04045,srgb/12.92,((srgb+.055)/1.055)**2.4)
    result=np.clip(decoded*factor[opaque],0.,1.)
    nonlinear=np.where(result<=.0031308,12.92*result,1.055*result**(1/2.4)-.055)
    expected=np.rint(nonlinear*255).astype(np.uint8)
    assert np.array_equal(expected,new_image[opaque,:3])
    delta=abs(new_image[opaque,:3].astype(int)-original_image[opaque,:3].astype(int))
    return {'changed_opaque_pixels':int((delta>0).any(axis=1).sum()),'max_display_channel_delta':int(delta.max()),'mean_display_channel_delta':float(delta.mean()),'base_png_before':len(raw),'base_png_after':len(raw2)}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('reference');parser.add_argument('field')
    parser.add_argument('--original');parser.add_argument('--changed');args=parser.parse_args()
    print(json.dumps(verify_character(args.original,args.changed,args.reference,args.field) if args.original and args.changed else verify_field(args.reference,args.field)))
