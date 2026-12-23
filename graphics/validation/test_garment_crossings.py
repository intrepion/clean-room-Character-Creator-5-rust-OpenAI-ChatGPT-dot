"""Synthetic cross-part and same-part attribution and layout failures."""
import copy
import unittest

import numpy as np

from posed_garment_crossings import part_crossings, read_part
from test_posed_skin_crossings import fixture


class GarmentCrossings(unittest.TestCase):
    def test_cross_part_and_self_crossings(self):
        a = np.array([[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]])
        b = np.array([[.25,.25,-1.],[.25,.25,1.],[.75,.25,1.]])
        triangle = np.array([[0,1,2]])
        far = a + [3.,3.,3.]
        counts, examples = part_crossings([
            ('skin', a, triangle), ('top', b, triangle), ('bottom', far, triangle)])
        self.assertEqual(counts, {'skin × top': 1})
        self.assertEqual(examples['skin × top'][0]['triangles'], [0,1])
        counts, _ = part_crossings([
            ('skin', np.concatenate([a,b]), np.array([[0,1,2],[3,4,5]])),
            ('top', far, triangle)])
        self.assertEqual(counts, {'skin × skin': 1})

    def test_reads_original_baked_parts_and_rejects_invalid_layout(self):
        for kind in [5123,5125]:
            doc, data = fixture(kind)
            positions, indices = read_part(doc, data, 'Skin palette')
            self.assertEqual(positions.shape,(6,3))
            self.assertEqual(indices.shape,(2,3))
            for update in [lambda d: d.update(skins=[{}]),
                           lambda d: d['asset'].update(generator='rest cage'),
                           lambda d: d['meshes'][0]['primitives'][1].update(targets=[{}]),
                           lambda d: d['accessors'][0].update(type='VEC2'),
                           lambda d: d['accessors'][1].update(componentType=5126),
                           lambda d: d['accessors'][1].update(count=3)]:
                changed=copy.deepcopy(doc)
                update(changed)
                with self.assertRaises(ValueError):
                    read_part(changed,data,'Skin palette')


if __name__ == '__main__':
    unittest.main()
