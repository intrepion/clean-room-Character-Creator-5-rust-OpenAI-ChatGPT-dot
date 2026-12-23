"""Original continuous bind-space skin roughness study, not a finished material.

The fields are deliberately subtle, deterministic and neutral to the skin
palette. Evaluation uses physical coordinates, not paint-atlas position,
so seam-duplicated vertices retain the same roughness.
"""
import numpy as np


def roughness(positions):
    """Untextured linear glTF roughness scalar for an authored rest cage."""
    p=np.asarray(positions,dtype=np.float64)
    if p.ndim!=2 or p.shape[1]!=3 or not np.isfinite(p).all():
        raise ValueError('expected finite bind-space positions')
    x,y,z=p.T
    # Small broad-area variations around the old 0.66 scalar; no dependence
    # on color/palette, random state or triangle order.
    front=np.clip((z-.035)/.075,0.,1.)
    forehead=np.exp(-((y-1.69)/.067)**2-(x/.085)**2)*front
    nose=np.exp(-((y-1.63)/.045)**2-(x/.025)**2)*front
    cheeks=np.exp(-((abs(x)-.055)/.049)**2-((y-1.60)/.049)**2)*front
    variation=.013*np.sin(113*x+61*y-47*z)*np.sin(89*y+73*z)+.007*np.cos(173*x-127*y+91*z)
    return np.clip(.66-.065*nose-.028*forehead+.018*cheeks+variation,.53,.73)


def bake(reference,output):
    """Bake canonical paint coordinates into a linear metallic-roughness PNG."""
    from pathlib import Path
    from PIL import Image
    from compare_added_toenails import load
    from compare_paint_cage import read
    from bake_skin_texture import (rasterize,seed_vertex_footprints,dilate,
                                   complete_triangle_footprints)
    doc,data=load(reference)
    if doc['asset']['generator']!='Formwright experimental paint cage atlas':
        raise ValueError('expected canonical neutral paint cage atlas')
    p,=doc['meshes'][0]['primitives'];attrs=p['attributes']
    if p.get('targets') or doc.get('skins'):
        raise ValueError('expected static reference')
    xyz=read(doc,data,attrs['POSITION'])
    uv=read(doc,data,attrs['TEXCOORD_0'])
    triangles=read(doc,data,p['indices']).reshape(-1,3)
    if uv.min()<0 or uv.max()>1:raise ValueError('invalid paint coordinates')
    r=roughness(xyz)
    # glTF packs linear roughness in G and metallic in B. The red channel is
    # not used by metallicRoughnessTexture. Do not apply an sRGB transfer.
    pigment=np.column_stack([np.ones(len(r)),r,np.zeros(len(r))])
    image,mask,empty=rasterize(uv,triangles,pigment)
    if empty:raise ValueError('uncovered source triangle')
    seed_vertex_footprints(image,mask,uv,pigment)
    image,mask=dilate(image,mask)
    complete_triangle_footprints(image,mask,uv,triangles,pigment)
    pixels=np.empty((*mask.shape,4),dtype=np.uint8)
    pixels[:,:,:3]=np.rint(np.clip(image,0,1)*255).astype(np.uint8)
    pixels[:,:,3]=np.where(mask,255,0)
    with Path(output).open('xb') as f:Image.fromarray(pixels).save(f,format='PNG')
    return {'vertices':len(r),'triangles':len(triangles),'opaque_pixels':int(mask.sum()),'roughness_min':float(r.min()),'roughness_max':float(r.max()),'roughness_mean':float(r.mean()),'png_bytes':Path(output).stat().st_size}


if __name__=='__main__':
    import argparse,json
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('reference');parser.add_argument('output');args=parser.parse_args();print(json.dumps(bake(args.reference,args.output)))
