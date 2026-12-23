"""Compare combined pigment/roughness GLBs with the separate verified finishes."""
import io,json,sys
from pathlib import Path
import numpy as np
from PIL import Image
from compare_added_toenails import load
from compare_lid_contour import read
from attach_skin_mottling import image_view

def inspect(path):
    d,b=load(path)
    skin=d['meshes'][0]['primitives'][0]['material']
    pbr=d['materials'][skin]['pbrMetallicRoughness']
    img={}
    for k in ('baseColorTexture','metallicRoughnessTexture'):
        if k in pbr:
            tex=d['textures'][pbr[k]['index']]
            _,raw=image_view(d,b,tex['source'])
            img[k]=np.asarray(Image.open(io.BytesIO(raw)).convert('RGBA'))
    return d,b,skin,pbr,img

def verify(directory):
    p=Path(directory)
    reports=[]
    for kind in ('static','rigged','expression'):
        a,ab,ma,pa,ia=inspect(p/f'{kind}-pigment.glb')
        r,rb,mr,pr,ir=inspect(p/f'{kind}-roughness.glb')
        c,cb,mc,pc,ic=inspect(p/f'{kind}-combined.glb')
        assert ma==mr==mc
        assert set(ic)=={'baseColorTexture','metallicRoughnessTexture'}
        assert set(ia)=={'baseColorTexture'} and set(ir)==set(ic)
        assert c['materials']==r['materials']
        assert pc['roughnessFactor']==1 and pc['metallicFactor']==0
        assert pc['metallicRoughnessTexture'].get('texCoord',0)==0
        for q in (a,r):
            for k in ('accessors','meshes','nodes','skins','scenes','scene','samplers'):
                assert c.get(k)==q.get(k),(kind,k)
        for i in range(len(c['accessors'])):
            assert read(a,ab,i)==read(c,cb,i)==read(r,rb,i),(kind,i)
        assert np.array_equal(ic['baseColorTexture'],ia['baseColorTexture'])
        assert np.array_equal(ic['metallicRoughnessTexture'],ir['metallicRoughnessTexture'])
        assert not np.array_equal(ic['baseColorTexture'],ir['baseColorTexture'])
        assert len(c['images'])==len(c['textures'])==2
        reports.append(dict(kind=kind,pigment_pixels_exact=True,roughness_pixels_exact=True,accessors_exact=len(c['accessors']),bytes=(p/f'{kind}-combined.glb').stat().st_size,materials_exact=True))
    return reports


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit('verify_combined_texture.py DIRECTORY')
    print(json.dumps(verify(sys.argv[1]), indent=2))
