import subprocess
from pathlib import Path

expected = Path("fixtures/basic.checkpoints").read_text(encoding="utf-8")
actual = subprocess.check_output(["cargo", "run", "--locked", "--quiet", "-p", "formwright-headless", "--", "replay", "fixtures/basic.replay"], text=True)
if expected != actual:
    raise SystemExit(f"replay mismatch:\nexpected:\n{expected}\nactual:\n{actual}")
print(actual, end="")
