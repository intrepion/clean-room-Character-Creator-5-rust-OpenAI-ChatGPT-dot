"""Analytic tests of the independent matrix reconstruction."""
import unittest
import numpy as np
from verify_textured_rig_pose import rotation


class TexturedRigPose(unittest.TestCase):
    def test_rotation_identity(self):
        np.testing.assert_array_equal(rotation([0,0,0,1]),np.eye(3))

    def test_rotation_quarter_turn_positive_and_negative(self):
        half=np.sqrt(.5)
        r=rotation([0,0,half,half])
        np.testing.assert_allclose(r@np.array([1,0,0]),[0,1,0],atol=1e-14)
        np.testing.assert_allclose(r.T@np.array([0,1,0]),[1,0,0],atol=1e-14)
        np.testing.assert_allclose(r.T@r,np.eye(3),atol=1e-14)

    def test_bad_rotation_is_rejected(self):
        with self.assertRaises(AssertionError):rotation([0,0,0,0])


if __name__=='__main__':unittest.main()
