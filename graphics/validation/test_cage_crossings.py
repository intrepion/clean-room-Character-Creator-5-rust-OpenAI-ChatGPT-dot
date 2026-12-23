"""Synthetic fixtures distinguish crossings from contacts."""
import unittest
import numpy as np
from cage_crossings import strict_crossings


class Crossings(unittest.TestCase):
    def test_strict_crossing(self):
        vertices=np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],
                           [.25,.25,-1.],[.25,.25,1.],[.75,.25,1.]])
        self.assertEqual(strict_crossings(vertices, np.array([[0,1,2],[3,4,5]])),[(0,1)])

    def test_parallel_disjoint(self):
        vertices=np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],
                           [.25,.25,.01],[.75,.25,.01],[.25,.75,.01]])
        self.assertEqual(strict_crossings(vertices,np.array([[0,1,2],[3,4,5]])),[])

    def test_shared_vertex_and_coplanar_are_not_reported(self):
        vertices=np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],
                           [0.,0.,0.],[.2,.2,-1.],[.2,.2,1.],
                           [.25,.25,0.],[.75,.25,0.],[.25,.75,0.]])
        self.assertEqual(strict_crossings(vertices,np.array([[0,1,2],[3,4,5]])),[])
        self.assertEqual(strict_crossings(vertices,np.array([[0,1,2],[6,7,8]])),[])

    def test_edge_touch_is_not_interior_crossing(self):
        vertices=np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.],
                           [.2,0.,0.],[.8,0.,0.],[.5,0.,1.]])
        self.assertEqual(strict_crossings(vertices,np.array([[0,1,2],[3,4,5]])),[])

if __name__=='__main__':
    unittest.main()
