import unittest
import numpy as np
from skin_roughness import roughness


class SkinRoughness(unittest.TestCase):
    def test_shape_range_and_exact_duplication(self):
        rng=np.random.default_rng(123)
        p=rng.uniform([-1,0,-.2],[1,1.9,.2],(1000,3))
        values=roughness(p)
        self.assertGreater(np.ptp(values),.02)
        self.assertGreaterEqual(values.min(),.53)
        self.assertLessEqual(values.max(),.73)
        ids=np.array([0,100,0,1,100])
        np.testing.assert_array_equal(roughness(p[ids]),values[ids])

    def test_neutral_material_region_differs_from_nose(self):
        values=roughness([[0,1.63,.13],[0,1.10,.12]])
        self.assertLess(values[0],values[1]-.02)

    def test_rejects_nonfinite_or_wrong_dimension(self):
        for p in ([1,2,3],[[1,2]],[[0,0,np.nan]]):
            with self.assertRaises(ValueError):roughness(p)


if __name__=='__main__':unittest.main()
