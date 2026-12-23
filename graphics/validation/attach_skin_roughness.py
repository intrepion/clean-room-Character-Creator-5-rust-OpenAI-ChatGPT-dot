"""Attach the canonical original roughness map to a verified textured character."""
import argparse
import copy
import json
import struct
from pathlib import Path
from compare_added_toenails import accessor,load
from verify_skin_roughness import verify as verify_map
from verify_textured_character import verify as verify_character


def _validate_inputs(reference,cage,png,atlas,baked,textured):
    result=verify_map(reference,png)
    verify_character(atlas,baked,textured)
    ref,a=load(reference);own,b=load(cage)
    rp,=ref['meshes'][0]['primitives'];cp,=own['meshes'][0]['primitives']
    for k in ('TEXCOORD_0','TEXCOORD_1'):
        if accessor(ref,a,rp['attributes'][k])!=accessor(own,b,cp['attributes'][k]):
            raise ValueError('canonical rest cage paint coordinates mismatch')
    if accessor(ref,a,rp['indices'])!=accessor(own,b,cp['indices']):
        raise ValueError('paint index mismatch')
    # Verify the original pigment bake belongs to this paint cage, not just
    # a same-sized PNG. Its UV/index buffers must match the supplied cage.
    baked_doc,bd=load(baked);bp,=baked_doc['meshes'][0]['primitives']
    for k in ('POSITION','NORMAL','TEXCOORD_0','TEXCOORD_1'):
        if accessor(own,b,cp['attributes'][k])!=accessor(baked_doc,bd,bp['attributes'][k]):
            raise ValueError('pigment and roughness cage mismatch')
    if accessor(own,b,cp['indices'])!=accessor(baked_doc,bd,bp['indices']):
        raise ValueError('pigment and roughness index mismatch')
    return result


def _append_roughness(textured,png,output,result):
    doc,data=load(textured);new=copy.deepcopy(doc)
    skin=new['meshes'][0]['primitives'][0];pbr=new['materials'][skin['material']]['pbrMetallicRoughness']
    if 'metallicRoughnessTexture' in pbr or pbr.get('metallicFactor')!=0 or pbr.get('roughnessFactor')!=.66:
        raise ValueError('unexpected original skin material')
    # Preserve every original accessor and byte. Append one linear image.
    binary=bytearray(data[:doc['buffers'][0]['byteLength']]);binary.extend(bytes((-len(binary))%4));offset=len(binary)
    png_bytes=Path(png).read_bytes();binary.extend(png_bytes)
    view=len(new['bufferViews']);new['bufferViews'].append({'buffer':0,'byteOffset':offset,'byteLength':len(png_bytes)})
    img=len(new['images']);new['images'].append({'bufferView':view,'mimeType':'image/png'})
    texture=len(new['textures']);sampler=new['textures'][pbr['baseColorTexture']['index']]['sampler'];new['textures'].append({'sampler':sampler,'source':img})
    pbr['roughnessFactor']=1.;pbr['metallicRoughnessTexture']={'index':texture,'texCoord':0}
    new['asset']['generator']=doc['asset']['generator']+' with original roughness'
    new['buffers']=[{'byteLength':len(binary)}]
    payload=json.dumps(new,separators=(',',':'),ensure_ascii=True).encode();payload+=b' '*((-len(payload))%4)
    binary.extend(bytes((-len(binary))%4));length=28+len(payload)+len(binary)
    raw=struct.pack('<4sII',b'glTF',2,length)+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary
    with Path(output).open('xb') as f:f.write(raw)
    return {**result,'roughness_png_bytes':len(png_bytes),'glb_bytes':len(raw)}


def attach(reference,cage,png,atlas,baked,textured,output):
    result=_validate_inputs(reference,cage,png,atlas,baked,textured)
    return _append_roughness(textured,png,output,result)


def attach_pigmented(reference,cage,png,atlas,baked,textured,field,pigmented,output):
    # Both original workflows retain their independent strict input checks.
    # The pigment verifier admits only one image replacement on the verified base.
    from verify_skin_mottling import verify_character as verify_pigment
    result=_validate_inputs(reference,cage,png,atlas,baked,textured)
    verify_pigment(textured,pigmented,reference,field)
    return _append_roughness(pigmented,png,output,result)


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('reference','cage','roughness','atlas','baked','textured','output'):parser.add_argument(name)
    args=parser.parse_args();print(json.dumps(attach(args.reference,args.cage,args.roughness,args.atlas,args.baked,args.textured,args.output)))
