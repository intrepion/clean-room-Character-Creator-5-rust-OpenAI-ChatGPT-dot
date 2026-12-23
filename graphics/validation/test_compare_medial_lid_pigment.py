"""Small independent fixtures for the byte-level eyelid regression comparator."""
import json
from pathlib import Path
import struct
import tempfile
import unittest

from compare_medial_lid_pigment import compare


class MedialLidComparison(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.root = Path(self.folder.name)
        uv = [(0, 0), (.5, 0), (0, 1), (1, 0),
              (.5, 0), (0, 0), (.5, 1), (1, 0)]
        self.uv = b"".join(struct.pack("<2f", *x) for x in uv)
        self.colors = bytearray([230, 220, 210, 255] * len(uv))
        self.before = self.write("before.glb", self.colors)
        self.changed = bytearray(self.colors)
        for index in (0, 3, 4):
            self.changed[index * 4 + 1:index * 4 + 3] = bytes([200, 180])

    def write(self, name, colors, unrelated=b"ABCD"):
        binary = bytes(colors) + self.uv + unrelated
        document = {
            "materials": [{"name": "Eyelid skin"}],
            "meshes": [{"primitives": [{"material": 0, "attributes": {
                "COLOR_0": 0, "TEXCOORD_0": 1}}]}],
            "accessors": [
                {"bufferView": 0, "componentType": 5121, "normalized": True,
                 "type": "VEC4", "count": 8},
                {"bufferView": 1, "componentType": 5126, "type": "VEC2", "count": 8},
            ],
            "bufferViews": [
                {"buffer": 0, "byteOffset": 0, "byteLength": 32},
                {"buffer": 0, "byteOffset": 32, "byteLength": 64},
            ],
        }
        payload = json.dumps(document).encode()
        payload += b" " * (-len(payload) % 4)
        glb = (struct.pack("<4sII", b"glTF", 2, 28 + len(payload) + len(binary))
               + struct.pack("<I4s", len(payload), b"JSON") + payload
               + struct.pack("<I4s", len(binary), b"BIN\0") + binary)
        path = self.root / name
        path.write_bytes(glb)
        return path

    def test_bilateral_localized_colors_pass(self):
        self.assertEqual(compare(self.before, self.write("good.glb", self.changed)), [2, 1])

    def test_changes_to_unrelated_binary_fail(self):
        with self.assertRaises(AssertionError):
            compare(self.before, self.write("bad.glb", self.changed, b"ABCE"))

    def test_changes_to_outer_attachment_or_wrong_corner_fail(self):
        for index in (1, 2, 5, 6, 7):
            with self.subTest(index=index):
                colors = bytearray(self.changed)
                colors[index * 4 + 1] -= 1
                with self.assertRaises(AssertionError):
                    compare(self.before, self.write("bad.glb", colors))

    def test_wrong_channels_or_excessive_pigment_fail(self):
        for channel, value in ((0, 229), (1, 180), (2, 150), (3, 254)):
            with self.subTest(channel=channel):
                colors = bytearray(self.changed)
                colors[channel] = value
                with self.assertRaises(AssertionError):
                    compare(self.before, self.write("bad.glb", colors))

    def test_unchanged_or_unilateral_pigment_fails(self):
        for colors in (self.colors, self.changed[:16] + self.colors[16:]):
            with self.assertRaises(AssertionError):
                compare(self.before, self.write("bad.glb", colors))


if __name__ == "__main__":
    unittest.main()
