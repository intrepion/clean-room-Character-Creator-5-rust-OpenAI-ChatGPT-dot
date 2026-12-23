import json
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
expected = {p.resolve() for p in (root / 'src').rglob('*.rs')}
# WGSL is checked by wgpu validation and actual pixel tests, not LLVM.
floors = {root / 'src/lib.rs': {'lines': 117, 'branches': 32}, root / 'src/gpu.rs': {'lines': 184, 'branches': 12}}
if expected != set(floors): raise SystemExit('Renderer coverage inventory changed')
report = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'))
seen = set()
for data in report['data']:
    for file in data['files']:
        path = Path(file['filename']).resolve()
        if path not in expected: continue
        if path in seen: raise SystemExit(f'Duplicate {path}')
        seen.add(path)
        for metric, minimum in floors[path].items():
            result = file['summary'][metric]
            if result['count'] < minimum or result['covered'] != result['count']:
                raise SystemExit(f'{path} {metric} coverage regressed: {result}')
            print(f'{path.name} {metric}: {result["covered"]}/{result["count"]}')
if seen != expected: raise SystemExit(f'Missing renderer files: {expected-seen}')
