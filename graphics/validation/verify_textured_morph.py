"""Independent check that a skin-textured editable cage keeps every morph byte."""
import argparse
import json
from pathlib import Path
from compare_added_toenails import accessor, load


def png(doc,data):
    img,=doc['images'];view=doc['bufferViews'][img['bufferView']]
    assert img['mimeType']=='image/png'
    return data[view['byteOffset']:view['byteOffset']+view['byteLength']]


def verify(original,baked,output):
    old,a=load(original);ref,b=load(baked);new,c=load(output)
    assert new['asset']['generator']=='Formwright experimental textured morph cage'
    for field in ('meshes','nodes','scene','scenes','accessors'):assert old[field]==new[field],field
    assert old['bufferViews']==new['bufferViews'][:-1]
    for i in range(len(old['accessors'])):assert accessor(old,a,i)==accessor(new,c,i),i
    for field in ('materials','textures','samplers'):assert ref[field]==new[field],field
    assert png(ref,b)==png(new,c)
    primitive,=new['meshes'][0]['primitives']
    return {'targets':len(primitive['targets']),'accessors':len(old['accessors']),'png_bytes':len(png(new,c))}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('editable',type=Path);parser.add_argument('baked',type=Path);parser.add_argument('textured',type=Path);args=parser.parse_args();print(json.dumps(verify(args.editable,args.baked,args.textured)))
