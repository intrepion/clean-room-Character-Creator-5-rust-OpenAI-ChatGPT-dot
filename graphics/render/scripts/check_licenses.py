import json
from pathlib import Path
import subprocess

manifest = Path(__file__).resolve().parents[1] / 'Cargo.toml'
metadata = json.loads(subprocess.check_output(['cargo','metadata','--manifest-path',str(manifest),'--locked','--format-version','1'],text=True))
# Reviewed metadata expressions, including dual-license alternatives. This is
# a regression check, not a legal review or substitute for distribution notices.
reviewed = {'(MIT OR Apache-2.0) AND Unicode-3.0','Apache-2.0','Apache-2.0 OR MIT','Apache-2.0 OR MIT OR Zlib','Apache-2.0/MIT','BSD-2-Clause OR Apache-2.0 OR MIT','ISC','MIT','MIT OR Apache-2.0','MIT OR Apache-2.0 OR Zlib','MIT/Apache-2.0','Unlicense OR MIT','Zlib','Zlib OR Apache-2.0 OR MIT'}
external = [p for p in metadata['packages'] if p['source'] is not None]
unreviewed = [(p['name'],p['version'],p['license']) for p in external if p['license'] not in reviewed or not p['source'].startswith('registry+https://github.com/rust-lang/crates.io-index')]
if unreviewed: raise SystemExit(f'New or missing license/source review: {unreviewed}')
print(f'{len(external)} locked external packages across all targets; license expressions recognized')
