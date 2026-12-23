import unittest
from check_apk import inspect_headers

def fixture(load_size="0x4000", relro_size="0x2000", align="0x4000", offset="0x0000"):
    return f"""
 LOAD {offset} 0x8000 0x8000 0x1000 {load_size} RW {align}
 GNU_RELRO 0x0 0x8000 0x8000 0x1000 {relro_size} R 0x1
 """

class HeaderTests(unittest.TestCase):
    def test_align_and_no_trailing_writable(self):
        self.assertEqual(inspect_headers(fixture(relro_size="0x4000")), (1,1))
        self.assertEqual(inspect_headers(fixture(load_size="0x2000")), (1,1))
        self.assertEqual(inspect_headers(fixture(load_size="0x8000",relro_size="0x4000")), (1,1))

    def test_reject_trailing_data_and_bad_load(self):
        for text in (fixture(), fixture(align="0x1000"), fixture(align="0x6000"), fixture(offset="0x1000"),
                     fixture(load_size="0x1000"), "", fixture().split("GNU_RELRO")[0]):
            with self.subTest(text=text), self.assertRaises(ValueError):
                inspect_headers(text)

if __name__ == "__main__":
    unittest.main()
