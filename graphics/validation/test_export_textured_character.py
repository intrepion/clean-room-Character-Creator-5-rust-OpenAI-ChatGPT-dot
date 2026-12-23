"""Transaction contract for the one-command optional textured GLB export."""
import os
import tempfile
import unittest
from unittest.mock import Mock, call, patch
from pathlib import Path

from export_textured_character import build_pipeline, export_project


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

    def test_combined_finish_publishes_verified_snapshot(self):
        def combined(snapshot, scratch, kind, finish, compact):
            self.assertEqual(snapshot.read_bytes(), b'original project')
            self.assertEqual((kind, finish, compact), ('expression', 'combined', True))
            result = scratch / 'combined.glb'
            result.write_bytes(b'glTF combined verified')
            return result, {'compacted': True}

        receipt = export_project(self.source, self.output, 'expression', 'combined', True,
                                 build=combined)
        self.assertEqual(receipt['finish'], 'combined')
        self.assertEqual(self.output.read_bytes(), b'glTF combined verified')
        self.assertEqual(self.source.read_bytes(), b'original project')

    def test_combined_finish_failure_never_publishes_pigment_only(self):
        def fail(snapshot, scratch, *args):
            (scratch / 'pigment-only.glb').write_bytes(b'glTF intermediate')
            raise ValueError('roughness verification failed')
        with self.assertRaisesRegex(ValueError, 'roughness verification failed'):
            export_project(self.source, self.output, 'rigged', 'combined', False, build=fail)
        self.assertFalse(self.output.exists())
        self.assertEqual(set(self.root.iterdir()), {self.source})

    def test_combined_finish_validates_both_stages_before_publication(self):
        names = ('paint_atlas', 'bake_skin_texture', 'verify_baked_skin',
                 'transfer_skin_atlas', 'verify_character_atlas',
                 'attach_character_skin', 'verify_textured_character',
                 'compact_character_textures', 'verify_compact_character',
                 'skin_mottling', 'attach_skin_mottling', 'verify_skin_mottling',
                 'skin_roughness', 'attach_skin_roughness',
                 'verify_character_roughness')
        modules = {name: Mock() for name in names}
        order = Mock()
        for module, method, label in (
            ('skin_mottling', 'bake', 'bake_pigment'),
            ('verify_skin_mottling', 'verify_field', 'verify_field'),
            ('attach_skin_mottling', 'attach', 'attach_pigment'),
            ('verify_skin_mottling', 'verify_character', 'verify_pigment'),
            ('skin_roughness', 'bake', 'bake_roughness'),
            ('attach_skin_roughness', 'attach_pigmented', 'attach_combined'),
            ('verify_character_roughness', 'verify', 'verify_roughness'),
        ):
            order.attach_mock(getattr(modules[module], method), label)
        with patch.dict('sys.modules', modules), \
                patch('export_textured_character.rust_export'), \
                patch('export_textured_character.subprocess.run') as process:
            result, details = build_pipeline(self.source, self.root, 'static',
                                             'combined', False)
        canonical = self.root / 'canonical-paint.glb'
        cage = self.root / 'paint-tinted.glb'
        atlas = self.root / 'character-atlas.glb'
        baked = self.root / 'paint-baked.glb'
        base = self.root / 'character-textured.glb'
        field = self.root / 'pigment-field.npz'
        pigmented = self.root / 'character-pigment.glb'
        roughness = self.root / 'roughness.png'
        self.assertEqual(result, self.root / 'character-combined.glb')
        self.assertEqual(details, {'compacted': False})
        self.assertEqual(order.mock_calls, [
            call.bake_pigment(canonical, field),
            call.verify_field(canonical, field),
            call.attach_pigment(canonical, cage, field, atlas, baked, base, pigmented),
            call.verify_pigment(base, pigmented, canonical, field),
            call.bake_roughness(canonical, roughness),
            call.attach_combined(canonical, cage, roughness, atlas, baked, base,
                                 field, pigmented, result),
            call.verify_roughness(pigmented, result, roughness),
        ])
        modules['attach_skin_roughness'].attach.assert_not_called()
        self.assertEqual(process.call_args.args[0][-1], str(result))
        self.assertTrue(process.call_args.kwargs['check'])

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
