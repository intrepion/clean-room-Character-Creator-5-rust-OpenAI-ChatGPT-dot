import importlib.util
from pathlib import Path
import unittest
spec=importlib.util.spec_from_file_location("verify",Path(__file__).with_name("verify-simulator.py"))
verify=importlib.util.module_from_spec(spec)
spec.loader.exec_module(verify)

def runtime(version,available=True,product="iPhone",kind="iOS"):
    return {"isAvailable":available,"version":version,
            "identifier":f"com.apple.CoreSimulator.SimRuntime.{kind}-{version}",
            "supportedDeviceTypes":[{"productFamily":product,"identifier":f"Phone-{version}"}]}

class PickerTests(unittest.TestCase):
    def test_latest_eligible(self):
        self.assertEqual(verify.choose({"runtimes":[runtime("17.4"),runtime("27.2"),runtime("28.0",False),
            runtime("29.0",product="iPad"),runtime("30.0",kind="tvOS"),runtime("beta")]}),
            ("com.apple.CoreSimulator.SimRuntime.iOS-27.2","Phone-27.2"))
    def test_no_runtime(self):
        with self.assertRaises(RuntimeError):
            verify.choose({"runtimes":[runtime("16.4"),runtime("27.2",False)]})
