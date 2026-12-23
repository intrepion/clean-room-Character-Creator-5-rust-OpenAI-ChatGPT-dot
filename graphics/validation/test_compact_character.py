import io
import tempfile
import unittest
from pathlib import Path
import numpy as np
from PIL import Image
from attach_skin_mottling import encode_png_exact
from compact_character_textures import compact


class CompactCharacter(unittest.TestCase):
    def test_non_original_input_rejected_before_output(self):
        import struct,json
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);src=root/'input.glb';out=root/'output.glb'
            payload=json.dumps({'asset':{'generator':'Unknown editor'}}).encode()
            payload+=b' '*((-len(payload))%4)
            src.write_bytes(struct.pack('<4sII',b'glTF',2,20+len(payload))+struct.pack('<I4s',len(payload),b'JSON')+payload)
            with self.assertRaises(ValueError):compact(src,out)
            self.assertFalse(out.exists())

    def test_indexed_png_preserves_alpha(self):
        pixels=np.zeros((32,32,4),dtype=np.uint8);pixels[:16,:,1]=170;pixels[:16,:,3]=255
        packed=encode_png_exact(pixels)
        np.testing.assert_array_equal(np.asarray(Image.open(io.BytesIO(packed)).convert('RGBA')),pixels)

    def test_small_repeated_png_no_overwrite_when_no_savings(self):
        import struct,json
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);src=root/'input.glb';out=root/'output.glb'
            rgba=np.zeros((8,8,4),dtype=np.uint8)
            raw=encode_png_exact(rgba)
            doc={'asset':{'generator':'Formwright experimental textured pilot'},'buffers':[{'byteLength':len(raw)}],'bufferViews':[{'buffer':0,'byteOffset':0,'byteLength':len(raw)}],'images':[{'bufferView':0,'mimeType':'image/png'}]}
            payload=json.dumps(doc,separators=(',',':')).encode();payload+=b' '*((-len(payload))%4)
            binary=raw+bytes((-len(raw))%4)
            src.write_bytes(struct.pack('<4sII',b'glTF',2,28+len(payload)+len(binary))+struct.pack('<I4s',len(payload),b'JSON')+payload+struct.pack('<I4s',len(binary),b'BIN\0')+binary)
            with self.assertRaisesRegex(ValueError,'no net GLB size savings'):compact(src,out)
            self.assertFalse(out.exists())


if __name__=='__main__':unittest.main()
