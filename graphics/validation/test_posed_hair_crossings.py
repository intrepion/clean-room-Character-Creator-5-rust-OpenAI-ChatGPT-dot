"""Synthetic hair/body strict contact and crop regressions."""
import unittest
import numpy as np
from posed_hair_crossings import hair_crossings

class HairCrossings(unittest.TestCase):
    def test_hair_contact_and_self_crossing(self):
        skin=np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]])
        hair=np.array([[.25,.25,-1.],[.25,.25,1.],[.75,.25,1.]])
        tri=np.array([[0,1,2]])
        counts,_=hair_crossings(skin,tri,hair,tri)
        self.assertEqual(counts,{'Skin palette × Original sculpted hair':1})
        counts,_=hair_crossings(skin+10,tri,np.concatenate([skin,hair]),np.array([[0,1,2],[3,4,5]]))
        self.assertEqual(counts,{'Original sculpted hair × Original sculpted hair':1})
        counts,_=hair_crossings(skin,tri,hair+3,tri)
        self.assertEqual(counts,{})

if __name__=='__main__':
    unittest.main()
