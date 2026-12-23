"""Compare emitted character skin texture, unchanged geometry and material payloads."""
import argparse
import json
from compare_added_toenails import accessor,load
from attach_character_skin import sample_skin


def verify(atlas_path,baked_path,textured_path):
    old,a=load(atlas_path);cage,c=load(baked_path);new,b=load(textured_path)
    from expression_targets import compare_targets,is_expression,check_expression
    expression=is_expression(old)
    rigged=bool(old.get('skins'))
    assert new['asset']['generator']==('Formwright experimental textured expression character skin' if expression else ('Formwright experimental textured rigged character skin' if rigged else 'Formwright experimental textured character skin'))
    if expression:
        check_expression(old);check_expression(new)
        for k in ('weights','extras'):assert old['meshes'][0][k]==new['meshes'][0][k]
    assert bool(new.get('skins'))==rigged
    if rigged:
        x,=old['skins'];y,=new['skins']
        assert {k:v for k,v in x.items() if k!='inverseBindMatrices'}=={k:v for k,v in y.items() if k!='inverseBindMatrices'}
        assert accessor(old,a,x['inverseBindMatrices'])==accessor(new,b,y['inverseBindMatrices'])
    for k in ('scene','scenes','nodes'):assert old[k]==new[k],k
    x=old['meshes'][0]['primitives'];y=new['meshes'][0]['primitives']
    assert len(x)==len(y)
    material=x[0]['material']
    assert old['materials'][:material]==new['materials'][:material]
    assert old['materials'][material+1:]==new['materials'][material+1:]
    assert new['materials'][material]==cage['materials'][0]
    assert cage['textures']==new['textures'] and cage['samplers']==new['samplers']
    for i,(p,q) in enumerate(zip(x,y,strict=True)):
        assert p['material']==q['material']
        compare_targets(old,a,p,new,b,q)
        assert q['attributes'].keys()==p['attributes'].keys()-({'COLOR_0'} if i==0 else set())
        for k,index in q['attributes'].items():
            assert accessor(old,a,p['attributes'][k])==accessor(new,b,index),k
        assert accessor(old,a,p['indices'])==accessor(new,b,q['indices'])
    def png(doc,data):
        image,=doc['images'];view=doc['bufferViews'][image['bufferView']]
        assert image['mimeType']=='image/png'
        return data[view['byteOffset']:view['byteOffset']+view['byteLength']]
    pixels=png(new,b);assert pixels==png(cage,c)
    assert len(new['accessors'])==len(old['accessors'])-1
    return {**sample_skin(old,a,x[0],pixels),'unchanged_other_primitives':len(x)-1,'exact_png_bytes':len(pixels)}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('atlas','baked','textured'):parser.add_argument(name)
    args=parser.parse_args();print(json.dumps(verify(args.atlas,args.baked,args.textured)))
