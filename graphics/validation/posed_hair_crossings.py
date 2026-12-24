"""Strict triangle intersections involving original hair in baked GLBs.

Retain every hair triangle and all skin triangles whose bounding boxes
overlap the hair bounds. This is a bounded diagnostic, not a guarantee
against touching, coplanar overlap, clothing contact or all future poses.
"""
import argparse
import json
from pathlib import Path

import numpy as np

from compare_added_toenails import load
from posed_garment_crossings import part_crossings, read_part


def hair_crossings(skin, skin_tri, hair, hair_tri):
    low, high = hair.min(axis=0)-1e-6, hair.max(axis=0)+1e-6
    triangles = skin[skin_tri]
    relevant = ((triangles.max(axis=1) >= low) & (triangles.min(axis=1) <= high)).all(axis=1)
    counts, examples = part_crossings([
        ('Skin palette', skin, skin_tri[relevant]),
        ('Original sculpted hair', hair, hair_tri),
    ])
    # This report is about hair; existing skin self-intersections are
    # measured separately by the existing posed-skin diagnostic.
    return ({k: v for k, v in counts.items() if 'Original sculpted hair' in k},
            {k: v for k, v in examples.items() if 'Original sculpted hair' in k})


def report(path):
    doc, data = load(path)
    skin, skin_tri = read_part(doc, data, 'Skin palette')
    hair, hair_tri = read_part(doc, data, 'Original sculpted hair')
    counts, examples = hair_crossings(skin, skin_tri, hair, hair_tri)
    return {'file': Path(path).name, 'counts': counts, 'examples': examples}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('characters', nargs='+', type=Path)
    args=parser.parse_args()
    for path in args.characters:
        print(json.dumps(report(path)), flush=True)
