import test from 'node:test';
import assert from 'node:assert/strict';
import { workerSource, buildId } from '../scripts/offline-build.mjs';
import vm from 'node:vm';
import { createHash } from 'node:crypto';
import { mkdtemp, mkdir, writeFile, readFile, rm, symlink } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { generate } from '../scripts/offline-build.mjs';

test('content-addressed build identifier is deterministic and scope-independent',()=>{
  const files=[['index.html',Buffer.from('shell')],['_astro/studio.js',Buffer.from('script')]];
  assert.equal(buildId(files,'template'),buildId([...files].reverse(),'template'));
  assert.notEqual(buildId(files,'template'),buildId(files,'changed'));
  assert.notEqual(buildId(files,'template'),buildId([['index.html',Buffer.from('new')],files[1]],'template'));
});
function simulate(scope='https://example.test/formwright/'){
  const callbacks=new Map();
  const storage=new Map();
  let claimed=false;
  let addFails=false;
  const caches={
    async open(name){if(!storage.has(name))storage.set(name,new Map());const map=storage.get(name);return {
      async addAll(requests){
        if(addFails)throw Error('missing asset');
        for(const req of requests){
          assert.equal(req.cache,'reload');assert.equal(req.redirect,'error');
          assert.equal(req.credentials,'same-origin');
          assert.match(req.integrity,/^sha256-/);
          map.set(req.url,'cached '+req.url);
        }
      },
      async match(url){return map.get(typeof url==='string'?url:url.url);}
    }},
    async keys(){return [...storage.keys()]},
    async delete(name){return storage.delete(name)}
  };
  const self={registration:{scope},clients:{async claim(){claimed=true;}},addEventListener(type,handler){callbacks.set(type,handler)}};
  const assets=['index.html','manifest.webmanifest','_astro/studio.js'].map(name=>({name,integrity:'sha256-'+createHash('sha256').update(name).digest('base64')}));
  vm.runInNewContext(workerSource('new-build',assets),{self,caches,URL,Request,Set,encodeURIComponent});
  const prefix='formwright-shell-v1:'+encodeURIComponent(scope)+':';
  async function lifecycle(type){let result;callbacks.get(type)({waitUntil(p){result=p}});return await result;}
  async function fetch(url,mode='cors',method='GET'){let response;callbacks.get('fetch')({request:{url,method,mode},respondWith(p){response=p}});return await response;}
  return {storage,prefix,lifecycle,fetch,claimed:()=>claimed,fail:()=>{addFails=true}};
}
test('only own cache versions are retired after complete install',async()=>{
  const s=simulate();
  s.storage.set(s.prefix+'old',new Map());
  s.storage.set('other-app',new Map());
  s.storage.set('formwright-shell-v1:'+encodeURIComponent('https://example.test/')+':old',new Map());
  await s.lifecycle('install');
  assert(s.storage.has(s.prefix+'old'));
  assert(s.storage.has(s.prefix+'new-build'));
  await s.lifecycle('activate');
  assert(!s.storage.has(s.prefix+'old'));
  assert(s.storage.has('other-app'));
  assert(s.storage.has('formwright-shell-v1:'+encodeURIComponent('https://example.test/')+':old'));
  assert(s.claimed());
});
test('failed install preserves older working cache and never activates',async()=>{
  const s=simulate();
  s.storage.set(s.prefix+'old',new Map());
  s.fail();
  await assert.rejects(s.lifecycle('install'),/missing asset/);
  assert(s.storage.has(s.prefix+'old'));
  assert(!s.claimed());
});
test('only exact entry navigation and exact same-scope static assets are handled',async()=>{
  const s=simulate();
  await s.lifecycle('install');
  const scope='https://example.test/formwright/';
  assert.equal(await s.fetch(scope+'?backend=webgl','navigate'),'cached '+scope+'index.html');
  assert.equal(await s.fetch(scope+'index.html','navigate'),'cached '+scope+'index.html');
  assert.equal(await s.fetch(scope+'_astro/studio.js'),'cached '+scope+'_astro/studio.js');
  for(const url of ['https://elsewhere.test/formwright/','https://example.test/formwright-other/','https://example.test/formwright/unknown','https://example.test/formwright/_astro/studio.js?v=1']){
    assert.equal(await s.fetch(url,'navigate'),undefined);
  }
  assert.equal(await s.fetch(scope+'index.html','cors','POST'),undefined);
});

test('generator requires complete builds and outputs integrity and repeatable bytes',async()=>{
  const dir=await mkdtemp(join(tmpdir(),'formwright-cache-test-'));
  try{
    await assert.rejects(generate(dir),/Missing offline asset/);
    for(const file of ['index.html','manifest.webmanifest','icon-192.png','icon-512.png'])await writeFile(join(dir,file),file);
    await assert.rejects(generate(dir),/Missing Wasm/);
    await mkdir(join(dir,'_astro'));
    await writeFile(join(dir,'_astro','model.wasm'),'dummy compiled module');
    await generate(dir);
    const first=await readFile(join(dir,'sw.js'),'utf8');
    assert(first.includes('sha256-'+createHash('sha256').update('dummy compiled module').digest('base64')));
    await generate(dir);
    assert.equal(await readFile(join(dir,'sw.js'),'utf8'),first);
    await writeFile(join(dir,'index.html'),'new shell');
    await generate(dir);
    assert.notEqual(await readFile(join(dir,'sw.js'),'utf8'),first);
    await symlink(join(dir,'index.html'),join(dir,'foreign-link'));
    await assert.rejects(generate(dir),/Unexpected non-file/);
  }finally{await rm(dir,{recursive:true,force:true});}
});
