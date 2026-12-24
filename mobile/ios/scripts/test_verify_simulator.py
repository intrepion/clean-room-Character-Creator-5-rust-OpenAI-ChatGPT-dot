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

class BootReadinessTests(unittest.TestCase):
    def setup_mocks(self, timeout_boot=False, shutdown_error=False):
        import json
        import subprocess
        from types import SimpleNamespace
        from unittest.mock import patch
        calls=[]
        result=lambda text="": SimpleNamespace(stdout=text,returncode=0)
        def sim(*args,**kwargs):
            calls.append((args,kwargs))
            if args==("list","runtimes","-j"):
                return result(json.dumps({"runtimes":[runtime("27.2")]}))
            if args[0]=="create": return result("owned-phone\n")
            if args[0]=="bootstatus" and timeout_boot:
                raise subprocess.TimeoutExpired(args, kwargs["timeout"])
            if args==("list","devices","-j"):
                return result(json.dumps({"devices":{"runtime":[{"udid":"owned-phone","state":"Booted"}]}}))
            if args[0]=="shutdown" and shutdown_error:
                raise subprocess.TimeoutExpired(args,40)
            return result()
        self.addCleanup(patch.stopall)
        patch.object(verify,"sim",side_effect=sim).start()
        command=patch.object(verify,"command",return_value=result()).start()
        patch.object(verify.time,"sleep").start()
        return calls,command

    def test_readiness_then_actual_install_launch_and_sampler(self):
        calls,command=self.setup_mocks()
        verify.verify(Path("/exact/Formwright.app"))
        self.assertIn((("bootstatus","owned-phone","-b"),{"timeout":360}),calls)
        names=[a[0] for a,k in calls]
        self.assertLess(names.index("bootstatus"), names.index("install"))
        self.assertLess(names.index("install"), names.index("launch"))
        self.assertLess(names.index("launch"), names.index("io"))
        self.assertEqual(command.call_count,2) # build and actual pixel sampler
        self.assertEqual(names[-2:],["shutdown","delete"])

    def test_boot_timeout_fails_closed_with_owned_state_and_cleanup(self):
        import subprocess
        calls,command=self.setup_mocks(timeout_boot=True,shutdown_error=True)
        with self.assertRaises(subprocess.TimeoutExpired) as err:
            verify.verify(Path("/exact/Formwright.app"))
        self.assertEqual(err.exception.timeout,360)
        self.assertIn((("list","devices","-j"),{"capture":True,"timeout":20}),calls)
        self.assertNotIn("install",[a[0] for a,k in calls])
        self.assertNotIn("launch",[a[0] for a,k in calls])
        self.assertEqual(command.call_count,1) # sampler build only
        self.assertEqual([a[0] for a,k in calls][-2:],["shutdown","delete"])

    def test_no_valid_pixels_exhausts_existing_eight_frame_budget(self):
        from types import SimpleNamespace
        calls,command=self.setup_mocks()
        command.side_effect=[SimpleNamespace(returncode=0)]+[SimpleNamespace(returncode=1)]*8
        with self.assertRaisesRegex(RuntimeError,"No valid rendered character frame"):
            verify.verify(Path("/exact/Formwright.app"))
        self.assertEqual(sum(a[0]=="io" for a,k in calls),8)
        self.assertEqual(command.call_count,9)
        self.assertEqual([a[0] for a,k in calls][-2:],["shutdown","delete"])

    def test_cleanup_error_on_otherwise_passed_run_is_not_hidden(self):
        import subprocess
        calls,_=self.setup_mocks(shutdown_error=True)
        with self.assertRaises(subprocess.TimeoutExpired):
            verify.verify(Path("/exact/Formwright.app"))
        self.assertEqual([a[0] for a,k in calls][-2:],["shutdown","delete"])

class RuntimeCatalogTests(unittest.TestCase):
    def test_read_only_timeout_retries_before_selecting_any_device(self):
        import json
        import subprocess
        from types import SimpleNamespace
        from unittest.mock import patch
        catalog={"runtimes":[runtime("27.2")]}
        with patch.object(verify, "sim", side_effect=[
            subprocess.TimeoutExpired(("list","runtimes","-j"),40),
            SimpleNamespace(stdout=json.dumps(catalog)),
        ]) as sim, patch.object(verify.time,"sleep") as sleep:
            self.assertEqual(verify.runtime_catalog(),catalog)
            self.assertEqual([c.args for c in sim.call_args_list],[("list","runtimes","-j")]*2)
            self.assertEqual([c.kwargs["timeout"] for c in sim.call_args_list],[40,60])
            self.assertEqual([c.kwargs["capture"] for c in sim.call_args_list],[True,True])
            sleep.assert_called_once_with(2)

    def test_repeated_catalog_timeout_fails_before_create_or_install(self):
        import subprocess
        from unittest.mock import patch
        with patch.object(verify,"sim",side_effect=subprocess.TimeoutExpired(("list","runtimes","-j"),60)) as sim, patch.object(verify.time,"sleep"), patch.object(verify,"command") as command:
            with self.assertRaises(subprocess.TimeoutExpired):
                verify.verify(Path("/exact/Formwright.app"))
            self.assertEqual([c.args for c in sim.call_args_list],[("list","runtimes","-j")]*2)
            command.assert_not_called()

    def test_malformed_catalog_is_not_retried_or_used(self):
        import json
        from types import SimpleNamespace
        from unittest.mock import patch
        with patch.object(verify,"sim",return_value=SimpleNamespace(stdout="invalid JSON")) as sim, patch.object(verify,"command") as command:
            with self.assertRaises(json.JSONDecodeError):
                verify.verify(Path("/exact/Formwright.app"))
            sim.assert_called_once()
            command.assert_not_called()
