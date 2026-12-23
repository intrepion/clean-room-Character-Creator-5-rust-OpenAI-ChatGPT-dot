"""Static APK native-library checks, not a 16 KiB device runtime claim.

Android page-size and RELRO guidance:
https://developer.android.com/guide/practices/page-sizes#check-relro
"""
import subprocess
import sys
import tempfile
from pathlib import Path
import zipfile

PAGE = 0x4000
LIBS = {
    "lib/arm64-v8a/libformwright_jni.so": "AArch64",
    "lib/x86_64/libformwright_jni.so": "Advanced Micro Devices X86-64",
}

def inspect_headers(text):
    loads, relro = [], []
    for line in text.splitlines():
        fields = line.split()
        if not fields or fields[0] not in ("LOAD", "GNU_RELRO"):
            continue
        kind, offset, start, _, _, memsz, *flags_align = fields
        off, address, size = int(offset, 16), int(start, 16), int(memsz, 16)
        flags = "".join(flags_align[:-1])
        align = int(flags_align[-1], 16)
        if kind == "LOAD":
            if align < PAGE or align & (align - 1) or off % PAGE != address % PAGE:
                raise ValueError("LOAD alignment incompatible with 16 KiB")
            loads.append((address, address+size, flags))
        else:
            relro.append((address, address+size))
    if not loads:
        raise ValueError("Missing LOAD")
    if not relro:
        raise ValueError("Missing RELRO security protection")
    for start, end in relro:
        containing = [(a,b,f) for a,b,f in loads if a <= start and end <= b and "W" in f]
        if len(containing) != 1:
            raise ValueError("RELRO must be contained in one writable LOAD")
        if end % PAGE and end != containing[0][1]:
            raise ValueError("Writable data follows unaligned RELRO")
    return len(loads), len(relro)

def check_apk(path, readelf):
    with zipfile.ZipFile(path) as apk, tempfile.TemporaryDirectory() as work:
        names = [n for n in apk.namelist() if n.startswith("lib/") and n.endswith(".so")]
        if set(names) != set(LIBS) or len(names) != len(LIBS):
            raise ValueError("Unexpected packaged native libraries")
        for name, machine in LIBS.items():
            info = apk.getinfo(name)
            if info.compress_type != zipfile.ZIP_STORED:
                raise ValueError(f"Compressed native library: {name}")
            target = Path(work) / (name.split("/")[1]+".so")
            target.write_bytes(apk.read(name))
            header = subprocess.check_output([readelf,"-Wh",str(target)],text=True)
            if not any(line.split(":",1)[-1].strip() == machine for line in header.splitlines() if "Machine:" in line):
                raise ValueError(f"Wrong ELF machine: {name}")
            result = inspect_headers(subprocess.check_output([readelf,"-Wl",str(target)],text=True))
            print(f"{name}: {result[0]} LOAD, {result[1]} RELRO, {info.file_size} bytes")
    print("Static ELF checks passed; runtime not verified")

if __name__ == "__main__":
    check_apk(*sys.argv[1:])
