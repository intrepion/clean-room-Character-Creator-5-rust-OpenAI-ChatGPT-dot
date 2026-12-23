"""Verify exact original textured GLB bytes and the added linear roughness map."""
import argparse
import json
import io
import itertools
import numpy as np
from PIL import Image
from compare_added_toenails import load
from compare_paint_cage import read
from pathlib import Path


def verify(original,added,png):
    a,ad=load(original);b,bd=load(added)
    assert b['asset']['generator']==a['asset']['generator']+' with original roughness'
    assert bd[:a['buffers'][0]['byteLength']]==ad[:a['buffers'][0]['byteLength']]
    for k in ('accessors','meshes','nodes','scenes','scene','skins','samplers'):
        assert a.get(k)==b.get(k),k
    for k in ('bufferViews','images','textures'):
        assert b[k][:-1]==a[k] and len(b[k])==len(a[k])+1
    material=a['meshes'][0]['primitives'][0]['material']
    for i,(old,new) in enumerate(zip(a['materials'],b['materials'],strict=True)):
        if i!=material:assert old==new
        else:
            before=old['pbrMetallicRoughness'];after=new['pbrMetallicRoughness']
            assert {k:v for k,v in before.items() if k!='roughnessFactor'}=={k:v for k,v in after.items() if k not in ('roughnessFactor','metallicRoughnessTexture')}
            assert after['roughnessFactor']==1 and after['metallicFactor']==0
            assert after['metallicRoughnessTexture']=={'index':len(b['textures'])-1,'texCoord':0}
    view=b['bufferViews'][b['images'][-1]['bufferView']]
    raw=bd[view['byteOffset']:view['byteOffset']+view['byteLength']]
    assert raw==Path(png).read_bytes()
    rgba=np.asarray(Image.open(io.BytesIO(raw)));assert rgba.shape==(2048,2048,4)
    mask=rgba[:,:,3]==255;assert (rgba[:,:,2][mask]==0).all()
    skin=b['meshes'][0]['primitives'][0]
    uv=read(b,bd,skin['attributes']['TEXCOORD_0']).astype(np.float64)
    indices=read(b,bd,skin['indices']).reshape(-1,3)
    samples=0;lo=1.;hi=0.
    def sample(coords):
        nonlocal samples,lo,hi
        q=coords*2048-.5;cell=np.floor(q).astype(int);f=q-cell;x,y=cell.T
        r=np.zeros(len(x))
        for dy,dx in itertools.product((0,1),repeat=2):
            assert mask[y+dy,x+dx].all()
            r+=rgba[y+dy,x+dx,1].astype(np.float64)/255.*(f[:,0] if dx else 1-f[:,0])*(f[:,1] if dy else 1-f[:,1])
        samples+=len(q);lo=min(lo,float(r.min()));hi=max(hi,float(r.max()))
    sample(uv)
    for w in ([1/3]*3,[.8,.1,.1],[.1,.8,.1],[.1,.1,.8]):
        sample((uv[indices]*np.asarray(w)[None,:,None]).sum(axis=1))
    assert .53<=lo<hi<=.73
    return {'samples':samples,'min_linear_roughness':lo,'max_linear_roughness':hi,'png_bytes':len(raw),'all_original_geometry_and_texture_bytes_exact':True}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('original','added','png'):parser.add_argument(name)
    args=parser.parse_args();print(json.dumps(verify(args.original,args.added,args.png)))
