// Independently cross-check the native preview packet against actual GLB bytes.
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const [packetName, glbName] = process.argv.slice(2);
const packet=readFileSync(packetName), glb=readFileSync(glbName);
assert.equal(packet.subarray(0,8).toString(),'FWVIEW02');
assert.equal(glb.subarray(0,4).toString(),'glTF');
const vertexCount=packet.readUInt32LE(8), indexCount=packet.readUInt32LE(12);
assert.equal(packet.length,16+32*vertexCount+4*indexCount);
const jsonLength=glb.readUInt32LE(12);
const doc=JSON.parse(glb.subarray(20,20+jsonLength));
const bin=glb.subarray(28+jsonLength);
function values(id,type,components){
  const a=doc.accessors[id], v=doc.bufferViews[a.bufferView];
  assert.equal(a.componentType,type);
  const width=type===5121?1:4, start=(v.byteOffset??0)+(a.byteOffset??0);
  return Array.from({length:a.count},(_,i)=>Array.from({length:components},(_,k)=>{
    const off=start+i*(v.byteStride??width*components)+width*k;
    return type===5121?bin.readUInt8(off):type===5125?bin.readUInt32LE(off):bin.readFloatLE(off);
  }));
}
let vertices=0, indices=0,maxColor=0,maxRoughness=0;
for(const p of doc.meshes[0].primitives){
  const positions=values(p.attributes.POSITION,5126,3), normals=values(p.attributes.NORMAL,5126,3);
  const tint=p.attributes.COLOR_0===undefined?null:values(p.attributes.COLOR_0,5121,4);
  const color=doc.materials[p.material].pbrMetallicRoughness.baseColorFactor;
  assert.equal(normals.length,positions.length);
  for(let j=0;j<positions.length;j++){
    let offset=16+32*(vertices+j);
    for(const value of [...positions[j],...normals[j]]){
      assert.equal(packet.readFloatLE(offset),value);offset+=4;
    }
    for(let k=0;k<3;k++){
      const expected=Math.fround(Math.fround(color[k])*Math.fround((tint?.[j][k]??255)/255));
      const actual=packet.readUInt16LE(offset)/65535;offset+=2;
      maxColor=Math.max(maxColor,Math.abs(actual-expected));
    }
    const roughness=doc.materials[p.material].pbrMetallicRoughness.roughnessFactor;
    maxRoughness=Math.max(maxRoughness,Math.abs(packet.readUInt16LE(offset)/65535-roughness));
  }
  for(const [index] of values(p.indices,5125,1)){
    assert.equal(packet.readUInt32LE(16+vertexCount*32+indices*4),vertices+index);
    indices++;
  }
  vertices+=positions.length;
}
assert.equal(vertices,vertexCount);assert.equal(indices,indexCount);
assert.ok(maxColor<=1/65535);assert.ok(maxRoughness<=1/65535);
console.log(JSON.stringify({vertices,indices,bytes:packet.length,maxColor,maxRoughness,matched:true}));
