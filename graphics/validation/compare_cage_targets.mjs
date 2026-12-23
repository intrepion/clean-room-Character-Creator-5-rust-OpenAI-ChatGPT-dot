// Independently compare an exported fixed-index shape cage and its endpoint
// meshes, without using the Rust encoder or third-party glTF libraries.
import fs from 'node:fs';
import assert from 'node:assert/strict';
function read(path){
  const b=fs.readFileSync(path);
  assert.equal(b.toString('ascii',0,4),'glTF');
  const n=b.readUInt32LE(12), doc=JSON.parse(b.toString('utf8',20,20+n));
  const data=b.subarray(28+n), p=doc.meshes[0].primitives[0];
  assert.equal(doc.meshes[0].primitives.length,1);
  const accessor=(id)=>{
    const a=doc.accessors[id],size=a.type==='VEC3'?3:a.type==='VEC2'?2:1;
    if(a.bufferView===undefined) return Array(a.count*size).fill(0);
    const v=doc.bufferViews[a.bufferView],start=(v.byteOffset??0)+(a.byteOffset??0);
    return Array.from({length:a.count*size},(_,i)=>a.componentType===5126?data.readFloatLE(start+i*4):data.readUInt32LE(start+i*4));
  };
  return {doc,p,accessor};
}
const [morph,base,min,max]=process.argv.slice(2).map(read);
assert.deepEqual(morph.doc.meshes[0].weights,[0,0]);
assert.equal(morph.p.targets.length,2);
assert.equal(morph.doc.skins,undefined);
for(const other of [base,min,max]){
  assert.deepEqual(morph.accessor(morph.p.indices),other.accessor(other.p.indices));
  assert.deepEqual(morph.accessor(morph.p.attributes.TEXCOORD_0),other.accessor(other.p.attributes.TEXCOORD_0));
}
let maxPos=0,maxNorm=0;
for(const attr of ['POSITION','NORMAL']){
  const source=morph.accessor(morph.p.attributes[attr]);
  assert.deepEqual(source,base.accessor(base.p.attributes[attr]));
  for(const [i,end] of [min,max].entries()){
    const delta=morph.accessor(morph.p.targets[i][attr]),expected=end.accessor(end.p.attributes[attr]);
    assert.equal(source.length,delta.length);assert.equal(source.length,expected.length);
    let maxErr=0;
    for(let j=0;j<source.length;j++) maxErr=Math.max(maxErr,Math.abs(Math.fround(source[j]+delta[j])-expected[j]));
    if(attr==='POSITION')maxPos=Math.max(maxPos,maxErr);else maxNorm=Math.max(maxNorm,maxErr);
  }
}
assert(maxPos<1e-6&&maxNorm<1e-6);
console.log(JSON.stringify({vertices:morph.accessor(morph.p.attributes.POSITION).length/3,targets:morph.doc.meshes[0].extras.targetNames,maxPos,maxNorm,exactTopology:true}));
