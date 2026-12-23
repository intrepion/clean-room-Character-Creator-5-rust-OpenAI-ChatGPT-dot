import json, struct, sys, numpy as np
from PIL import Image, ImageDraw
from pathlib import Path

def load(path):
    data = Path(path).read_bytes()
    n = struct.unpack_from('<I', data, 12)[0]
    document = json.loads(data[20:20+n])
    binary = data[28+n:]
    positions, normals, indices, colors = [], [], [], []
    offset = 0
    def accessor(index, dtype, shape):
        a = document['accessors'][index]
        view = document['bufferViews'][a['bufferView']]
        count = a['count'] * (shape if a['type'] != 'SCALAR' else 1)
        return np.frombuffer(binary, dtype=dtype, count=count, offset=view['byteOffset']).reshape(-1, shape)
    for primitive in document['meshes'][0]['primitives']:
        p = accessor(primitive['attributes']['POSITION'], '<f4', 3)
        normal = accessor(primitive['attributes']['NORMAL'], '<f4', 3)
        index = accessor(primitive['indices'], '<u4', 3)
        color = document['materials'][primitive['material']]['pbrMetallicRoughness']['baseColorFactor'][:3]
        positions.append(p)
        normals.append(normal)
        indices.append(index + offset)
        tint = np.ones((len(p),3))
        if 'COLOR_0' in primitive['attributes']:
            tint=accessor(primitive['attributes']['COLOR_0'],'u1',4)[:,:3]/255.
        colors.append(tint*np.array(color))
        offset += len(p)
    return tuple(np.concatenate(a, axis=0) for a in (positions, normals, indices, colors))

def render(path, angle, center_y, scale, center_x=0, center_z=0, pitch=0):
    p,n,tri,col=load(path); a=np.deg2rad(angle); rot=np.array([[np.cos(a),0,np.sin(a)],[0,1,0],[-np.sin(a),0,np.cos(a)]]); b=np.deg2rad(pitch); tilt=np.array([[1,0,0],[0,np.cos(b),-np.sin(b)],[0,np.sin(b),np.cos(b)]]); rot=tilt@rot; pos=(p-np.array([center_x,center_y,center_z]))@rot.T; norm=n@rot.T
    size=368; screen=pos[:,:2]*[scale,-scale]+[size/2,size/2]; z=pos[:,2]; depth=np.full((size,size),-1e9); img=np.full((size,size,3),[32,38,48],dtype=np.uint8)
    light=np.array([-.38,.57,.73]); light/=np.linalg.norm(light)
    for ids in tri:
        xy=screen[ids]; lo=np.maximum(np.floor(xy.min(0)).astype(int),0); hi=np.minimum(np.ceil(xy.max(0)).astype(int),size-1)
        if np.any(hi<lo):continue
        xx,yy=np.meshgrid(np.arange(lo[0],hi[0]+1)+.5,np.arange(lo[1],hi[1]+1)+.5); x,y=xx-xy[0,0],yy-xy[0,1]; u=xy[1]-xy[0];v=xy[2]-xy[0];det=u[0]*v[1]-u[1]*v[0]
        if abs(det)<1e-9:continue
        w1=(x*v[1]-y*v[0])/det; w2=(u[0]*y-u[1]*x)/det;w0=1-w1-w2; zs=w0*z[ids[0]]+w1*z[ids[1]]+w2*z[ids[2]]; patch=depth[lo[1]:hi[1]+1,lo[0]:hi[0]+1]; mask=(w0>=0)&(w1>=0)&(w2>=0)&(zs>patch)
        if not np.any(mask):continue
        nn=w0[...,None]*norm[ids[0]]+w1[...,None]*norm[ids[1]]+w2[...,None]*norm[ids[2]];nn/=np.maximum(np.linalg.norm(nn,axis=2,keepdims=True),1e-12); l=np.clip(nn@light,0,1); color=w0[...,None]*col[ids[0]]+w1[...,None]*col[ids[1]]+w2[...,None]*col[ids[2]];rgb=(np.clip((.22+.78*l[...,None])*color,0,1)**(1/2.2)*255).astype(np.uint8); img[lo[1]:hi[1]+1,lo[0]:hi[0]+1][mask]=rgb[mask];patch[mask]=zs[mask]
    return Image.fromarray(img)

base=Path(sys.argv[1]); mode=sys.argv[2] if len(sys.argv)>2 else ''
if mode == '--nasal-detail':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','variant']):
        for c,(a,pitch) in enumerate([(0,0),(0,-18),(35,-12)]):
            out.paste(render(base/(p+'.glb'),a,1.629,4100,0.,0.10,pitch),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | nose {a}°, elevation {pitch}°',fill='white')
    out.save(base/'nasal-detail.png')
    sys.exit(0)
if mode == '--lip-pigment':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','variant']):
        for c,a in enumerate([0,20,40]):
            out.paste(render(base/(p+'.glb'),a,1.596,3900,0.,0.095),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | lip pigment {a} degrees',fill='white')
    out.save(base/'lip-pigment.png')
    sys.exit(0)
if mode == '--lip-fullness':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,p in enumerate(['slim','neutral','full']):
        for r,a in enumerate([0,30]):
            out.paste(render(base/(p+'.glb'),a,1.596,3900,0.,0.095),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p.title()} | {a} degrees',fill='white')
    out.save(base/'lip-fullness.png')
    sys.exit(0)
if mode == '--expressions':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,p in enumerate(['frown','neutral','smile']):
        for r,a in enumerate([0,40]):
            out.paste(render(base/(p+'.glb'),a,1.61,2200),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p.title()} | {a} degrees',fill='white')
    out.save(base/'expressions-preview.png')
    sys.exit(0)
if mode == '--chest-depth':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,p in enumerate(['shallow','neutral','deep']):
        for r,a in enumerate([0,90]):
            out.paste(render(base/(p+'.glb'),a,1.20,660),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p.title()} chest | {a}°',fill='white')
    out.save(base/'chest-depth.png')
    sys.exit(0)
if mode == '--arm-length':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,p in enumerate(['short','neutral','long']):
        for r,a in enumerate([0,90]):
            out.paste(render(base/(p+'.glb'),a,.90,172),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p.title()} arms | {a}°',fill='white')
    out.save(base/'arm-length.png')
    sys.exit(0)
if mode == '--presets':
    out=Image.new('RGB',(4*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,p in enumerate(['balanced','longline','broad','compact']):
        for r,a in enumerate([0,90]):
            out.paste(render(base/(p+'.glb'),a,.90,172),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p.title()} | {a} degrees',fill='white')
    out.save(base/'presets-preview.png')
    sys.exit(0)
if mode == '--arm':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','variant']):
        for c,a in enumerate([0,45,90]):
            out.paste(render(base/(p+'.glb'),a,1.17,850,.24),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | arm {a} degrees',fill='white')
    out.save(base/'arm-preview.png')
    sys.exit(0)
if mode == '--legs':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','variant']):
        for c,a in enumerate([0,90,180]):
            out.paste(render(base/(p+'.glb'),a,.36,550,.10),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | lower leg {a} degrees',fill='white')
    out.save(base/'legs-preview.png')
    sys.exit(0)
if mode == '--toe-nails':
    out=Image.new('RGB',(3*368,2*398),(24,29,38));draw=ImageDraw.Draw(out)
    for r,p in enumerate(['before','after']):
        for c,(a,pitch) in enumerate([(0,55),(30,80),(70,30)]):
            out.paste(render(base/(p+'.glb'),a,.035,1950,.102,.14,pitch),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p.title()} | {a}°, elevation {pitch}°',fill='white')
    out.save(base/'toe-nails.png')
    sys.exit(0)
if mode == '--feet':
    out=Image.new('RGB',(3*368,398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,(a,pitch) in enumerate([(0,50),(55,35),(90,0)]):
        out.paste(render(base/'neutral.glb',a,.045,1150,.102,.075,pitch),(c*368,30))
        draw.text((c*368+12,8),f'Connected toes | {a}°, elevation {pitch}°',fill='white')
    out.save(base/'foot-closeups.png')
    sys.exit(0)
if mode == '--iris':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','variant']):
        for c,a in enumerate([0,25,50]):
            out.paste(render(base/(p+'.glb'),a,1.665,7500,.034,.09),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | iris {a} degrees',fill='white')
    out.save(base/'iris-closeups.png')
    sys.exit(0)
if mode == '--lashes':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','variant']):
        for c,a in enumerate([0,20,40]):
            out.paste(render(base/(p+'.glb'),a,1.665,5500,.034,.09),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | upper lashes {a} degrees',fill='white')
    out.save(base/'lashes-preview.png')
    sys.exit(0)
if mode == '--eyes':
    out=Image.new('RGB',(3*368,398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,a in enumerate([0,45,75]):
        out.paste(render(base/'neutral.glb',a,1.665,3500,.034),(c*368,30))
        draw.text((c*368+12,8),f'Integrated eye | {a}°',fill='white')
    out.save(base/'eye-closeups.png')
    sys.exit(0)
if mode == '--neck-width':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,p in enumerate(['narrow','neutral','wide']):
        for r,a in enumerate([0,75]):
            out.paste(render(base/(p+'.glb'),a,1.55,1000,0.,.015),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | {a} degrees',fill='white')
    out.save(base/'neck-width.png')
    sys.exit(0)
if mode == '--blink':
    out=Image.new('RGB',(4*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,p in enumerate(['alert','neutral','half','closed']):
        for r,a in enumerate([0,30]):
            out.paste(render(base/(p+'.glb'),a,1.666,2400,0.,.08),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | {a} degrees',fill='white')
    out.save(base/'lid-closure.png')
    sys.exit(0)
if mode == '--gaze':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','gaze']):
        for c,a in enumerate([0,25,45]):
            out.paste(render(base/(p+'.glb'),a,1.666,2400,0.,.08),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | {a} degrees',fill='white')
    out.save(base/'eye-gaze.png')
    sys.exit(0)
if mode == '--jaw-opening':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['closed','open']):
        for c,a in enumerate([0,25,55]):
            out.paste(render(base/(p+'.glb'),a,1.590,3200,0.,.085),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | jaw opening | {a} degrees',fill='white')
    out.save(base/'jaw-opening.png')
    sys.exit(0)
if mode == '--cheek-fold':
    out=Image.new('RGB',(4*368,3*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,val in enumerate([0,1000,-1000]):
        for c,(p,a) in enumerate([('before',0),('after',0),('before',32),('after',32)]):
            out.paste(render(base/(f'{p}-{val}.glb'),a,1.612,3600,0.,.085),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | smile {val} | {a} degrees',fill='white')
    out.save(base/'cheek-fold.png')
    sys.exit(0)
if mode == '--hair-pigment':
    out=Image.new('RGB',(4*368,3*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,style in enumerate([1,2,3]):
        for c,(p,a,pitch) in enumerate([('before',0,50),('after',0,50),('before',38,25),('after',38,25)]):
            out.paste(render(base/(f'{p}-{style}.glb'),a,1.745,1700,0.,0.,pitch),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | style {style} | elevation {pitch}',fill='white')
    out.save(base/'hair-pigment.png')
    sys.exit(0)
if mode == '--hair-part':
    out=Image.new('RGB',(4*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,style in enumerate([1,2]):
        for c,(p,a,pitch) in enumerate([('before',0,55),('after',0,55),('before',30,25),('after',30,25)]):
            out.paste(render(base/(f'{p}-{style}.glb'),a,1.755,1800,0.,0.,pitch),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | sweep {style} | elevation {pitch}',fill='white')
    out.save(base/'hair-part.png')
    sys.exit(0)
if mode == '--ear-pigment':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['before','after']):
        for c,a in enumerate([50,90,140]):
            out.paste(render(base/(p+'.glb'),a,1.65,2550,.06),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | original concha tint | {a} degrees',fill='white')
    out.save(base/'ear-pigment.png')
    sys.exit(0)
if mode == '--ears':
    out=Image.new('RGB',(3*368,398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,a in enumerate([50,90,140]):
        out.paste(render(base/'neutral.glb',a,1.65,1900,.06),(c*368,30))
        draw.text((c*368+12,8),f'Ear relief | {a}°',fill='white')
    out.save(base/'ear-closeups.png')
    sys.exit(0)
if mode == '--nail-beds':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['before','after']):
        for c,a in enumerate([160,180,200]):
            out.paste(render(base/(p+'.glb'),a,.78,2300,.36),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | distal fingers {a}°',fill='white')
    out.save(base/'nail-beds.png')
    sys.exit(0)
if mode == '--hand-pose':
    out=Image.new('RGB',(3*368,2*398),(24,29,38)); draw=ImageDraw.Draw(out)
    for r,p in enumerate(['neutral','hand']):
        for c,a in enumerate([0,45,160]):
            out.paste(render(base/(p+'.glb'),a,.82,1700,.35),(c*368,r*398+30))
            draw.text((c*368+12,r*398+8),f'{p} | {a}°',fill='white')
    out.save(base/'hand-pose.png')
    sys.exit(0)
if mode == '--hands':
    out=Image.new('RGB',(3*368,398),(24,29,38)); draw=ImageDraw.Draw(out)
    for c,a in enumerate([0,45,160]):
        out.paste(render(base/'neutral.glb',a,.82,1700,.35),(c*368,30))
        draw.text((c*368+12,8),f'Connected hand | {a}°',fill='white')
    out.save(base/'hand-closeups.png')
    sys.exit(0)
center_y,scale={'--body':(0.90,190),'--head':(1.66,1450),'--neck':(1.48,1250),'--torso':(1.24,680)}.get(mode,(1.56,700)); out=Image.new('RGB',(3*368,2*398),(24,29,38));draw=ImageDraw.Draw(out)
for r,p in enumerate(['neutral','variant']):
 for c,a in enumerate([0,40,90]):
  out.paste(render(base/(p+'.glb'),a,center_y,scale),(c*368,r*398+30));draw.text((c*368+12,r*398+8),f'{p} | {a} degrees',fill='white')
out.save(base/'bust-preview.png')
