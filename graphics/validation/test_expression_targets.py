"""Test implicit-zero targets and strict expression metadata preservation."""
import copy
import unittest
from expression_targets import check_expression,compare_targets,is_expression,NAMES


def fixture(count):
    accessors=[{'componentType':5126,'count':count,'type':'VEC3'}]
    targets=[]
    for _ in NAMES:
        targets.append({'POSITION':len(accessors),'NORMAL':len(accessors)+1})
        accessors.extend([{'type':'VEC3','count':count,'componentType':5126,'min':[0.,0.,0.],'max':[0.,0.,0.]},
                          {'type':'VEC3','count':count,'componentType':5126}])
    primitive={'attributes':{'POSITION':0},'targets':targets}
    return {'accessors':accessors,'meshes':[{'weights':[0,0,0],'extras':{'targetNames':NAMES.copy()},'primitives':[primitive]}]}


class ExpressionTargets(unittest.TestCase):
    def test_implicit_zero_resize(self):
        a=fixture(4);b=fixture(7)
        check_expression(a);check_expression(b)
        self.assertTrue(is_expression(a))
        compare_targets(a,b'',a['meshes'][0]['primitives'][0],b,b'',b['meshes'][0]['primitives'][0],skin=True)
        with self.assertRaises(AssertionError):
            compare_targets(a,b'',a['meshes'][0]['primitives'][0],b,b'',b['meshes'][0]['primitives'][0])

    def test_invalid_metadata_rejected(self):
        a=fixture(4);a['meshes'][0]['extras']['targetNames'].reverse()
        with self.assertRaises(ValueError):check_expression(a)
        a=fixture(4);a['accessors'][1]['count']=3
        with self.assertRaises(ValueError):check_expression(a)
        a=fixture(4);a['accessors'][1]['sparse']={}
        with self.assertRaises(ValueError):check_expression(a)

    def test_zero_delta_metadata_not_silently_lost(self):
        a=fixture(4);b=copy.deepcopy(a)
        b['accessors'][1]['max']=[.5,0,0]
        with self.assertRaises(AssertionError):
            compare_targets(a,b'',a['meshes'][0]['primitives'][0],b,b'',b['meshes'][0]['primitives'][0],skin=True)


if __name__=='__main__':unittest.main()
