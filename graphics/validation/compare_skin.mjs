// Independent GLB consumer: reconstruct the bind->posed skin from exported
// JOINTS_0, WEIGHTS_0, inverse bind matrices and node-local transforms.
// Compare to the shared editor's static export, not to implementation code.
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
function load(path){
  const bytes=readFileSync(path);
  assert.equal(bytes.subarray(0,4).toString(),'glTF');
  const len=bytes.readUInt32LE(12);
  const doc=JSON.parse(bytes.subarray(20,20+len).toString());
  const binary=bytes.subarray(28+len);
  function accessor(id){
    const a=doc.accessors[id],v=doc.bufferViews[a.bufferView];
    const size={SCALAR:1,VEC2:2,VEC3:3,VEC4:4,MAT4:16}[a.type];
    if(v===undefined){assert.ok(a.sparse===undefined);return Array.from({length:a.count},()=>Array(size).fill(0));}
    const start=(v.byteOffset??0)+(a.byteOffset??0);
    const width={5121:1,5123:2,5125:4,5126:4}[a.componentType];
    const result=Array.from({length:a.count},(_,i)=>Array.from({length:size},(_,j)=>{
      const offset=start+i*(v.byteStride??size*width)+j*width;
      return a.componentType===5126?binary.readFloatLE(offset):a.componentType===5123?binary.readUInt16LE(offset):a.componentType===5121?binary.readUInt8(offset):binary.readUInt32LE(offset);
    }));
    return result;
  }
  return {doc,accessor};
}
const add=(a,b)=>a.map((x,i)=>x+b[i]);
const scale=(a,s)=>a.map(x=>x*s);
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
function rotate(q,v){
  const u=q.slice(0,3),t=scale(cross(u,v),2);
  return add(v,add(scale(t,q[3]),cross(u,t)));
}
function multiply(m,a,w){
  return [0,1,2].map(i=>m[i]*a[0]+m[i+4]*a[1]+m[i+8]*a[2]+m[i+12]*w);
}
const norm=a=>scale(a,1/Math.hypot(...a));
const [staticPath, riggedPath, edit]=process.argv.slice(2);
const stat=load(staticPath),rig=load(riggedPath);
const skin=rig.doc.skins[0],matrices=rig.accessor(skin.inverseBindMatrices),parent=new Map();
assert.equal(skin.joints.length,37);
assert.equal(rig.doc.nodes[skin.joints[35]].name,"Left eye");
assert.equal(rig.doc.nodes[skin.joints[36]].name,"Right eye");
for(const [i,n] of rig.doc.nodes.entries())for(const child of n.children??[])parent.set(child,i);
const targetIndex=edit?.startsWith('--expression-target=') ? Number(edit.split('=')[1]):undefined;
if(targetIndex!==undefined){
  assert.ok([0,1,2].includes(targetIndex));
  assert.deepEqual(rig.doc.meshes[0].extras.targetNames,['Eyes open','Eyes closed','Alert']);
  assert.deepEqual(rig.doc.meshes[0].weights,[0,0,0]);
}
const editedNodes=[];
if(edit!==undefined && targetIndex===undefined){
  assert.ok(edit==='--edit-left-elbow'||edit==='--edit-eye-gaze');
  const names=edit==='--edit-left-elbow'?['Left elbow']:['Left eye','Right eye'];
  // Independent imported transforms: elbow bend 45° or eye yaw 30°, pitch 20°.
  const yaw=Math.PI/12,pitch=-Math.PI/18;
  const rotation=edit==='--edit-left-elbow'?[-Math.sin(Math.PI/8),0,0,Math.cos(Math.PI/8)]:
    [Math.cos(yaw)*Math.sin(pitch),Math.sin(yaw)*Math.cos(pitch),-Math.sin(yaw)*Math.sin(pitch),Math.cos(yaw)*Math.cos(pitch)];
  for(const name of names){
    const node=rig.doc.nodes.find(n=>n.name===name);
    assert.ok(node,'missing editable joint '+name);
    const saved=node.rotation;
    assert.ok(saved.every((x,i)=>x===[0,0,0,1][i]),'edit fixture must be neutral');
    editedNodes.push({node,saved,rotation});
    node.rotation=rotation;
  }
}
function world(i,v,position){
  for(let id=i;id!==undefined;id=parent.get(id)){
    const node=rig.doc.nodes[id];
    v=rotate(node.rotation??[0,0,0,1],v);
    if(position)v=add(v,node.translation??[0,0,0]);
  }
  return v;
}
let vertices=0,maxPos=0,maxNorm=0,movedLeft=0,movedRight=0,maxOther=0,maxReset=0,morphed=0;
for(const [i,r] of rig.doc.meshes[0].primitives.entries()){
  const s=stat.doc.meshes[0].primitives[i],rs=r.attributes,ss=s.attributes;
  const pos=rig.accessor(rs.POSITION),normal=rig.accessor(rs.NORMAL);
  const ids=rig.accessor(rs.JOINTS_0),weights=rig.accessor(rs.WEIGHTS_0);
  const sp=stat.accessor(ss.POSITION),sn=stat.accessor(ss.NORMAL);
  assert.deepEqual(rig.accessor(r.indices),stat.accessor(s.indices));
  assert.deepEqual(rig.accessor(rs.TEXCOORD_0),stat.accessor(ss.TEXCOORD_0));
  assert.equal(pos.length,sp.length);
  if(rs.COLOR_0!==undefined && targetIndex===undefined){assert.deepEqual(rig.accessor(rs.COLOR_0),stat.accessor(ss.COLOR_0));}
  let dp,dn;
  if(targetIndex!==undefined){
    assert.equal(r.targets.length,3);
    dp=rig.accessor(r.targets[targetIndex].POSITION);
    dn=rig.accessor(r.targets[targetIndex].NORMAL);
    assert.equal(dp.length,pos.length); assert.equal(dn.length,normal.length);
    const material=rig.doc.materials[r.material].name;
    for(const [k,p] of dp.entries()){
      if(p.some(v=>v!==0)){
        assert.ok(['Eyelid skin','Upper lashes','Lower lashes'].includes(material));morphed++;
      }
      if(dn[k].some(v=>v!==0))assert.ok(['Eyelid skin','Upper lashes','Lower lashes'].includes(material));
    }
  }
  for(let j=0;j<pos.length;j++){
    assert.ok(Math.abs(weights[j].reduce((a,b)=>a+b,0)-1)<1e-6);
    let p=[0,0,0],n=[0,0,0];
    for(let k=0;k<4;k++){
      const w=weights[j][k],id=ids[j][k];
      assert.ok(w>=0&&id<skin.joints.length);
      if(w===0){assert.equal(id,0);continue;}
      p=add(p,scale(world(skin.joints[id],multiply(matrices[id],dp?add(pos[j],dp[j]):pos[j],1),true),w));
      n=add(n,scale(world(skin.joints[id],multiply(matrices[id],dn?add(normal[j],dn[j]):normal[j],0),false),w));
    }
    n=norm(n);
    maxPos=Math.max(maxPos,...p.map((x,k)=>Math.abs(x-sp[j][k])));
    maxNorm=Math.max(maxNorm,...n.map((x,k)=>Math.abs(x-sn[j][k])));
    if(editedNodes.length){
      const movement=Math.hypot(...p.map((x,k)=>x-pos[j][k]));
      if(edit==='--edit-eye-gaze'){
        const material=rig.doc.materials[r.material].name;
        if(['Sclera','Iris','Pupil'].includes(material)){
          assert.ok(ids[j][0]===35||ids[j][0]===36);
          assert.equal(weights[j][0],1);
          if(movement>.001){if(ids[j][0]===35)movedLeft++;else movedRight++;}
        }else maxOther=Math.max(maxOther,movement);
      }else if(pos[j][0]<-.28&&pos[j][1]<1.0&&pos[j][1]>.7){
        if(movement>.02)movedLeft++;
      }else if(pos[j][0]>.05)maxOther=Math.max(maxOther,movement);
      for(const {node,saved} of editedNodes)node.rotation=saved;
      let reset=[0,0,0];
      for(let k=0;k<4;k++){
        const w=weights[j][k],id=ids[j][k];
        if(w===0)continue;
        reset=add(reset,scale(world(skin.joints[id],multiply(matrices[id],pos[j],1),true),w));
      }
      maxReset=Math.max(maxReset,...reset.map((x,k)=>Math.abs(x-pos[j][k])));
      for(const {node,rotation} of editedNodes)node.rotation=rotation;
    }
    vertices++;
  }
}
assert.ok(maxPos<0.00002,`skin position error ${maxPos}`);
assert.ok(maxNorm<0.00002,`skin normal error ${maxNorm}`);
if(editedNodes.length){
  if(edit==='--edit-eye-gaze')assert.ok(movedLeft>100&&movedRight>100,'both eyes must respond to imported eye edits');
  else assert.ok(movedLeft>100,'left hand and forearm must respond to imported bone edit');
  assert.ok(maxOther<.00002,'opposite side must remain unchanged');
  assert.ok(maxReset<.00002,'reset must recover exact bind geometry');
}
console.log(JSON.stringify({vertices,maxPos,maxNorm,matched:true,...(targetIndex!==undefined?{targetIndex,morphed}:{}),...(editedNodes.length?{movedLeft,movedRight,maxOther,maxReset}: {})}));
