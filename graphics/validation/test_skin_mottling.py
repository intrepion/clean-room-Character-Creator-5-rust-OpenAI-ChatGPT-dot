import io
import unittest
from PIL import Image
from attach_skin_mottling import encode_png_exact
import numpy as np
from skin_mottling import lattice_noise,pigment_factor


class SkinMottling(unittest.TestCase):
    def test_repeat_and_position_order(self):
        rng=np.random.default_rng(23);p=rng.uniform([-1,0,-.2],[1,1.9,.2],(1000,3))
        a=pigment_factor(p)
        np.testing.assert_array_equal(a,pigment_factor(p))
        chosen=[23,8,23,99]
        np.testing.assert_array_equal(a[chosen],pigment_factor(p[chosen]))
        self.assertGreater(np.ptp(a),.02)
        self.assertGreater(a.min(),.95);self.assertLess(a.max(),1.05)

    def test_lattice_boundary_is_continuous(self):
        p=np.array([[.1-.00000001,.2,.3],[.1+.00000001,.2,.3]])
        n=lattice_noise(p,10,42)
        self.assertLess(abs(n[0]-n[1]),1e-8)

    def test_bad_input(self):
        for p in ([1,2,3],[[1,2]],[[0,0,np.nan]]):
            with self.assertRaises(ValueError):pigment_factor(p)

    def test_png_lossless_indexed_or_direct(self):
        rng=np.random.default_rng(8)
        palette=np.array([[x,x//2,255-x,255 if x%2 else 0] for x in range(24)],dtype=np.uint8)
        pixels=palette[rng.integers(0,24,(64,64))]
        raw=encode_png_exact(pixels)
        np.testing.assert_array_equal(np.asarray(Image.open(io.BytesIO(raw)).convert('RGBA')),pixels)
        random=rng.integers(0,256,(30,30,4),dtype=np.uint8)
        raw=encode_png_exact(random)
        np.testing.assert_array_equal(np.asarray(Image.open(io.BytesIO(raw)).convert('RGBA')),random)


if __name__=='__main__':unittest.main()
