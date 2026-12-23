"""Independent metadata, geometry and decoded-pixel proof of lossless GLB repacking."""
import argparse
import io
import json
from pathlib import Path
import numpy as np
from PIL import Image
from compare_added_toenails import load


def verify(before,after):
    old,a=load(before);new,b=load(after)
    assert new['asset']['generator']==old['asset']['generator']+' losslessly packed'
    assert {k:v for k,v in old.items() if k not in ('asset','buffers','bufferViews')}=={k:v for k,v in new.items() if k not in ('asset','buffers','bufferViews')}
    images={x['bufferView'] for x in old['images']};pixel_count=0;raw_saved=0
    for i,(x,y) in enumerate(zip(old['bufferViews'],new['bufferViews'],strict=True)):
        assert {k:v for k,v in x.items() if k not in ('byteOffset','byteLength')}=={k:v for k,v in y.items() if k not in ('byteOffset','byteLength')}
        ar=a[x['byteOffset']:x['byteOffset']+x['byteLength']]
        br=b[y['byteOffset']:y['byteOffset']+y['byteLength']]
        if i in images:
            pixel_a=np.asarray(Image.open(io.BytesIO(ar)).convert('RGBA'))
            pixel_b=np.asarray(Image.open(io.BytesIO(br)).convert('RGBA'))
            assert np.array_equal(pixel_a,pixel_b)
            assert len(br)<=len(ar)
            pixel_count+=pixel_a.shape[0]*pixel_a.shape[1];raw_saved+=len(ar)-len(br)
        else:assert ar==br
    return {'decoded_pixels':pixel_count,'png_bytes_saved':raw_saved,'glb_before':Path(before).stat().st_size,'glb_after':Path(after).stat().st_size,'all_original_nonimage_bytes_and_metadata_exact':True}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('before');parser.add_argument('after');args=parser.parse_args();print(json.dumps(verify(args.before,args.after)))
