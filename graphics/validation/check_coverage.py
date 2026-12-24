import json
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
expected = {p.resolve() for p in (root / 'src').rglob('*.rs')}
floors = {root / 'src/lib.rs': {'lines': (291,291), 'branches': (30,30)}, root / 'src/body.rs': {'lines': (662,662), 'branches': (82,82)}, root / 'src/scene.rs': {'lines': (1740,1740), 'branches': (160,160)}, root / 'src/outfit.rs': {'lines': (274,274), 'branches': (28,28)}, root / 'src/pose.rs': {'lines': (420,420), 'branches': (60,60)}, root / 'src/hair.rs': {'lines': (290,290), 'branches': (32,32)}}
if expected != set(floors): raise SystemExit(f'Geometry coverage inventory changed: {expected ^ set(floors)}')
report = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'))
seen = set()
for data in report['data']:
    for file in data['files']:
        path = Path(file['filename']).resolve()
        if path not in expected: continue
        if path in seen: raise SystemExit(f'Duplicate coverage file: {path}')
        seen.add(path)
        for metric, (minimum,total) in floors[path].items():
            current = file['summary'][metric]; count, covered = current['count'], current['covered']
            if not 0 <= covered <= count or count < total or covered * total < minimum * count: raise SystemExit(f'Regression in {metric}: {covered}/{count}')
            print(f'{metric}: {covered}/{count}')
if seen != expected: raise SystemExit(f'Missing production files: {expected - seen}')
