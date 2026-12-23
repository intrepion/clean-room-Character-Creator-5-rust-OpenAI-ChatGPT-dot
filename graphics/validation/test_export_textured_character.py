"""Transaction contract for the one-command optional textured GLB export."""
import os
import tempfile
import unittest
from pathlib import Path

from export_textured_character import export_project


class ExportProjectTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.source = self.root / 'original project.formwright'
        self.source.write_bytes(b'original project')
        self.output = self.root / 'my character.glb'

    def fake_build(self, snapshot, scratch, kind, finish, compact):
        self.assertEqual(snapshot.read_bytes(), b'original project')
        self.assertEqual(snapshot.parent, scratch)
        self.assertEqual((kind, finish, compact), ('rigged', 'roughness', True))
        result = scratch / 'validated.glb'
        result.write_bytes(b'glTF verified')
        return result, {'compacted': True}

    def export(self, build=None):
        return export_project(self.source, self.output, 'rigged', 'roughness', True,
                              build=build or self.fake_build)

    def test_publish_verified_snapshot(self):
        result = self.export()
        self.assertEqual(self.output.read_bytes(), b'glTF verified')
        self.assertEqual(self.source.read_bytes(), b'original project')
        self.assertTrue(result['compacted'])
        self.assertEqual(result['bytes'], len(b'glTF verified'))
        self.assertEqual(len(result['project_sha256']), 64)
        self.assertEqual(len(result['glb_sha256']), 64)
        self.assertEqual(set(self.root.iterdir()), {self.source, self.output})

    def test_never_overwrite_existing_output(self):
        self.output.write_bytes(b'previous export')
        with self.assertRaises(FileExistsError):
            self.export(lambda *args: self.fail('must not build'))
        self.assertEqual(self.output.read_bytes(), b'previous export')

    def test_racing_publisher_wins(self):
        def race(*args):
            result = self.fake_build(*args)
            self.output.write_bytes(b'other publisher')
            return result
        with self.assertRaises(FileExistsError):
            self.export(race)
        self.assertEqual(self.output.read_bytes(), b'other publisher')
        self.assertEqual(self.source.read_bytes(), b'original project')
        self.assertEqual(set(self.root.iterdir()), {self.source, self.output})

    def test_failed_build_leaves_no_partial_file(self):
        def fail(snapshot, scratch, *args):
            (scratch / 'partial.glb').write_bytes(b'partial')
            raise ValueError('incompatible atlas')
        with self.assertRaisesRegex(ValueError, 'incompatible atlas'):
            self.export(fail)
        self.assertFalse(os.path.lexists(self.output))
        self.assertEqual(set(self.root.iterdir()), {self.source})

    def test_output_is_not_in_scratch(self):
        with self.assertRaises(ValueError):
            self.export(lambda *args: (self.source, {}))
        self.assertFalse(self.output.exists())

    def test_missing_parent_and_wrong_extension(self):
        for output in (self.root / 'missing' / 'out.glb', self.root / 'out.txt'):
            with self.assertRaises((ValueError, FileNotFoundError)):
                export_project(self.source, output, 'rigged', 'roughness', True,
                               build=lambda *args: self.fail('must not build'))

    @unittest.skipUnless(hasattr(os, 'symlink'), 'symlink not supported')
    def test_broken_symlink_is_not_replaced(self):
        try:
            self.output.symlink_to(self.root / 'missing')
        except OSError as error:
            self.skipTest(str(error))
        with self.assertRaises(FileExistsError):
            self.export(lambda *args: self.fail('must not build'))
        self.assertTrue(self.output.is_symlink())


if __name__ == '__main__':
    unittest.main()
