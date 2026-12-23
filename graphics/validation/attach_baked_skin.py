"""Attach a verified original baked texture to a matching editable paint cage.

The base shape, material, triangles and both UV sets must match exactly.
Morph target deltas are retained without recalculation. No editor state changes.
"""
import argparse
import copy
import json
import struct
from pathlib import Path

from compare_added_toenails import accessor, load
from verify_baked_skin import verify


def check_match(tinted_path, morph_path):
    tinted,tdata=load(tinted_path);morph,mdata=load(morph_path)
    if tinted['asset']['generator']!='Formwright experimental paint cage atlas' or morph['asset']['generator']!='Formwright experimental paint cage atlas':
        raise ValueError('expected matching original paint cages')
    t,=tinted['meshes'][0]['primitives'];m,=morph['meshes'][0]['primitives']
    if 'COLOR_0' not in t['attributes'] or t.get('targets') or not m.get('targets') or 'COLOR_0' in m['attributes']:
        raise ValueError('expected static tinted input and uncolored editable morph cage')
    if tinted['materials']!=morph['materials'] or t['material']!=m['material']:
        raise ValueError('skin palette/material mismatch')
    if set(t['attributes'])-{'COLOR_0'}!=set(m['attributes']):
        raise ValueError('attribute mismatch')
    for name,index in m['attributes'].items():
        if accessor(tinted,tdata,t['attributes'][name])!=accessor(morph,mdata,index):
            raise ValueError(f'base {name} mismatch')
    if accessor(tinted,tdata,t['indices'])!=accessor(morph,mdata,m['indices']):
        raise ValueError('triangle mismatch')
    return morph,mdata


def attach(tinted_path,baked_path,morph_path,output_path):
    if Path(output_path).exists():raise FileExistsError(output_path)
    evidence=verify(tinted_path,baked_path)
    morph,data=check_match(tinted_path,morph_path);baked,bdata=load(baked_path)
    new=copy.deepcopy(morph);new['asset']['generator']='Formwright experimental textured morph cage'
    image,=baked['images'];view=baked['bufferViews'][image['bufferView']];png=bdata[view['byteOffset']:view['byteOffset']+view['byteLength']]
    # Preserve existing mesh binary data and every accessor; only append the
    # embedded PNG and refer to it from the original skin material.
    binary=bytearray(data[:morph['buffers'][0]['byteLength']]);binary.extend(bytes((-len(binary))%4));offset=len(binary);binary.extend(png)
    new['bufferViews'].append({'buffer':0,'byteOffset':offset,'byteLength':len(png)})
    new['images']=[{'bufferView':len(new['bufferViews'])-1,'mimeType':'image/png'}];new['samplers']=copy.deepcopy(baked['samplers']);new['textures']=copy.deepcopy(baked['textures'])
    new['materials']=copy.deepcopy(baked['materials']);new['buffers']=[{'byteLength':len(binary)}]
    payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4);binary.extend(bytes((-len(binary))%4));length=28+len(payload)+len(binary)
    result=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    with Path(output_path).open('xb') as file:file.write(result)
    return {'targets':len(new['meshes'][0]['primitives'][0]['targets']),'png_bytes':len(png),'glb_bytes':len(result),'base_color_max_error':evidence['maximum_error']}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('tinted',type=Path);parser.add_argument('baked',type=Path);parser.add_argument('editable',type=Path);parser.add_argument('output',type=Path);args=parser.parse_args();print(json.dumps(attach(args.tinted,args.baked,args.editable,args.output)))
