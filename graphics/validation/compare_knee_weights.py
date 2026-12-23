"""Independently verify that the knee revision changes only knee deformation."""
import struct
import sys
from compare_added_toenails import load
from compare_brow_density import read


def compare(before, after):
    old,a=load(before);new,b=load(after)
    for key in ('materials','nodes','skins','scenes'):
        assert old.get(key)==new.get(key),key
    if 'skins' in old:
        idx=old['skins'][0]['inverseBindMatrices']
        assert read(old,a,idx)==read(new,b,idx)
    changed=set();max_position=0.0;max_normal=0.0
    for x,y in zip(old['meshes'][0]['primitives'],new['meshes'][0]['primitives'],strict=True):
        assert x==y
        assert read(old,a,x['indices'])==read(new,b,y['indices'])
        name=old['materials'][x['material']]['name']
        for group in [x['attributes'],*x.get('targets',[])]:
            for attr,idx in group.items():
                m,v=read(old,a,idx);n,w=read(new,b,idx)
                if (m,v)==(n,w):continue
                assert name in ('Skin palette','Fitted bottoms'),(name,attr)
                assert attr in (('JOINTS_0','WEIGHTS_0') if 'skins' in old else ('POSITION','NORMAL')),(name,attr)
                assert {k:t for k,t in m.items() if k not in ('min','max')}=={k:t for k,t in n.items() if k not in ('min','max')}
                assert v is not None and w is not None
                if attr in ('JOINTS_0','WEIGHTS_0'):
                    fmt='<4H' if attr=='JOINTS_0' else '<4f'
                    pos=read(old,a,x['attributes']['POSITION'])[1]
                    for p,j,k in zip(struct.iter_unpack('<3f',pos),struct.iter_unpack(fmt,v),struct.iter_unpack(fmt,w),strict=True):
                        if j==k:continue
                        assert .30 < p[1] < .86,(name,attr,p)
                        if attr=='JOINTS_0':
                            # A joint ID may disappear from a zero-weight lane,
                            # but the only possible nonzero IDs are ipsilateral leg joints.
                            assert set(j+k)<=({0,7,8,13} if p[0]<0 else {0,9,10,14}),(name,p,j,k)
                else:
                    maximum=max((sum((i-j)**2 for i,j in zip(q,r))**.5 for q,r in zip(struct.iter_unpack('<3f',v),struct.iter_unpack('<3f',w),strict=True)),default=0.0)
                    if attr=='POSITION':
                        assert maximum < .04,(name,maximum)
                        max_position=max(max_position,maximum)
                    else:max_normal=max(max_normal,maximum)
                changed.add((name,attr))
    return sorted(changed),max_position,max_normal


if __name__=='__main__':
    if len(sys.argv)!=3:raise SystemExit('compare_knee_weights.py BEFORE AFTER')
    print(compare(*sys.argv[1:]))
