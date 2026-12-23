"""Original deterministic canonical skin pigment microvariation experiment.

This uses spatial noise in neutral bind space rather than UV-space noise.
At a 2048 atlas it is a small-scale pigment variation, not resolved pores.
"""
import numpy as np


def lattice_noise(points,frequency,seed):
    p=np.asarray(points,dtype=np.float64)*frequency
    origin=np.floor(p).astype(np.int64);fraction=p-origin
    smooth=fraction*fraction*(3-2*fraction)
    value=np.zeros(len(p))
    # Integer arithmetic is repeatable and independent of vertex/face order.
    for x in (0,1):
        for y in (0,1):
            for z in (0,1):
                cell=origin+[x,y,z]
                a=cell[:,0].astype(np.uint64);b=cell[:,1].astype(np.uint64);c=cell[:,2].astype(np.uint64)
                h=(a*np.uint64(73856093))^(b*np.uint64(19349663))^(c*np.uint64(83492791))^np.uint64(seed)
                h=(h^(h>>np.uint64(16)))*np.uint64(0x45d9f3b)
                h=(h^(h>>np.uint64(16)))*np.uint64(0x45d9f3b)
                h=h^(h>>np.uint64(16))
                rand=(h&np.uint64(0xffffff)).astype(np.float64)/0x7fffff-1.
                weight=(smooth[:,0] if x else 1-smooth[:,0])*(smooth[:,1] if y else 1-smooth[:,1])*(smooth[:,2] if z else 1-smooth[:,2])
                value+=weight*rand
    return value


def pigment_factor(points):
    p=np.asarray(points,dtype=np.float64)
    if p.ndim!=2 or p.shape[1]!=3 or not np.isfinite(p).all():
        raise ValueError('expected finite canonical bind-space positions')
    # A few millimetres of irregular variation, with a larger scale undertone.
    # Keep values palette-independent and bounded, no high frequency aliasing.
    broad=lattice_noise(p,32,0x3b54aa)
    fine=lattice_noise(p,145,0x56cc92)
    common=.015*broad+.019*fine
    tint=.009*lattice_noise(p,65,0x672a19)
    return np.column_stack((1+common+tint,1+common-.25*tint,1+common-.6*tint))


def bake(reference,output):
    """Raster a canonical bind-space coordinate field, then evaluate variation."""
    from pathlib import Path
    from hashlib import sha256
    from compare_added_toenails import load
    from compare_paint_cage import read
    from bake_skin_texture import rasterize,seed_vertex_footprints,dilate,complete_triangle_footprints
    doc,data=load(reference)
    if doc['asset']['generator']!='Formwright experimental paint cage atlas':
        raise ValueError('expected canonical neutral paint cage atlas')
    p,=doc['meshes'][0]['primitives'];attrs=p['attributes']
    if p.get('targets') or doc.get('skins'):raise ValueError('expected static reference')
    xyz=read(doc,data,attrs['POSITION'])
    uv=read(doc,data,attrs['TEXCOORD_0'])
    triangles=read(doc,data,p['indices']).reshape(-1,3)
    world,mask,empty=rasterize(uv,triangles,xyz)
    if empty:raise ValueError('uncovered original triangle')
    seed_vertex_footprints(world,mask,uv,xyz);world,mask=dilate(world,mask)
    complete_triangle_footprints(world,mask,uv,triangles,xyz)
    # Signed linear-factor field stored with 16-bit RGB precision in NPZ
    # (developer intermediary only; no runtime texture or dependency).
    factors=np.ones(world.shape,dtype=np.float32)
    factors[mask]=pigment_factor(world[mask]).astype(np.float32)
    encoded=np.rint((factors-1.)*10000).astype(np.int16)
    with Path(output).open('xb') as f:np.savez_compressed(f,offset=encoded,opaque=mask,reference_sha256=sha256(Path(reference).read_bytes()).hexdigest())
    return {'pixels':int(mask.sum()),'min_factor':float(factors[mask].min()),'max_factor':float(factors[mask].max()),'map_bytes':Path(output).stat().st_size}


if __name__=='__main__':
    import argparse,json
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('reference');parser.add_argument('output')
    args=parser.parse_args();print(json.dumps(bake(args.reference,args.output)))
