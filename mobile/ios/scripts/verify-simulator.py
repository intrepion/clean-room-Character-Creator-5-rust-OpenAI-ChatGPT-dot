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

def verify(app):
    runtime,device=choose(json.loads(sim("list","runtimes","-j",capture=True).stdout))
    with tempfile.TemporaryDirectory(prefix="formwright-ios-smoke-") as folder:
        out=Path(folder)
        sampler=out/"pixels"
        source=Path(__file__).with_name("StudioPixels.swift")
        command("xcrun","swiftc","-parse-as-library","-O",str(source),"-o",str(sampler),timeout=75)
        phone=sim("create","Formwright disposable smoke",device,runtime,capture=True).stdout.strip()
        try:
            sim("boot",phone)
            sim("bootstatus",phone,"-b",timeout=180)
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
            sim("shutdown",phone,check=False)
            sim("delete",phone)

if __name__=="__main__":
    if sys.platform!="darwin" or len(sys.argv)!=2:
        sys.exit("Usage on macOS: verify-simulator.py path/to/Formwright.app")
    verify(Path(sys.argv[1]).resolve(strict=True))
