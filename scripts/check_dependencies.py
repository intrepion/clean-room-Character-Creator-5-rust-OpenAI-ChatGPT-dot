import json
import subprocess

metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"], text=True))
external = [p["name"] for p in metadata["packages"] if p["source"] is not None]
if external:
    raise SystemExit(f"New external dependencies need audited approval and updated CI: {external}")
print("Zero external production dependencies")
