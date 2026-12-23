import {chromium} from 'playwright';
import assert from 'node:assert/strict';
import {writeFile} from 'node:fs/promises';
const origin=process.argv[2],samples=[];
for(let i=0;i<10;i++)for(const variant of (i%2?['latest','baseline']:['baseline','latest'])){
  const browser=await chromium.launch({headless:true,executablePath:'/usr/bin/chromium',args:['--use-gl=angle','--use-angle=swiftshader','--disable-dev-shm-usage']});
  try{
    const page=await browser.newPage({viewport:{width:1200,height:800}});
    await page.goto(origin+'/probe.html');
    const result=await page.evaluate(async ({variant})=>{
      const mod=await import(`/${variant}/formwright_web.js`);await mod.default();
      const model=new mod.BrowserModel();const studio=await mod.BrowserStudio.create(document.querySelector('canvas'),true);
      if(studio.backend()!=='WebGL2')throw Error('backend');
      const draw=()=>{if(!studio.draw(model,0,0,3.4,0,false))throw Error('draw')};
      const start=performance.now();draw();const first=performance.now()-start;
      const original=model.morph(0);let t=performance.now();for(let k=0;k<8;k++){if(!model.set_morph(0,original+(k<4?k+1:7-k)*10))throw Error('edit');draw()}const edits=performance.now()-t;
      t=performance.now();const glb=model.glb();const export_ms=performance.now()-t;
      if(model.morph(0)!==original || String.fromCharCode(...glb.slice(0,4))!=='glTF')throw Error('fixture');
      const digest=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',glb)),x=>x.toString(16).padStart(2,'0')).join('');
      return {first_draw_ms:first,eight_edit_draws_ms:edits,export_ms,glb_bytes:glb.length,sha256:digest};
    },{variant});samples.push({iteration:i+1,variant,...result});
  }finally{await browser.close()}
}
for(const variant of ['baseline','latest'])assert.equal(new Set(samples.filter(s=>s.variant===variant).map(s=>s.sha256)).size,1);
await writeFile(process.argv[3],JSON.stringify(samples,null,2));
