"""Independently check every triangle corner of a seam-split paint cage."""
import sys
import numpy as np
from compare_added_toenails import accessor, load


def read(doc,data,idx):
    meta,raw=accessor(doc,data,idx)
    count={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[meta['type']]
    dtype={5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1'}[meta['componentType']]
    return np.frombuffer(raw,dtype=dtype).reshape(-1,count)


def compare(before,after):
    old,a=load(before);new,b=load(after)
    assert new['asset']['generator']=='Formwright experimental paint cage atlas'
    for k in ('materials','nodes','scenes','scene'):assert old[k]==new[k],k
    x,=old['meshes'][0]['primitives'];y,=new['meshes'][0]['primitives']
    for k in ('weights','extras'):assert old['meshes'][0].get(k)==new['meshes'][0].get(k),k
    assert x['material']==y['material'];assert set(y['attributes'])==set(x['attributes'])|{'TEXCOORD_1'}
    ii=read(old,a,x['indices']).ravel();jj=read(new,b,y['indices']).ravel();assert len(ii)==len(jj)
    for attr in x['attributes']:
        u=read(old,a,x['attributes'][attr]);v=read(new,b,y['attributes']['TEXCOORD_1' if attr=='TEXCOORD_0' else attr]);assert np.array_equal(u[ii],v[jj]),attr
    for p,q in zip(x.get('targets',[]),y.get('targets',[]),strict=True):
        assert p.keys()==q.keys()
        for attr in p:assert np.array_equal(read(old,a,p[attr])[ii],read(new,b,q[attr])[jj]),attr
    return len(ii)//3,len(x.get('targets',[]))


if __name__=='__main__':
    if len(sys.argv)!=3:raise SystemExit('compare_paint_cage.py BEFORE AFTER')
    print(compare(*sys.argv[1:]))
