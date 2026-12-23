"""Independently constrain underarm-normal changes in original GLB exports."""
import struct
import sys

from compare_added_toenails import load
from compare_brow_density import read


def compare(before, after):
    old, a = load(before)
    new, b = load(after)
    for key in ('materials', 'nodes', 'skins', 'scenes'):
        assert old.get(key) == new.get(key), key
    if 'skins' in old:
        idx = old['skins'][0]['inverseBindMatrices']
        assert read(old, a, idx) == read(new, b, idx)
    changes = set()
    max_position = 0.0
    max_normal = 0.0
    for x, y in zip(old['meshes'][0]['primitives'], new['meshes'][0]['primitives'], strict=True):
        assert x == y
        assert read(old, a, x['indices']) == read(new, b, y['indices'])
        part = old['materials'][x['material']]['name']
        for group in [x['attributes'], *x.get('targets', [])]:
            for attr, idx in group.items():
                m0, v0 = read(old, a, idx)
                m1, v1 = read(new, b, idx)
                if (m0, v0) == (m1, v1):
                    continue
                assert part in ('Skin palette', 'Fitted top'), (part, attr)
                assert attr == 'NORMAL' or (part == 'Fitted top' and attr in ('POSITION', 'WEIGHTS_0')), (part, attr)
                assert {k:v for k,v in m0.items() if k not in ('min','max')} == {k:v for k,v in m1.items() if k not in ('min','max')}
                assert v0 is not None and v1 is not None
                if attr == 'WEIGHTS_0':
                    # Float-level anchor reconstruction from the new normal.
                    assert max(abs(i-j) for (i,), (j,) in zip(struct.iter_unpack('<f',v0),struct.iter_unpack('<f',v1),strict=True)) < 1e-6
                    changes.add((part, attr))
                    continue
                distances = ((sum((i-j)**2 for i,j in zip(p,q))**0.5)
                             for p,q in zip(struct.iter_unpack('<3f',v0),struct.iter_unpack('<3f',v1),strict=True))
                maximum = max(distances, default=0.0)
                if attr == 'POSITION':
                    # Both positions project from the same skin anchor by
                    # an 8 mm unit-normal offset. Maximum possible shift is 16 mm.
                    assert maximum <= 0.016001, (part, maximum)
                    max_position = max(max_position, maximum)
                else:
                    max_normal = max(max_normal, maximum)
                changes.add((part, attr))
    return sorted(changes), max_position, max_normal


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('compare_underarm_normals.py BEFORE.glb AFTER.glb')
    print(compare(*sys.argv[1:]))
