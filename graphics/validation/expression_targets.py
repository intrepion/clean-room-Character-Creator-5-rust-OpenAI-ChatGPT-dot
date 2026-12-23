"""Explicit support for the original expression rig's implicit-zero accessors."""
from compare_added_toenails import accessor

NAMES=['Eyes open','Eyes closed','Alert']


def is_expression(doc):
    mesh,=doc['meshes']
    return bool(mesh.get('weights') or mesh.get('extras',{}).get('targetNames') or any('targets' in p for p in mesh['primitives']))


def check_expression(doc):
    mesh,=doc['meshes']
    if mesh.get('extras',{}).get('targetNames')!=NAMES or mesh.get('weights')!=[0,0,0]:
        raise ValueError('unsupported expression target names or weights')
    for p in mesh['primitives']:
        if len(p.get('targets',[]))!=len(NAMES):
            raise ValueError('unexpected expression target count')
        count=doc['accessors'][p['attributes']['POSITION']]['count']
        for t in p['targets']:
            if set(t)!= {'POSITION','NORMAL'}:
                raise ValueError('unexpected expression target attributes')
            for i in t.values():
                a=doc['accessors'][i]
                if (a['componentType'],a['type'],a['count'])!=(5126,'VEC3',count) or 'sparse' in a:
                    raise ValueError('unexpected expression delta layout')


def compare_targets(old,a,x,new,b,y,skin=False):
    for left,right in zip(x.get('targets',[]),y.get('targets',[]),strict=True):
        assert left.keys()==right.keys()
        for key,i in left.items():
            j=right[key];u=old['accessors'][i];v=new['accessors'][j]
            if skin:
                assert 'bufferView' not in u and 'bufferView' not in v
                assert {k:z for k,z in u.items() if k!='count'}=={k:z for k,z in v.items() if k!='count'}
                assert u['count']==old['accessors'][x['attributes']['POSITION']]['count']
                assert v['count']==new['accessors'][y['attributes']['POSITION']]['count']
            elif 'bufferView' in u:
                assert accessor(old,a,i)==accessor(new,b,j)
            else:
                assert u==v
