import contextlib
import io
from pathlib import Path
import tempfile
import unittest
from check_coverage import check


class CoverageGate(unittest.TestCase):
    def test_missing_and_regressed_fail(self):
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            root = Path(directory)
            file = root / "crates/model/src/lib.rs"
            file.parent.mkdir(parents=True)
            file.touch()
            floors = {"crates/model/src/lib.rs": {"lines": [3, 3], "branches": [1, 2]}}
            summary = {"lines": {"covered": 3, "count": 3}, "branches": {"covered": 1, "count": 2}}
            record = {"filename": str(file), "summary": summary}
            check({"data": [{"files": [record]}]}, floors, root)
            with self.assertRaises(ValueError):
                check({"data": [{"files": []}]}, floors, root)
            summary["branches"]["covered"] = 0
            with self.assertRaises(ValueError):
                check({"data": [{"files": [record]}]}, floors, root)
            summary["branches"]["covered"] = 1
            with self.assertRaises(ValueError):
                check({"data": [{"files": [record, record]}]}, floors, root)
            with self.assertRaises(ValueError):
                check({"data": [{"files": [record]}]}, {}, root)


if __name__ == "__main__":
    unittest.main()
