// The service worker receives only build-produced files, never user content.
import { createHash } from 'node:crypto';
import { readFile, readdir, writeFile } from 'node:fs/promises';
import { relative, join } from 'node:path';

const compare=(a,b)=>a<b?-1:Number(a>b);
export function buildId(files, template){
  const hash=createHash('sha256').update(template);
  for(const [name,bytes] of [...files].sort(([a],[b])=>compare(a,b))){
    hash.update(JSON.stringify([name,bytes.length])).update(bytes);
  }
  return hash.digest('hex').slice(0,32);
}
export function workerSource(version, assets){
  return `/* Generated Formwright shell. User projects never enter Cache Storage. */
'use strict';
const VERSION=${JSON.stringify(version)};
const FILES=${JSON.stringify(assets)};
const scope=self.registration.scope;
const prefix='formwright-shell-v1:'+encodeURIComponent(scope)+':';
const name=prefix+VERSION;
const urls=new Set(FILES.map(file=>new URL(file.name,scope).href));
const shell=new URL('index.html',scope).href;
self.addEventListener('install',event=>{
  event.waitUntil((async()=>{
    const cache=await caches.open(name);
    // Fetch coherent bytes even when an HTTP cache or deployment is stale.
    const requests=FILES.map(file=>new Request(new URL(file.name,scope),{
      cache:'reload',credentials:'same-origin',redirect:'error',integrity:file.integrity
    }));
    await cache.addAll(requests);
  })());
});
self.addEventListener('activate',event=>{
  event.waitUntil((async()=>{
    // The old shell remains active until all old controlled tabs are closed.
    // Never touch any other application's cache or browser project storage.
    const keys=await caches.keys();
    await Promise.all(keys.filter(key=>key.startsWith(prefix)&&key!==name).map(key=>caches.delete(key)));
    await self.clients.claim();
  })());
});
self.addEventListener('fetch',event=>{
  const request=event.request;
  if(request.method!=='GET')return;
  const url=new URL(request.url);
  const scopeURL=new URL(scope);
  if(url.origin!==scopeURL.origin||!url.pathname.startsWith(scopeURL.pathname))return;
  const entry=request.mode==='navigate'&&(url.pathname===scopeURL.pathname||url.pathname===new URL(shell).pathname);
  if(!entry&&!urls.has(url.href))return;
  // A single worker version serves one complete matching build.
  // Unknown routes and network APIs are not intercepted or cached.
  event.respondWith((async()=>{
    const cache=await caches.open(name);
    return (await cache.match(entry?shell:url.href))||fetch(request);
  })());
});
`;
}
async function collect(dir, root){
  const files=[];
  for(const entry of await readdir(dir,{withFileTypes:true})){
    const path=join(dir,entry.name);
    if(entry.isDirectory())files.push(...await collect(path,root));
    else if(entry.isFile()){
      const name=relative(root,path).split(/[/\\]/).map(encodeURIComponent).join('/');
      if(name!=='sw.js')files.push([name,await readFile(path)]);
    }else throw Error('Unexpected non-file in static output: '+entry.name);
  }
  return files;
}
export async function generate(root){
  const files=await collect(root,root);
  const assets=files.map(([name,bytes])=>({name,integrity:'sha256-'+createHash('sha256').update(bytes).digest('base64')})).sort((a,b)=>compare(a.name,b.name));
  const names=assets.map(file=>file.name);
  for(const required of ['index.html','manifest.webmanifest','icon-192.png','icon-512.png']){
    if(!names.includes(required))throw Error('Missing offline asset: '+required);
  }
  if(!names.some(a=>a.endsWith('.wasm')))throw Error('Missing Wasm in app shell');
  const version=buildId(files,workerSource('template',assets));
  await writeFile(join(root,'sw.js'),workerSource(version,assets));
  console.log(`Offline shell ${version}: ${assets.length} files`);
}
