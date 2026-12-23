import unittest
import numpy as np
from render_character_texture import dielectric_highlight,sample_roughness


class RoughnessStudy(unittest.TestCase):
    def test_aligned_normal_is_brighter_for_smoother_surface(self):
        n=np.array([[0.,0.,1.],[0.,0.,1.]])
        s=dielectric_highlight(n,np.array([0.,0.,1.]),np.array([.3,.7]))
        self.assertGreater(s[0],s[1])
        self.assertGreater(s[1],0.)

    def test_hidden_normal_has_no_highlight(self):
        n=np.array([[0.,0.,-1.],[1.,0.,0.]])
        np.testing.assert_array_equal(dielectric_highlight(n,np.array([0.,0.,1.]),np.array([.6,.6])),[0.,0.])

    def test_metallic_roughness_samples_linear_green(self):
        img=np.zeros((2,2,4),dtype=np.uint8);img[:,:,3]=255;img[:,:,1]=128
        uv=np.array([[.5,.5],[.5,.5],[.5,.5]])
        r=sample_roughness(img,uv,np.array([[1.,0.,0.]]),.5)
        self.assertAlmostEqual(r[0],64/255.)


if __name__=='__main__':unittest.main()
