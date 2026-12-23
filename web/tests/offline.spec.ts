import { chromium, expect, test, type Page } from '@playwright/test';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, basename } from 'node:path';
import { generate } from '../scripts/offline-build.mjs';
async function load(page:Page){
  await page.goto('./');
  await expect(page.locator('#viewport')).toHaveAttribute('data-rendered','true',{timeout:30_000});
  await expect(page.locator('#backend')).toHaveText('WebGL2');
}
async function downloaded(page:Page,id:string){
  const [file]=await Promise.all([page.waitForEvent('download'),page.locator(id).click()]);
  return readFile(await file.path());
}
test('installed scope reloads offline, edits and exports without a network',async({page,context},info)=>{
  const errors:string[]=[];
  page.on('pageerror',e=>errors.push(String(e)));
  await load(page);
  await expect(page.locator('#offline-state')).toHaveText('Ready offline',{timeout:30_000});
  const shell=await page.evaluate(async()=>{
    const reg=await navigator.serviceWorker.ready;
    const link=document.querySelector<HTMLLinkElement>('link[rel=manifest]')!;
    const manifest=await (await fetch(link.href)).json();
    return {scope:reg.scope,controlled:!!navigator.serviceWorker.controller,manifest,keys:await caches.keys()};
  });
  expect(shell.controlled).toBe(true);
  expect(shell.scope).toBe(new URL('./',page.url()).href);
  expect(shell.manifest.start_url).toBe('./');
  expect(shell.manifest.scope).toBe('./');
  expect(shell.manifest.display).toBe('standalone');
  expect(shell.manifest.icons.map((i:{sizes:string})=>i.sizes)).toContain('512x512');
  expect(shell.keys.some(k=>k.startsWith('formwright-shell-v1:'))).toBe(true);
  const devtools=await context.newCDPSession(page);
  const manifestStatus=await devtools.send('Page.getAppManifest');
  expect(manifestStatus.errors).toEqual([]);
  const installability=await devtools.send('Page.getInstallabilityErrors');
  expect(installability.installabilityErrors.filter(e=>e.errorId!=='in-incognito')).toEqual([]);
  await devtools.detach();
  await page.locator('#morph-0').press('ArrowRight');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const before=await downloaded(page,'#project');
  await context.setOffline(true);
  await page.reload();
  await expect(page.locator('#viewport')).toHaveAttribute('data-rendered','true',{timeout:30_000});
  await expect(page.locator('#value-0')).toHaveText('100');
  expect((await downloaded(page,'#project')).equals(before)).toBe(true);
  await page.locator('#skin').selectOption('3');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const glb=await downloaded(page,'#export');
  expect(glb.subarray(0,4).toString()).toBe('glTF');
  await page.reload();
  await expect(page.locator('#viewport')).toHaveAttribute('data-rendered','true');
  await expect(page.locator('#skin')).toHaveValue('3');
  expect((await downloaded(page,'#export')).equals(glb)).toBe(true);
  await page.screenshot({path:info.outputPath('offline-reopen.png')});
  expect(errors).toEqual([]);
  // A worker for Formwright must not treat unrelated navigation as its shell.
  await expect(page.evaluate(()=>fetch('/outside-formwright-scope').then(()=>false,()=>true))).resolves.toBe(true);
});
test('valid project import is explicit and corrupt data never replaces the model',async({page})=>{
  await load(page);
  await page.locator('#morph-0').press('ArrowRight');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const saved=await downloaded(page,'#project');
  await page.locator('#morph-0').press('ArrowRight');
  const dirty=await downloaded(page,'#project');
  expect(dirty.equals(saved)).toBe(false);
  const input=page.locator('#import-file');
  await input.setInputFiles({name:'corrupt.formwright',mimeType:'application/octet-stream',buffer:Buffer.alloc(44)});
  await expect(page.locator('#state')).toContainText('Import failed');
  expect((await downloaded(page,'#project')).equals(dirty)).toBe(true);
  await input.setInputFiles({name:'good.formwright',mimeType:'application/octet-stream',buffer:saved});
  await expect(page.locator('#import-confirm')).toBeVisible();
  expect((await downloaded(page,'#project')).equals(dirty)).toBe(true);
  await page.locator('#import-cancel').click();
  expect((await downloaded(page,'#project')).equals(dirty)).toBe(true);
  await input.setInputFiles({name:'good.formwright',mimeType:'application/octet-stream',buffer:saved});
  await page.locator('#import-confirm').click();
  await expect(page.locator('#value-0')).toHaveText('100');
  expect((await downloaded(page,'#project')).equals(saved)).toBe(true);
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(saved.toString('base64'));
});

test('coherent worker update waits for old tabs and preserves unrelated caches and project', async({page,context})=>{
  await load(page);
  await expect(page.locator('#offline-state')).toHaveText('Ready offline');
  const cd=process.env.FORMWRIGHT_TEST_DIST;
  expect(cd&&basename(cd).startsWith('formwright-browser-test-')).toBeTruthy();
  const directory=cd!;
  const index=join(directory,'index.html');
  const worker=join(directory,'sw.js');
  const oldIndex=await readFile(index);
  const oldWorker=await readFile(worker);
  const root=await page.evaluate(async()=>(await navigator.serviceWorker.ready).scope);
  const sibling=root+'unrelated/';
  const siblingCache='formwright-shell-v1:'+encodeURIComponent(sibling)+':unrelated';
  await page.evaluate(async({siblingCache})=>{
    await caches.open('unrelated-demo');
    await caches.open(siblingCache);
  },{siblingCache});
  await page.locator('#morph-0').press('ArrowRight');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const previous=await page.evaluate(()=>localStorage.getItem('formwright.project.v1'));
  const oldCache=await page.evaluate(async root=>(await caches.keys()).find(k=>k.startsWith('formwright-shell-v1:'+encodeURIComponent(root)+':')),root);
  expect(oldCache).toBeTruthy();
  try{
    const changed=oldIndex.toString().replace('<head>','<head><meta name="shell-version-test" content="new">');
    expect(changed).not.toEqual(oldIndex.toString());
    await writeFile(index,changed);
    await generate(directory);
    await page.evaluate(async()=>{await (await navigator.serviceWorker.ready).update();});
    await expect.poll(async()=>page.evaluate(async()=>!!(await navigator.serviceWorker.ready).waiting)).toBe(true);
    await expect(page.locator('#offline-state')).toContainText('Update ready');
    // While the old tab controls the request it must serve its own cached HTML.
    await context.setOffline(true);
    expect(await page.evaluate(async()=>await (await fetch('./index.html')).text())).not.toContain('shell-version-test');
    expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(previous);
    await context.setOffline(false);
    await page.close();
    const latest=await context.newPage();
    try{
      await load(latest);
      await expect.poll(async()=>{
        const marker=await latest.locator('meta[name=shell-version-test]').count();
        if(!marker)await latest.reload();
        return marker;
      }).toBe(1);
      await expect(latest.locator('#viewport')).toHaveAttribute('data-rendered','true');
      await expect(latest.locator('#value-0')).toHaveText('100');
      const keys=await latest.evaluate(()=>caches.keys());
      expect(keys).toContain('unrelated-demo');
      expect(keys).toContain(siblingCache);
      expect(keys).not.toContain(oldCache);
      expect(keys.filter(k=>k.startsWith('formwright-shell-v1:'+encodeURIComponent(root)+':'))).toHaveLength(1);
    }finally{await latest.close();}
  }finally{
    await context.setOffline(false);
    await writeFile(index,oldIndex);
    await writeFile(worker,oldWorker);
  }
});

test('Chromium persistent test profile reports no manifest or installability errors',async({baseURL})=>{
  const directory=await mkdtemp(join(tmpdir(),'formwright-installability-profile-'));
  const context=await chromium.launchPersistentContext(directory,{
    headless:true,
    ...(process.env.FORMWRIGHT_CHROMIUM?{executablePath:process.env.FORMWRIGHT_CHROMIUM}:{}),
    args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--disable-dev-shm-usage'],
  });
  try{
    const page=context.pages()[0]??await context.newPage();
    await page.goto(baseURL!);
    await expect(page.locator('#offline-state')).toHaveText('Ready offline',{timeout:30_000});
    const cdp=await context.newCDPSession(page);
    expect((await cdp.send('Page.getAppManifest')).errors).toEqual([]);
    expect((await cdp.send('Page.getInstallabilityErrors')).installabilityErrors).toEqual([]);
    await cdp.detach();
  }finally{await context.close();await rm(directory,{recursive:true,force:true});}
});
