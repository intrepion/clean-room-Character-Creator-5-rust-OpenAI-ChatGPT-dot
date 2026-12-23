"""Match the original textured rest cage before attaching it to morph data."""
import tempfile
import unittest
from pathlib import Path
from paint_atlas import export
from attach_baked_skin import check_match
from test_paint_atlas import fixture


class AttachBakedSkin(unittest.TestCase):
    def test_matching_static_and_editable_paint_cages(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);ref=root/'ref.glb';t=root/'t.glb';m=root/'m.glb';tp=root/'tp.glb';mp=root/'mp.glb'
            fixture(ref);fixture(t,tinted=True);fixture(m,morph=True)
            export(ref,t,tp);export(ref,m,mp)
            doc,_=check_match(tp,mp);self.assertEqual(len(doc['meshes'][0]['primitives'][0]['targets']),1)
            with self.assertRaises(ValueError):check_match(mp,tp)
            with self.assertRaises(ValueError):check_match(tp,tp)
            with self.assertRaises(ValueError):check_match(t,mp)


if __name__=='__main__':unittest.main()
