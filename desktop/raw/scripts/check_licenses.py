import json
from pathlib import Path
import subprocess

manifest = Path(__file__).resolve().parents[1] / 'Cargo.toml'
metadata = json.loads(subprocess.check_output(['cargo','metadata','--manifest-path',str(manifest),'--locked','--format-version','1'],text=True))
# Reviewed metadata expressions, including dual-license alternatives. This is
# a regression check, not a legal review or substitute for distribution notices.
reviewed = {'(MIT OR Apache-2.0) AND Unicode-3.0','Apache-2.0','Apache-2.0 OR MIT','Apache-2.0 OR MIT OR Zlib','Apache-2.0/MIT','BSD-2-Clause OR Apache-2.0 OR MIT','ISC','MIT','MIT OR Apache-2.0','MIT OR Apache-2.0 OR Zlib','MIT/Apache-2.0','Unlicense OR MIT','Zlib','Zlib OR Apache-2.0 OR MIT'}
reviewed.update({'Apache-2.0 AND MIT','Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT','BSD-2-Clause','BSD-3-Clause','BSD-3-Clause OR MIT OR Apache-2.0'})
# r-efi is explicitly accepted only under its permissive MIT alternative.
selected = {'r-efi': 'MIT OR Apache-2.0 OR LGPL-2.1-or-later'}
external = [p for p in metadata['packages'] if p['source'] is not None]
unreviewed = [(p['name'],p['version'],p['license']) for p in external if (p['license'] not in reviewed and (p['name'] not in selected or selected[p['name']] != p['license'])) or not p['source'].startswith('registry+https://github.com/rust-lang/crates.io-index')]
if unreviewed: raise SystemExit(f'New or missing license/source review: {unreviewed}')
print(f'{len(external)} locked external packages across all targets; license expressions recognized')
