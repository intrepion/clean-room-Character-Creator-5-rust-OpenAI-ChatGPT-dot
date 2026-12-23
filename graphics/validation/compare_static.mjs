// Compare exported static mesh content across native and Wasm implementations.
// Floating point tolerance accounts for the platform arithmetic, not topology.
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';

function load(path) {
  const bytes=readFileSync(path);
  assert.equal(bytes.subarray(0,4).toString(),'glTF');
  const length=bytes.readUInt32LE(12);
  const doc=JSON.parse(bytes.subarray(20,20+length));
  const bin=bytes.subarray(28+length);
  function accessor(id) {
    const a=doc.accessors[id],v=doc.bufferViews[a.bufferView];
    const dimensions={SCALAR:1,VEC2:2,VEC3:3,VEC4:4}[a.type];
    const width={5121:1,5123:2,5125:4,5126:4}[a.componentType];
    assert.ok(dimensions && width);
    const start=(v.byteOffset??0)+(a.byteOffset??0);
    const values=Array.from({length:a.count*dimensions},(_,i)=>{
      const index=Math.floor(i/dimensions), component=i%dimensions;
      const offset=start+index*(v.byteStride??dimensions*width)+component*width;
      return a.componentType===5126?bin.readFloatLE(offset):a.componentType===5125?bin.readUInt32LE(offset):a.componentType===5123?bin.readUInt16LE(offset):bin.readUInt8(offset);
    });
    return {componentType:a.componentType, type:a.type, count:a.count, normalized:a.normalized??false, values};
  }
  assert.ok(!doc.skins?.length);
  return {doc,accessor};
}
const [left,right]=process.argv.slice(2).map(load);
assert.deepEqual(left.doc.materials,right.doc.materials);
const a=left.doc.meshes[0].primitives,b=right.doc.meshes[0].primitives;
assert.equal(a.length,b.length);
const maximum={POSITION:0,NORMAL:0,TEXCOORD_0:0};
let vertices=0;
for(let i=0;i<a.length;i++){
  assert.equal(a[i].material,b[i].material);
  assert.equal(a[i].mode??4,b[i].mode??4);
  assert.deepEqual(left.accessor(a[i].indices),right.accessor(b[i].indices));
  assert.deepEqual(Object.keys(a[i].attributes).sort(),Object.keys(b[i].attributes).sort());
  for(const name of Object.keys(a[i].attributes)){
    const {values:x,...xm}=left.accessor(a[i].attributes[name]),{values:y,...ym}=right.accessor(b[i].attributes[name]);
    assert.deepEqual(xm,ym);
    if(name==='POSITION') vertices+=xm.count;
    if(xm.componentType!==5126){assert.deepEqual(x,y);continue;}
    assert.ok(name in maximum,`unsupported float attribute ${name}`);
    for(let j=0;j<x.length;j++){
      assert.ok(Number.isFinite(x[j]) && Number.isFinite(y[j]));
      maximum[name]=Math.max(maximum[name],Math.abs(x[j]-y[j]));
    }
  }
}
assert.ok(maximum.POSITION<2e-6 && maximum.NORMAL<1e-5 && maximum.TEXCOORD_0<2e-6,JSON.stringify(maximum));
console.log(JSON.stringify({vertices,maximum,matched:true}));
