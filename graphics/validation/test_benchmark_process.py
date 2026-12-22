"""Exercise the process runner's output, overwrite and failure contracts."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class BenchmarkProcessTest(unittest.TestCase):
    def test_report_and_nonoverwrite(self):
        script = Path(__file__).with_name("benchmark_process.py")
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "run"
            cmd = [sys.executable, str(script), "/bin/true", str(target)]
            subprocess.run(cmd, check=True)
            data = json.loads((target / "process.json").read_text())
            self.assertGreater(data["binary_bytes"], 0)
            self.assertGreater(data["peak_rss_kib"], 0)
            self.assertGreaterEqual(data["user_cpu_seconds"], 0)
            original = (target / "process.json").read_bytes()
            self.assertNotEqual(subprocess.run(cmd, capture_output=True).returncode, 0)
            self.assertEqual((target / "process.json").read_bytes(), original)

    def test_failed_process_does_not_report_success(self):
        script = Path(__file__).with_name("benchmark_process.py")
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "run"
            result = subprocess.run(
                [sys.executable, str(script), "/bin/false", str(target)],
                capture_output=True,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse((target / "process.json").exists())


if __name__ == "__main__":
    unittest.main()
