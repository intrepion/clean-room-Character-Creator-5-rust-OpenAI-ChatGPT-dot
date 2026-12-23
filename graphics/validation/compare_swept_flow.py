"""Verify original swept lock flow changes only the existing hair primitive."""
import json
from pathlib import Path
import struct
import sys

from compare_added_toenails import load
from compare_lid_contour import read


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    for key in ('materials', 'nodes', 'skins'):
        assert old.get(key) == new.get(key), key
    for skin in old.get('skins', []):
        i = skin['inverseBindMatrices']
        assert read(old, a, i) == read(new, b, i)
    changed = set()
    maximum = 0.0
    for x, y in zip(old['meshes'][0]['primitives'], new['meshes'][0]['primitives'], strict=True):
        assert x == y
        assert read(old, a, x['indices']) == read(new, b, y['indices'])
        part = old['materials'][x['material']]['name']
        for group in [x['attributes'], *x.get('targets', [])]:
            for name, index in group.items():
                m0, v0 = read(old, a, index)
                m1, v1 = read(new, b, index)
                if (m0, v0) == (m1, v1):
                    continue
                assert part == 'Original sculpted hair', (part, name)
                assert name in ('POSITION', 'NORMAL', 'COLOR_0'), name
                assert {k:v for k,v in m0.items() if k not in ('min','max')} == {k:v for k,v in m1.items() if k not in ('min','max')}
                assert v0 is not None and v1 is not None
                if name == 'POSITION':
                    for p, q in zip(struct.iter_unpack('<3f',v0), struct.iter_unpack('<3f',v1), strict=True):
                        maximum = max(maximum, sum((i-j)**2 for i,j in zip(p,q))**0.5)
                    assert maximum < 0.010, maximum
                changed.add(name)
    if not changed:
        assert Path(before).read_bytes() == Path(after).read_bytes()
    return {'changes': sorted(changed), 'max_delta_m': maximum}


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('compare_swept_flow.py BEFORE.glb AFTER.glb')
    print(json.dumps(compare(*sys.argv[1:])))
