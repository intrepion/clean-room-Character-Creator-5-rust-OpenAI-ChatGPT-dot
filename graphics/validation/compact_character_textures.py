"""Lossless optional PNG packing of Formwright development texture GLBs.

Never quantizes colors, resizes textures, or changes a sampler/material.
Only replace a PNG buffer view if exact decoded RGBA and smaller bytes.
"""
import argparse
import copy
import io
import json
import struct
from pathlib import Path
import numpy as np
from PIL import Image
from compare_added_toenails import load
from attach_skin_mottling import encode_png_exact


def compact(path,output):
    doc,data=load(path)
    if not doc['asset']['generator'].startswith('Formwright experimental textured '):
        raise ValueError('expected an original textured character export')
    if not doc.get('images') or len(doc['buffers'])!=1:
        raise ValueError('expected embedded PNG textures')
    replacements={};details=[]
    for img in doc['images']:
        if img.get('mimeType')!='image/png' or 'bufferView' not in img:
            raise ValueError('expected embedded PNG only')
        i=img['bufferView'];v=doc['bufferViews'][i]
        raw=data[v['byteOffset']:v['byteOffset']+v['byteLength']]
        decoded=np.asarray(Image.open(io.BytesIO(raw)).convert('RGBA'))
        candidate=encode_png_exact(decoded)
        chosen=candidate if len(candidate)<len(raw) else raw
        assert np.array_equal(np.asarray(Image.open(io.BytesIO(chosen)).convert('RGBA')),decoded)
        replacements[i]=chosen
        details.append({'view':i,'before':len(raw),'after':len(chosen),'indexed':Image.open(io.BytesIO(chosen)).mode=='P'})
    new=copy.deepcopy(doc);binary=bytearray()
    for i,v in enumerate(doc['bufferViews']):
        raw=replacements.get(i,data[v['byteOffset']:v['byteOffset']+v['byteLength']])
        binary.extend(bytes((-len(binary))%4));offset=len(binary);binary.extend(raw)
        new['bufferViews'][i]={**v,'byteOffset':offset,'byteLength':len(raw)}
    new['buffers']=[{'byteLength':len(binary)}]
    new['asset']['generator']=doc['asset']['generator']+' losslessly packed'
    payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4)
    binary.extend(bytes((-len(binary))%4));length=28+len(payload)+len(binary)
    result=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    original_size=Path(path).stat().st_size
    if len(result)>=original_size:raise ValueError('no net GLB size savings; keep the original')
    with Path(output).open('xb') as f:f.write(result)
    return {'before_bytes':original_size,'after_bytes':len(result),'images':details}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('input');parser.add_argument('output');args=parser.parse_args();print(json.dumps(compact(args.input,args.output)))
