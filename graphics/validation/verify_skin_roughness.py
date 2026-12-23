"""Verify the original linear metallic-roughness map's packed channels and samples."""
import argparse
import json
import itertools
import numpy as np
from PIL import Image
from compare_added_toenails import load
from compare_paint_cage import read
from skin_roughness import roughness


def verify(reference,png):
    doc,data=load(reference);p,=doc['meshes'][0]['primitives'];attrs=p['attributes']
    uv=read(doc,data,attrs['TEXCOORD_0']).astype(np.float64)
    xyz=read(doc,data,attrs['POSITION'])
    index=read(doc,data,p['indices']).reshape(-1,3)
    r=roughness(xyz)
    image=np.asarray(Image.open(png))
    assert image.shape==(2048,2048,4)
    alpha=image[:,:,3];assert np.all((alpha==0)|(alpha==255))
    opaque=alpha==255
    assert (image[:,:,0][opaque]==255).all() and (image[:,:,2][opaque]==0).all()
    channel=image[:,:,1].astype(np.float64)/255.
    maxerr=0.;samples=0
    def sample(coords,target):
        nonlocal maxerr,samples
        q=coords*2048-.5;cell=np.floor(q).astype(int);f=q-cell;x,y=cell.T
        actual=np.zeros(len(q))
        for dy,dx in itertools.product((0,1),repeat=2):
            assert (alpha[y+dy,x+dx]==255).all()
            actual+=channel[y+dy,x+dx]*(f[:,0] if dx else 1-f[:,0])*(f[:,1] if dy else 1-f[:,1])
        maxerr=max(maxerr,float(abs(actual-target).max()));samples+=len(q)
    sample(uv,r)
    for weights in ([1/3]*3,[.8,.1,.1],[.1,.8,.1],[.1,.1,.8]):
        weights=np.asarray(weights)
        sample((uv[index]*weights[None,:,None]).sum(axis=1),(r[index]*weights[None,:]).sum(axis=1))
    assert maxerr<.015,maxerr
    return {'samples':samples,'max_linear_roughness_error':maxerr,'opaque_pixels':int(opaque.sum()),'green_min':int(image[:,:,1][opaque].min()),'green_max':int(image[:,:,1][opaque].max()),'zero_metallic':True}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('reference');parser.add_argument('png');args=parser.parse_args();print(json.dumps(verify(args.reference,args.png)))
