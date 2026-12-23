"""Synthetic tests for strict overlap, packing and opt-in cage export."""
import json
import struct
import tempfile
import unittest
from pathlib import Path

import numpy as np

from paint_atlas import chart_mesh, export, overlap, pack
from audit_paint_atlas import audit, intersection_area
from compare_paint_cage import compare


def fixture(path, *, morph=False, changed_indices=False, tinted=False):
    pos=np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],[1.,1.,0.]],dtype='<f4')
    normal=np.repeat(np.array([[0.,0.,1.]],dtype='<f4'),4,axis=0)
    uv=np.array([[0.,0.],[1.,0.],[0.,1.],[1.,1.]],dtype='<f4')
    idx=np.array([0,1,2,1,3,2] if not changed_indices else [0,1,3,0,3,2],dtype='<u4')
    arrays=[(pos,'VEC3',5126),(normal,'VEC3',5126),(uv,'VEC2',5126),(idx,'SCALAR',5125)]
    if morph:arrays.extend([(pos*.1,'VEC3',5126),(normal*0.,'VEC3',5126)])
    if tinted:arrays.append((np.array([[255,225,211,255],[255,255,255,255],[255,239,221,255],[255,245,230,255]],dtype='u1'),'VEC4',5121))
    binary=bytearray();accessors=[];views=[]
    for array,kind,comp in arrays:
        offset=len(binary);raw=array.tobytes();binary.extend(raw);views.append({'buffer':0,'byteOffset':offset,'byteLength':len(raw)});accessors.append({'bufferView':len(views)-1,'componentType':comp,'count':len(array),'type':kind})
    if tinted:accessors[-1]['normalized']=True
    primitive={'attributes':{'POSITION':0,'NORMAL':1,'TEXCOORD_0':2},'indices':3,'material':0}
    if tinted:primitive['attributes']['COLOR_0']=len(arrays)-1
    mesh={'primitives':[primitive]}
    if morph:primitive['targets']=[{'POSITION':4,'NORMAL':5}];mesh.update(weights=[0],extras={'targetNames':['test']})
    doc={'asset':{'version':'2.0','generator':'Formwright original tinted body cage' if tinted else 'Formwright editable shape cage' if morph else 'Formwright original standing body pilot'},'scene':0,'scenes':[{'nodes':[0]}],'nodes':[{'mesh':0}],'meshes':[mesh],'materials':[{'name':'Skin palette'}],'buffers':[{'byteLength':len(binary)}],'bufferViews':views,'accessors':accessors}
    payload=json.dumps(doc,separators=(',',':')).encode();payload+=b' '*((-len(payload))%4);raw=struct.pack('<4sII',b'glTF',2,28+len(payload)+len(binary))+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary;path.write_bytes(raw)


class PaintAtlas(unittest.TestCase):
    def test_strict_overlap_and_touching(self):
        a=[(0.,0.),(1.,0.),(0.,1.)];b=[(1.,0.),(1.,1.),(0.,1.)];c=[(.1,.1),(.5,.1),(.1,.5)]
        self.assertFalse(overlap(a,b));self.assertTrue(overlap(a,c));self.assertEqual(intersection_area(a,b),0.);self.assertAlmostEqual(intersection_area(a,c),.08)

    def test_chart_growth_and_deterministic_packing(self):
        p=np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],[1.,1.,0.]])
        uv,charts=chart_mesh(p,np.array([[0,1,2],[1,3,2]]));self.assertEqual(len(charts),1)
        packed,scale=pack(uv,charts);again,other=pack(uv,charts);self.assertTrue(np.array_equal(packed,again));self.assertEqual(scale,other)
        self.assertEqual(intersection_area(*packed.tolist()),0.)
        uv,charts=chart_mesh(p,np.array([[0,1,2],[0,1,2]]));self.assertEqual(len(charts),2)
        packed,_=pack(uv,charts);self.assertEqual(intersection_area(*packed.tolist()),0.)

    def test_export_preserves_geometry_targets_and_old_uv_and_refuses_overwrite(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);reference=root/'reference.glb';source=root/'shape.glb';a=root/'a.glb';b=root/'b.glb';bad=root/'bad.glb'
            fixture(reference);fixture(source,morph=True);fixture(bad,changed_indices=True)
            export(reference,source,a);export(reference,source,b);self.assertEqual(a.read_bytes(),b.read_bytes());self.assertEqual(compare(source,a),(2,1));self.assertEqual(audit(a)['strict_overlap_pairs'],0)
            with self.assertRaises(FileExistsError):export(reference,source,a)
            with self.assertRaises(ValueError):export(reference,bad,root/'bad-out.glb')

    def test_tinted_cage_preserves_exact_color_corners(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);reference=root/'reference.glb';source=root/'tinted.glb';output=root/'paint.glb'
            fixture(reference);fixture(source,tinted=True)
            export(reference,source,output);self.assertEqual(compare(source,output),(2,0));self.assertEqual(audit(output)['strict_overlap_pairs'],0)


if __name__=='__main__':unittest.main()
