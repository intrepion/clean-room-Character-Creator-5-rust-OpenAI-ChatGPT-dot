"""Independent software raster comparison of complete original character textures.

Reads all exported material primitives and optionally reconstructs rig and
expression poses. It is not an editor GPU or Blender test.
"""
import argparse
import io
import json
from pathlib import Path

import numpy as np
from PIL import Image,ImageDraw
from compare_added_toenails import load
from compare_paint_cage import read
from verify_textured_rig_pose import bone_matrices,deform


def linear(rgb):
    return np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)


def encoded(rgb):
    rgb=np.clip(rgb,0,1)
    return np.where(rgb<=.0031308,rgb*12.92,1.055*rgb**(1/2.4)-.055)


def dielectric_highlight(normals,light,roughness):
    """Directional GGX dielectric specular for the independent material study."""
    view=np.array([0.,0.,1.]);half=view+light;half/=np.linalg.norm(half)
    nl=np.clip(normals@light,0.,1.);nv=np.clip(normals@view,0.,1.)
    nh=np.clip(normals@half,0.,1.)
    alpha=np.clip(roughness,.04,1.)**2;a2=alpha**2
    distribution=a2/(np.pi*(nh**2*(a2-1)+1)**2)
    def masking(cosine):
        return 2*cosine/np.maximum(cosine+np.sqrt(a2+(1-a2)*cosine**2),1e-12)
    fresnel=.04+.96*(1.-float(view@half))**5
    visible=(nl>0)&(nv>0)
    return np.where(visible,fresnel*distribution*masking(nl)*masking(nv)/(4*np.maximum(nv,1e-12)),0.)


def linear_roughness_image(doc,data,material,attr,idx):
    spec=material.get('metallicRoughnessTexture')
    if spec is None:return None,None
    tex=doc['textures'][spec['index']];image=doc['images'][tex['source']]
    v=doc['bufferViews'][image['bufferView']]
    rgba=np.asarray(Image.open(io.BytesIO(data[v['byteOffset']:v['byteOffset']+v['byteLength']])).convert('RGBA'))
    assert rgba.ndim==3 and rgba.shape[2]==4
    # No sRGB decoding: glTF metallic-roughness data is linear.
    uv=read(doc,data,attr[f'TEXCOORD_{spec.get("texCoord",0)}'])[idx].reshape(-1,3,2)
    return rgba,uv


def sample_roughness(rgba,uv,weights,factor):
    q=(weights@uv)*[rgba.shape[1],rgba.shape[0]]-.5
    cell=np.floor(q).astype(int);f=q-cell;ix,iy=cell.T
    assert ix.min()>=0 and iy.min()>=0 and ix.max()<rgba.shape[1]-1 and iy.max()<rgba.shape[0]-1
    r=np.zeros(len(q))
    for dy in (0,1):
        for dx in (0,1):
            assert (rgba[iy+dy,ix+dx,3]==255).all()
            r+=rgba[iy+dy,ix+dx,1].astype(np.float64)/255.*(f[:,0] if dx else 1-f[:,0])*(f[:,1] if dy else 1-f[:,1])
    return r*factor


def render(path,angle,center,scale,blend=None,edit=None,size=400,roughness_study=False):
    doc,data=load(path)
    rigged=bool(doc.get('skins'))
    matrices=bone_matrices(doc,data,edit) if rigged else None
    angle=np.deg2rad(angle)
    rot=np.array([[np.cos(angle),0,np.sin(angle)],[0,1,0],[-np.sin(angle),0,np.cos(angle)]])
    depth=np.full((size,size),-1e9);image=np.full((size,size,3),[32,38,48],dtype=np.uint8)
    light=np.array([-.38,.57,.73]);light/=np.linalg.norm(light)
    for primitive in doc['meshes'][0]['primitives']:
        attr=primitive['attributes']
        idx=read(doc,data,primitive['indices']).ravel()
        if rigged:p,n=deform(doc,data,primitive,matrices,blend)
        else:p=read(doc,data,attr['POSITION'])[idx];n=read(doc,data,attr['NORMAL'])[idx]
        material=doc['materials'][primitive['material']]['pbrMetallicRoughness']
        base=np.asarray(material['baseColorFactor'][:3])
        roughness_image,roughness_uv=linear_roughness_image(doc,data,material,attr,idx) if roughness_study else (None,None)
        texture=None
        if 'baseColorTexture' in material:
            tex=material['baseColorTexture'];texture_info=doc['textures'][tex['index']];img=doc['images'][texture_info['source']]
            v=doc['bufferViews'][img['bufferView']]
            pixels=np.asarray(Image.open(io.BytesIO(data[v['byteOffset']:v['byteOffset']+v['byteLength']])).convert('RGBA'))
            texture=linear(pixels[:,:,:3].astype(np.float64)/255.)
            alpha=pixels[:,:,3]
            uv=read(doc,data,attr[f'TEXCOORD_{tex.get("texCoord",0)}'])[idx].reshape(-1,3,2)
        col=np.tile(base,(len(idx),1))
        if 'COLOR_0' in attr:col*=read(doc,data,attr['COLOR_0'])[idx,:3].astype(np.float64)/255.
        pos=(p-np.asarray(center))@rot.T;norm=n@rot.T
        screen=(pos[:,:2]*[scale,-scale]+size/2).reshape(-1,3,2)
        z=pos[:,2].reshape(-1,3);normal=norm.reshape(-1,3,3);color=col.reshape(-1,3,3)
        # Skip off-screen triangles before pixel loops.
        low=np.maximum(np.floor(screen.min(axis=1)).astype(int),0)
        high=np.minimum(np.ceil(screen.max(axis=1)).astype(int),size-1)
        for t in np.flatnonzero((high>=low).all(axis=1)):
            xy=screen[t];lo=low[t];hi=high[t];a=xy[1]-xy[0];b=xy[2]-xy[0];det=a[0]*b[1]-a[1]*b[0]
            if abs(det)<1e-9:continue
            xx,yy=np.meshgrid(np.arange(lo[0],hi[0]+1)+.5,np.arange(lo[1],hi[1]+1)+.5)
            x=xx-xy[0,0];y=yy-xy[0,1];w1=(x*b[1]-y*b[0])/det;w2=(a[0]*y-a[1]*x)/det
            weights=np.stack([1-w1-w2,w1,w2],axis=-1);zs=weights@z[t]
            patch=depth[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
            valid=(weights>=0).all(axis=-1)&(zs>patch)
            if not valid.any():continue
            weight=weights[valid];nn=weight@normal[t];nn/=np.maximum(np.linalg.norm(nn,axis=1,keepdims=True),1e-12)
            lighting=.22+.78*np.clip(nn@light,0,1)
            rgb=weight@color[t]
            if texture is not None:
                q=(weight@uv[t])*texture.shape[0]-.5;cell=np.floor(q).astype(int);f=q-cell;ix,iy=cell.T
                assert ix.min()>=0 and iy.min()>=0 and ix.max()<texture.shape[1]-1 and iy.max()<texture.shape[0]-1
                sampled=np.zeros_like(rgb)
                for dy in (0,1):
                    for dx in (0,1):
                        assert (alpha[iy+dy,ix+dx]==255).all()
                        sampled+=texture[iy+dy,ix+dx]*(f[:,0] if dx else 1-f[:,0])[:,None]*(f[:,1] if dy else 1-f[:,1])[:,None]
                rgb*=sampled
            shaded=lighting[:,None]*rgb
            if roughness_study:
                factor=material.get("roughnessFactor",1.)
                rough=sample_roughness(roughness_image,roughness_uv[t],weight,factor) if roughness_image is not None else np.full(len(weight),factor)
                # Keep the original diffuse study identical; add a directional
                # dielectric term solely to visualize roughness variation.
                shaded+=1.8*dielectric_highlight(nn,light,rough)[:,None]
            image[lo[1]:hi[1]+1,lo[0]:hi[0]+1][valid]=np.rint(encoded(shaded)*255).astype(np.uint8)
            patch[valid]=zs[valid]
    return image,depth>-1e8


def compare(original,textured,output,views,blend=None,edit=None,roughness_study=False,pigment_study=False):
    panel=Image.new('RGB',(400*len(views),856),(24,29,38));draw=ImageDraw.Draw(panel);reports=[]
    for i,(label,angle,center,scale) in enumerate(views):
        a,am=render(original,angle,center,scale,blend,edit,roughness_study=roughness_study)
        b,bm=render(textured,angle,center,scale,blend,edit,roughness_study=roughness_study)
        assert np.array_equal(am,bm)
        error=np.abs(a.astype(int)-b.astype(int))[am]
        reports.append({'view':label,'pixels':int(am.sum()),'max_channel':int(error.max()),'mean_channel':float(error.mean()),'p99_channel':float(np.percentile(error,99)),**({'changed_pixels':int((error>0).any(axis=1).sum())} if roughness_study else {})})
        labels=('Uniform skin roughness','Original roughness map') if roughness_study else (('Original baked pigment','Optional fine pigment variation') if pigment_study else ('Original vertex pigment','Texture-baked pigment'))
        for row,(kind,im) in enumerate(zip(labels,(a,b))):
            panel.paste(Image.fromarray(im),(400*i,428*row+28));draw.text((400*i+8,428*row+8),f'{kind}: {label}',fill='white')
    with Path(output).open('xb') as f:panel.save(f,format='PNG')
    return reports


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('original','textured','output'):parser.add_argument(name)
    parser.add_argument('--expression',action='store_true');parser.add_argument('--pose',action='store_true');parser.add_argument('--roughness-study',action='store_true');parser.add_argument('--pigment-study',action='store_true')
    args=parser.parse_args()
    views=[('body front',0,[0,.9,0],195),('head 35°',35,[0,1.63,.06],1900)] if not args.pose else [('posed front',0,[0,.9,0],195),('posed back',145,[0,.9,0],195)]
    print(json.dumps(compare(args.original,args.textured,args.output,views,[.25,.5,.25] if args.expression else None,'Left elbow' if args.expression else None,args.roughness_study,args.pigment_study)))
