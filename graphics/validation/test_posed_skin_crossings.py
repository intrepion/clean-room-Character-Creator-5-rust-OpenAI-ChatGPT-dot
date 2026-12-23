"""Ensure the diagnostic selects just baked skin and rejects other exports."""
import copy
import unittest

import numpy as np

from cage_crossings import strict_crossings
from posed_skin_crossings import read_skin


def fixture(index_type=5123):
    position = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0],
                         [.25, .25, -1], [.25, .25, 1], [.75, .25, 1]], dtype='<f4').tobytes()
    index = np.array([0, 1, 2, 3, 4, 5], dtype='<u2' if index_type == 5123 else '<u4').tobytes()
    doc = {'asset': {'generator': 'Formwright connected digit pilot'},
           'materials': [{'name': 'Fitted top'}, {'name': 'Skin palette'}],
           'meshes': [{'primitives': [{'material': 0},
                                     {'material': 1, 'attributes': {'POSITION': 0}, 'indices': 1}]}],
           'accessors': [{'bufferView': 0, 'componentType': 5126, 'type': 'VEC3', 'count': 6},
                         {'bufferView': 1, 'componentType': index_type, 'type': 'SCALAR', 'count': 6}],
           'bufferViews': [{'byteOffset': 0, 'byteLength': len(position)},
                           {'byteOffset': len(position), 'byteLength': len(index)}]}
    return doc, position + index


class PosedSkin(unittest.TestCase):
    def test_baked_skin_selected_for_both_index_types(self):
        for index_type in [5123, 5125]:
            doc, data = fixture(index_type)
            p, i = read_skin(doc, data)
            self.assertEqual(strict_crossings(p, i), [(0, 1)])

    def test_rejects_unbaked_and_wrong_layout(self):
        doc, data = fixture()
        for update in [lambda d: d.update(skins=[{}]),
                       lambda d: d['asset'].update(generator='Formwright original standing body pilot'),
                       lambda d: d['meshes'][0]['primitives'][1].update(targets=[{}]),
                       lambda d: d['accessors'][0].update(type='VEC2'),
                       lambda d: d['accessors'][1].update(componentType=5126),
                       lambda d: d['accessors'][1].update(count=3)]:
            modified = copy.deepcopy(doc)
            update(modified)
            with self.assertRaises(ValueError):
                read_skin(modified, data)


if __name__ == '__main__':
    unittest.main()
