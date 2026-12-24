"""Launch the exact test app on a new, owned simulator and inspect pixels."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

def command(*args, timeout=40, capture=False, check=True):
    return subprocess.run(args,timeout=timeout,text=True,capture_output=capture,check=check)

def sim(*args, **kwargs):
    return command("xcrun","simctl",*args,**kwargs)

def runtime_catalog():
    # A cold hosted CoreSimulator service can take longer than the usual
    # 40-second command budget just to enumerate runtimes. Only this
    # read-only request is retried, once, with a bounded longer timeout.
    # A second timeout, malformed catalog or command error still fails
    # before creating a device or attempting to launch the app.
    try:
        result=sim("list","runtimes","-j",capture=True,timeout=40)
    except subprocess.TimeoutExpired:
        print("Runtime listing timed out after 40s; retrying once (60s)",file=sys.stderr,flush=True)
        time.sleep(2)
        result=sim("list","runtimes","-j",capture=True,timeout=60)
    return json.loads(result.stdout)

def choose(catalog):
    options=[]
    for runtime in catalog["runtimes"]:
        if not runtime["isAvailable"] or not runtime["identifier"].startswith("com.apple.CoreSimulator.SimRuntime.iOS-"):
            continue
        if not re.fullmatch(r"\d+(\.\d+)+",runtime["version"]):
            continue
        version=tuple(map(int,runtime["version"].split(".")))
        if version[0]<17:
            continue
        for device in runtime.get("supportedDeviceTypes",[]):
            if device.get("productFamily")=="iPhone":
                options.append((version,runtime["identifier"],device["identifier"]))
    if not options:
        raise RuntimeError("No installed iOS 17+ iPhone simulator")
    _,runtime,device=max(options)
    return runtime,device

def boot_ready(phone):
    # Fresh hosted ARM64 simulators have repeatedly spent the previous
    # 180-second budget in CoreLocation data migration before app launch.
    # Wait for the real readiness signal within the unchanged 15-minute
    # job limit; never proceed to install on a boot timeout.
    try:
        sim("boot",phone)
        sim("bootstatus",phone,"-b",timeout=360)
    except (subprocess.SubprocessError,OSError):
        try:
            devices=json.loads(sim("list","devices","-j",capture=True,timeout=20).stdout)
            selected=[d for entries in devices["devices"].values() for d in entries if d.get("udid")==phone]
            print(f"Owned simulator state after boot failure: {selected}",file=sys.stderr)
        except (subprocess.SubprocessError,OSError,ValueError,KeyError) as diagnostic:
            print(f"Simulator state unavailable: {diagnostic}",file=sys.stderr)
        raise

def cleanup_owned(phone):
    # Always attempt deletion of our own disposable device; a cleanup
    # exception must not obscure the original boot or pixel failure.
    failed=sys.exc_info()[0] is not None
    errors=[]
    for action,check in [("shutdown",False),("delete",True)]:
        try:
            sim(action,phone,check=check)
        except (subprocess.SubprocessError,OSError) as error:
            errors.append(error)
            print(f"Owned simulator {action} failed: {error}",file=sys.stderr)
    if errors and not failed:
        raise errors[0]

def verify(app):
    runtime,device=choose(runtime_catalog())
    with tempfile.TemporaryDirectory(prefix="formwright-ios-smoke-") as folder:
        out=Path(folder)
        sampler=out/"pixels"
        source=Path(__file__).with_name("StudioPixels.swift")
        command("xcrun","swiftc","-parse-as-library","-O",str(source),"-o",str(sampler),timeout=75)
        phone=sim("create","Formwright disposable smoke",device,runtime,capture=True).stdout.strip()
        print(f"Owned simulator runtime={runtime} device={device} id={phone}",flush=True)
        try:
            boot_ready(phone)
            sim("install",phone,str(app),timeout=120)
            sim("launch",phone,"org.formwright.studio",timeout=90)
            for _ in range(8):
                time.sleep(2)
                png=out/"frame.png"
                try:
                    capture=sim("io",phone,"screenshot",str(png),timeout=20,check=False)
                except subprocess.TimeoutExpired:
                    continue
                if capture.returncode==0 and command(str(sampler),str(png),check=False).returncode==0:
                    print("Formwright simulator showed actual clothed character in Metal")
                    return
            raise RuntimeError("No valid rendered character frame from exact test app")
        finally:
            cleanup_owned(phone)

if __name__=="__main__":
    if sys.platform!="darwin" or len(sys.argv)!=2:
        sys.exit("Usage on macOS: verify-simulator.py path/to/Formwright.app")
    verify(Path(sys.argv[1]).resolve(strict=True))
