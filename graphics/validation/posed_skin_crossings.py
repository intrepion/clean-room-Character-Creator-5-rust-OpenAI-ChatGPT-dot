"""Report strict triangle crossings in the baked skin of original static GLBs.

Development-side geometry diagnostic, not a collision or garment proof.
Rigged exports must first be baked/reconstructed in their posed state.
"""
import argparse
import json
from pathlib import Path

import numpy as np

from cage_crossings import strict_crossings
from compare_added_toenails import accessor, load


def read_skin(doc, data):
    if doc.get('skins') or doc['asset']['generator'] != 'Formwright connected digit pilot':
        raise ValueError('expected a baked original character, not a rig or rest cage')
    mesh, = doc['meshes']
    skin, = (p for p in mesh['primitives']
             if doc['materials'][p['material']]['name'] == 'Skin palette')
    if skin.get('targets'):
        raise ValueError('expected baked positions, not unevaluated morph targets')
    pm, position = accessor(doc, data, skin['attributes']['POSITION'])
    im, index = accessor(doc, data, skin['indices'])
    if (pm['componentType'], pm['type']) != (5126, 'VEC3') or im['type'] != 'SCALAR':
        raise ValueError('unexpected skin accessor layout')
    dtype = {5123: '<u2', 5125: '<u4'}.get(im['componentType'])
    if dtype is None:
        raise ValueError('unexpected skin index component type')
    positions = np.frombuffer(position, dtype='<f4').reshape(-1, 3)
    indices = np.frombuffer(index, dtype=dtype).reshape(-1, 3)
    if len(positions) != pm['count'] or indices.size != im['count']:
        raise ValueError('skin counts do not match buffer lengths')
    return positions, indices


def report(path):
    positions, indices = read_skin(*load(path))
    pairs = strict_crossings(positions, indices)
    return {'file': Path(path).name, 'count': len(pairs), 'pairs': pairs}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('characters', nargs='+', type=Path)
    args = parser.parse_args()
    for character in args.characters:
        print(json.dumps(report(character)))
