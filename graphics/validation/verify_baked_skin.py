"""Independent bilinear color/geometry verification of an original skin bake."""
import argparse
import io
import json
from pathlib import Path

import numpy as np
from PIL import Image
from compare_added_toenails import accessor, load


def verify(source, baked):
    old,a=load(source);new,b=load(baked)
    assert new['asset']['generator']=='Formwright experimental baked skin paint cage'
    for key in ('scene','scenes','nodes'):assert old[key]==new[key]
    original,=old['meshes'][0]['primitives'];painted,=new['meshes'][0]['primitives']
    assert set(painted['attributes'])==set(original['attributes'])-{'COLOR_0'}
    for attr,i in painted['attributes'].items():assert accessor(old,a,original['attributes'][attr])==accessor(new,b,i),attr
    assert accessor(old,a,original['indices'])==accessor(new,b,painted['indices'])
    source_mat=old['materials'][0]['pbrMetallicRoughness'];baked_mat=new['materials'][0]['pbrMetallicRoughness'];assert baked_mat['baseColorFactor']==[1.,1.,1.,1.] and baked_mat['baseColorTexture']=={'index':0,'texCoord':0}
    assert {k:v for k,v in source_mat.items() if k!='baseColorFactor'}=={k:v for k,v in baked_mat.items() if k not in ('baseColorFactor','baseColorTexture')}
    _,raw=accessor(old,a,original['attributes']['COLOR_0']);rgba=np.frombuffer(raw,dtype='u1').reshape(-1,4);expected=rgba[:,:3].astype(np.float64)/255.*np.asarray(source_mat['baseColorFactor'][:3]);assert (rgba[:,3]==255).all()
    _,raw=accessor(old,a,original['attributes']['TEXCOORD_0']);uv=np.frombuffer(raw,dtype='<f4').astype(np.float64).reshape(-1,2)
    _,raw=accessor(old,a,original['indices']);indices=np.frombuffer(raw,dtype='<u4').reshape(-1,3)
    image_spec,=new['images'];view=new['bufferViews'][image_spec['bufferView']];assert image_spec['mimeType']=='image/png'
    image=np.array(Image.open(io.BytesIO(b[view['byteOffset']:view['byteOffset']+view['byteLength']])));assert image.shape==(2048,2048,4)
    encoded=image[:,:,:3].astype(np.float64)/255.
    linear=np.where(encoded<=.04045,encoded/12.92,((encoded+.055)/1.055)**2.4)
    alpha=image[:,:,3]
    def sample(coords,target):
        q=coords*2048-.5;i=np.floor(q).astype(int);f=q-i;x,y=i.T
        assert x.min()>=0 and y.min()>=0 and x.max()<2047 and y.max()<2047
        actual=np.zeros_like(target);opaque=np.full(len(q),255)
        for dy in (0,1):
            for dx in (0,1):
                weight=(f[:,0] if dx else 1-f[:,0])*(f[:,1] if dy else 1-f[:,1])
                actual+=linear[y+dy,x+dx]*weight[:,None];opaque=np.minimum(opaque,alpha[y+dy,x+dx])
        error=np.abs(actual-target).max(axis=1)
        assert (opaque==255).all(),f'{np.count_nonzero(opaque!=255)} unfilled bilinear footprints'
        return {'count':len(q),'max':float(error.max()),'p95':float(np.percentile(error,95)),'mean':float(error.mean())}
    results={'vertices':sample(uv,expected)}
    for label,bary in [('centroids',[1/3]*3),('near_a',[.8,.1,.1]),('near_b',[.1,.8,.1]),('near_c',[.1,.1,.8])]:
        weights=np.array(bary)[None,:,None];coords=(uv[indices]*weights).sum(axis=1);target=(expected[indices]*weights).sum(axis=1);results[label]=sample(coords,target)
    maximum=max(v['max'] for v in results.values())
    assert maximum < .02, f'linear RGB sample error {maximum:.6f} exceeds 0.02'
    return {'file':Path(baked).name,'samples':results,'maximum_error':maximum,'all_footprints_opaque':True}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('tinted',type=Path);parser.add_argument('baked',type=Path);args=parser.parse_args();print(json.dumps(verify(args.tinted,args.baked)))
