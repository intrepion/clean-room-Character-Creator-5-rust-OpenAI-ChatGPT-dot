"""Development diagnostic for skin/top/bottom intersections in baked GLBs.

Uses the existing strict interior detector: shared vertices, touching edges,
near-boundary and coplanar overlaps are excluded. No cloth simulation claim.
"""
import argparse
import json
from pathlib import Path

import numpy as np

from cage_crossings import strict_crossings
from compare_added_toenails import accessor, load

PARTS = ('Skin palette', 'Fitted top', 'Fitted bottoms')


def read_part(doc, data, name):
    if doc.get('skins') or doc['asset']['generator'] != 'Formwright connected digit pilot':
        raise ValueError('expected an original baked character')
    mesh, = doc['meshes']
    primitive, = (p for p in mesh['primitives']
                  if doc['materials'][p['material']]['name'] == name)
    if primitive.get('targets'):
        raise ValueError('expected baked positions, not unevaluated morph targets')
    pm, position = accessor(doc, data, primitive['attributes']['POSITION'])
    im, index = accessor(doc, data, primitive['indices'])
    if (pm['componentType'], pm['type']) != (5126, 'VEC3') or im['type'] != 'SCALAR':
        raise ValueError('unexpected accessor layout')
    dtype = {5123: '<u2', 5125: '<u4'}.get(im['componentType'])
    if dtype is None:
        raise ValueError('unexpected index component type')
    positions = np.frombuffer(position, dtype='<f4').reshape(-1, 3)
    indices = np.frombuffer(index, dtype=dtype).reshape(-1, 3)
    if len(positions) != pm['count'] or indices.size != im['count']:
        raise ValueError('accessor counts do not match buffer lengths')
    return positions, indices


def part_crossings(parts):
    positions, indices, names = [], [], []
    point_count = 0
    for name, p, i in parts:
        positions.append(p)
        indices.append(i.astype(np.int64) + point_count)
        names.extend([name] * len(i))
        point_count += len(p)
    p, i = np.concatenate(positions), np.concatenate(indices)
    pairs = strict_crossings(p, i)
    counts, examples = {}, {}
    for a, b in pairs:
        key = names[a] + ' × ' + names[b]
        counts[key] = counts.get(key, 0) + 1
        examples.setdefault(key, [])
        if len(examples[key]) < 5:
            examples[key].append({'triangles': [a, b], 'mean': p[i[[a,b]]].mean(axis=(0,1)).tolist()})
    return counts, examples


def report(path):
    doc, data = load(path)
    counts, examples = part_crossings((name, *read_part(doc, data, name)) for name in PARTS)
    return {'file': Path(path).name, 'counts': counts, 'examples': examples}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('characters', nargs='+', type=Path)
    args = parser.parse_args()
    for character in args.characters:
        print(json.dumps(report(character)), flush=True)
