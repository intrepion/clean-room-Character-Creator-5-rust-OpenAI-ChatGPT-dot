"""Independent software close-up: original vertex pigment versus baked PNG.

This diagnostic does not exercise the editor GPU or Blender.
"""
import argparse
import io
from pathlib import Path
import numpy as np
from PIL import Image,ImageDraw
from compare_added_toenails import accessor,load


def render(path, *, textured, angle=0):
    doc,data=load(path);primitive,=doc['meshes'][0]['primitives'];attrs=primitive['attributes']
    def arr(index,dtype,n):return np.frombuffer(accessor(doc,data,index)[1],dtype=dtype).reshape(-1,n)
    p=arr(attrs['POSITION'],'<f4',3);n=arr(attrs['NORMAL'],'<f4',3);tri=arr(primitive['indices'],'<u4',3);uv=arr(attrs['TEXCOORD_0'],'<f4',2)
    if textured:
        v=doc['bufferViews'][doc['images'][0]['bufferView']];tex=np.asarray(Image.open(io.BytesIO(data[v['byteOffset']:v['byteOffset']+v['byteLength']])))[:,:,:3]/255.
        texture=np.where(tex<=.04045,tex/12.92,((tex+.055)/1.055)**2.4)
    else:
        col=arr(attrs['COLOR_0'],'u1',4)[:,:3]/255.*np.asarray(doc['materials'][0]['pbrMetallicRoughness']['baseColorFactor'][:3])
    a=np.deg2rad(angle);rot=np.array([[np.cos(a),0,np.sin(a)],[0,1,0],[-np.sin(a),0,np.cos(a)]]);pos=(p-np.array([0,1.64,.06]))@rot.T;norm=n@rot.T
    size=368;screen=pos[:,:2]*[1900,-1900]+size/2;z=pos[:,2];depth=np.full((size,size),-1e9);image=np.full((size,size,3),[32,38,48],dtype=np.uint8);light=np.array([-.38,.57,.73]);light/=np.linalg.norm(light)
    for ids in tri:
        xy=screen[ids];lo=np.maximum(np.floor(xy.min(0)).astype(int),0);hi=np.minimum(np.ceil(xy.max(0)).astype(int),size-1)
        if np.any(hi<lo):continue
        xx,yy=np.meshgrid(np.arange(lo[0],hi[0]+1)+.5,np.arange(lo[1],hi[1]+1)+.5);x,y=xx-xy[0,0],yy-xy[0,1];u=xy[1]-xy[0];v=xy[2]-xy[0];det=u[0]*v[1]-u[1]*v[0]
        if abs(det)<1e-9:continue
        w1=(x*v[1]-y*v[0])/det;w2=(u[0]*y-u[1]*x)/det;w0=1-w1-w2;zs=w0*z[ids[0]]+w1*z[ids[1]]+w2*z[ids[2]];patch=depth[lo[1]:hi[1]+1,lo[0]:hi[0]+1];mask=(w0>=0)&(w1>=0)&(w2>=0)&(zs>patch)
        if not np.any(mask):continue
        nn=w0[...,None]*norm[ids[0]]+w1[...,None]*norm[ids[1]]+w2[...,None]*norm[ids[2]];nn/=np.maximum(np.linalg.norm(nn,axis=2,keepdims=True),1e-12);l=np.clip(nn@light,0,1)
        if textured:
            coords=(w0[...,None]*uv[ids[0]]+w1[...,None]*uv[ids[1]]+w2[...,None]*uv[ids[2]])*texture.shape[0]-.5
            coords=coords[mask];ij=np.floor(coords).astype(int);frac=coords-ij;ix,iy=ij.T
            color=np.zeros((len(coords),3))
            for dy in (0,1):
                for dx in (0,1):color+=texture[iy+dy,ix+dx]*(frac[:,0] if dx else 1-frac[:,0])[:,None]*(frac[:,1] if dy else 1-frac[:,1])[:,None]
        else:color=(w0[...,None]*col[ids[0]]+w1[...,None]*col[ids[1]]+w2[...,None]*col[ids[2]])[mask]
        rgb=(np.clip((.22+.78*l[mask,None])*color,0,1)**(1/2.2)*255).astype(np.uint8);image[lo[1]:hi[1]+1,lo[0]:hi[0]+1][mask]=rgb;patch[mask]=zs[mask]
    return image


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('tinted',type=Path);parser.add_argument('baked',type=Path);parser.add_argument('output',type=Path);args=parser.parse_args()
    result=Image.new('RGB',(736,796),(24,29,38));draw=ImageDraw.Draw(result)
    for col,angle in enumerate([0,55]):
        a=render(args.tinted,textured=False,angle=angle);b=render(args.baked,textured=True,angle=angle)
        diff=np.abs(a.astype(int)-b.astype(int));print(f'Camera {angle}: max channel delta {diff.max()}, mean {diff.mean():.4f}')
        for row,(label,pixels) in enumerate([('Vertex pigment',a),('Baked PNG',b)]):
            result.paste(Image.fromarray(pixels),(col*368,row*398+30));draw.text((col*368+8,row*398+8),f'{label} | {angle} degrees',fill='white')
    with args.output.open('xb') as f:result.save(f,format='PNG')
