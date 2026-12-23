"""Geometry fixtures for safe cut-surface paint transfer."""
import unittest
import numpy as np
from transfer_skin_atlas import transfer_coordinates,transfer_triangles


class TransferSkinAtlas(unittest.TestCase):
    def setUp(self):
        self.pos=np.array([[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],dtype=np.float32)
        self.uv=self.pos[:,:2].copy()
        self.indices=np.array([[0,1,2],[0,2,3]])
        self.scene=np.concatenate([self.pos,[[.5,.5,0.]]]).astype(np.float32)
        self.scene_uv=self.scene[:,:2].copy()
        self.cut=np.array([[0,1,4],[4,1,2],[0,4,3],[4,2,3]])
        # Two disjoint paint islands along the original shared diagonal.
        self.paint_uv=np.array([[.1,.1],[.4,.1],[.4,.4],[.6,.6],[.9,.9],[.6,.9]],dtype=np.float32)
        self.paint_idx=np.array([[0,1,2],[3,4,5]])

    def match(self):
        return transfer_triangles(self.pos,self.uv,self.indices,self.scene,self.scene_uv,self.cut)

    def test_split_edge_preserves_source_and_paint_seam(self):
        ids,bary=self.match()
        np.testing.assert_array_equal(ids,[0,0,1,1])
        np.testing.assert_allclose(bary@self.pos[self.indices[ids]],self.scene[self.cut])
        source,uv,idx=transfer_coordinates(self.cut,ids,bary,self.paint_idx,self.paint_uv)
        np.testing.assert_array_equal(source[idx].reshape(-1,3),self.cut)
        self.assertEqual(len(source),8)
        np.testing.assert_allclose(uv[source==4],[[.25,.25],[.75,.75]])

    def test_reject_displaced_or_wrong_semantic_mesh(self):
        self.scene[4,2]=.01
        with self.assertRaises(ValueError):self.match()
        self.scene[4,2]=0
        self.scene_uv[4,0]+=.1
        with self.assertRaises(ValueError):self.match()

    def test_reject_reversed_triangle_and_degenerate_source(self):
        self.cut[0]=self.cut[0,::-1]
        with self.assertRaises(ValueError):self.match()
        self.cut[0]=self.cut[0,::-1]
        self.pos[2]=self.pos[1]
        with self.assertRaises(ValueError):self.match()

    def test_reject_bad_atlas_winding(self):
        ids,bary=self.match()
        with self.assertRaises(ValueError):
            transfer_coordinates(self.cut,ids,bary,self.paint_idx,self.paint_uv[:,::-1])

    def test_empty_or_nonfinite_inputs(self):
        self.scene[4,0]=np.nan
        with self.assertRaises(ValueError):self.match()
        self.scene[4,0]=.5
        self.cut=np.empty((0,3),dtype=int)
        with self.assertRaises(ValueError):self.match()


if __name__=='__main__':unittest.main()
