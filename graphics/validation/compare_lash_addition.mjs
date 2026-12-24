// Verify the only new GLB primitive is the original lower lash mesh;
// existing material, index, vertex, skin and morph-target accessor data
// must remain exactly unchanged, independent of relocated buffer offsets.
import fs from 'node:fs';
import assert from 'node:assert/strict';
function load(path){
 const bytes=fs.readFileSync(path);assert.equal(bytes.subarray(0,4).toString(),'glTF');
 const n=bytes.readUInt32LE(12),doc=JSON.parse(bytes.subarray(20,20+n)),bin=bytes.subarray(28+n);
 function accessor(id){
  const a=doc.accessors[id],v=doc.bufferViews[a.bufferView];
  const count={SCALAR:1,VEC2:2,VEC3:3,VEC4:4,MAT4:16}[a.type],size={5121:1,5123:2,5125:4,5126:4}[a.componentType];
  assert.ok(count&&size);assert.equal(a.sparse,undefined);
  const meta={...a};delete meta.bufferView;delete meta.byteOffset;
  const data=Buffer.alloc(a.count*count*size);
  if(v)for(let i=0;i<a.count;i++){const offset=(v.byteOffset??0)+(a.byteOffset??0)+i*(v.byteStride??count*size);bin.copy(data,i*count*size,offset,offset+count*size);}
  return {meta,data};
 }
 return {doc,accessor};
}
const [before,after]=process.argv.slice(2).map(load);
const a=before.doc.meshes[0],b=after.doc.meshes[0];
assert.equal(b.primitives.length,a.primitives.length+1);assert.deepEqual(a.weights,b.weights);assert.deepEqual(a.extras,b.extras);
assert.deepEqual(before.doc.nodes,after.doc.nodes);
if(before.doc.skins){
 assert.equal(after.doc.skins.length,before.doc.skins.length);
 for(const [i,old] of before.doc.skins.entries()){
  const next=after.doc.skins[i];assert.deepEqual(old.joints,next.joints);assert.equal(old.skeleton,next.skeleton);
  assert.deepEqual(before.accessor(old.inverseBindMatrices),after.accessor(next.inverseBindMatrices));
 }
}
for(const [i,p] of a.primitives.entries()){
 const q=b.primitives[i];assert.deepEqual(before.doc.materials[p.material],after.doc.materials[q.material]);
 assert.equal(p.mode??4,q.mode??4);assert.deepEqual(before.accessor(p.indices),after.accessor(q.indices));
 assert.deepEqual(Object.keys(p.attributes),Object.keys(q.attributes));
 for(const k of Object.keys(p.attributes))assert.deepEqual(before.accessor(p.attributes[k]),after.accessor(q.attributes[k]),'existing '+i+' '+k);
 assert.equal(p.targets?.length,q.targets?.length);
 for(const [j,t] of (p.targets??[]).entries())for(const k of Object.keys(t))assert.deepEqual(before.accessor(t[k]),after.accessor(q.targets[j][k]),'existing target '+i+' '+j+' '+k);
}
const lower=b.primitives.at(-1);
assert.equal(after.doc.materials[lower.material].name,'Lower lashes');
assert.equal(after.accessor(lower.attributes.POSITION).meta.count,154);
assert.equal(after.accessor(lower.indices).meta.count,660);
if(b.weights)assert.equal(lower.targets.length,3);
console.log(JSON.stringify({unchangedPrimitives:a.primitives.length,addedVertices:154,addedTriangles:220,extraBytes:fs.statSync(process.argv[3]).size-fs.statSync(process.argv[2]).size}));
