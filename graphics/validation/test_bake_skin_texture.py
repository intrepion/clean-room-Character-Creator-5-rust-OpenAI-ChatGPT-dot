"""Synthetic linear pigment, raster and chart-padding tests."""
import unittest
import numpy as np
from bake_skin_texture import (dilate,linear_to_srgb,rasterize,
                               seed_vertex_footprints,srgb_to_linear)


class SkinBake(unittest.TestCase):
    def test_standard_srgb_roundtrip_and_midgray(self):
        values=np.array([0.,.0031308,.18,.5,1.])
        self.assertTrue(np.allclose(srgb_to_linear(linear_to_srgb(values)),values,atol=1e-8))
        self.assertAlmostEqual(float(linear_to_srgb(np.array([.18]))[0]),.4613561295)

    def test_raster_interpolates_linear_pigment(self):
        uv=np.array([[.25,.25],[.75,.25],[.25,.75]])
        idx=np.array([[0,1,2]]);colors=np.eye(3)
        image,mask,empty=rasterize(uv,idx,colors,size=16)
        self.assertEqual(empty,0);self.assertTrue(mask[4,4]);self.assertFalse(mask[0,0])
        self.assertTrue(np.allclose(image[4,4],[.875,.0625,.0625]))
        with self.assertRaises(ValueError):rasterize(uv,idx[:,::-1],colors,size=16)

    def test_vertex_seed_and_padding_preserve_interior(self):
        image=np.zeros((8,8,3),dtype=np.float32);mask=np.zeros((8,8),dtype=bool)
        uv=np.array([[.5,.5]]);color=np.array([[.1,.2,.3]])
        image[3,3]=[.8,.7,.6];mask[3,3]=True
        count=seed_vertex_footprints(image,mask,uv,color);self.assertEqual(count,3)
        self.assertTrue(np.allclose(image[3,3],[.8,.7,.6]));self.assertTrue(np.allclose(image[4,4],color[0]))
        before=image.copy();initial=mask.copy();image,mask=dilate(image,mask,padding=1)
        self.assertEqual(mask.sum(),16);self.assertTrue(np.array_equal(image[initial],before[initial]));self.assertFalse(mask[0,0])


if __name__=='__main__':unittest.main()
