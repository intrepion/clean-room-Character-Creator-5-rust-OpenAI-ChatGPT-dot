import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';
async function load(page:Page,path:string){
  await page.goto(path);
  await expect(page.locator('#viewport')).toHaveAttribute('data-rendered','true',{timeout:30_000});
  await expect(page.locator('#backend')).toHaveText(/^(WebGPU|WebGL2)$/);
}
async function download(page:Page,id:string){
  const [file]=await Promise.all([page.waitForEvent('download'),page.locator(id).click()]);
  return readFile(await file.path());
}
async function holdSaveLock(page:Page){
  await page.evaluate(()=>{
    const gate=window as Window & {testSaveHeld?:boolean; testReleaseSave?:()=>void};
    void navigator.locks.request('formwright.project.v1',{mode:'exclusive'},async()=>{
      gate.testSaveHeld=true;
      await new Promise<void>(resolve=>{gate.testReleaseSave=resolve;});
    });
  });
  await expect.poll(()=>page.evaluate(()=>Boolean((window as Window & {testSaveHeld?:boolean}).testSaveHeld))).toBe(true);
  return ()=>page.evaluate(()=>{(window as Window & {testReleaseSave?:()=>void}).testReleaseSave?.();});
}
test('two tabs serialize saves and preserve the rejected project copy',async({page,context})=>{
  await load(page,'./?backend=webgl');
  const second=await context.newPage();
  await load(second,'./?backend=webgl');
  await page.locator('#morph-0').press('ArrowRight');
  await second.locator('#skin').selectOption('2');
  const firstCopy=await download(page,'#project');
  const secondCopy=await download(second,'#project');
  expect(firstCopy.equals(secondCopy)).toBe(false);

  // Hold the real same-origin exclusive lock to deterministically queue
  // both save requests. Without lock participation the first write leaks
  // through before release; no timing-dependent data race is needed.
  const release=await holdSaveLock(page);
  // Simulate a process-local stale localStorage cache even after the
  // first tab writes. The transaction must be the source of truth.
  for(const tab of [page,second])await tab.evaluate(()=>{
    const original=Storage.prototype.getItem;
    Storage.prototype.getItem=function(key){return key==='formwright.project.v1'?null:original.call(this,key);};
    (window as Window & {testRestoreGet?:()=>void}).testRestoreGet=()=>{Storage.prototype.getItem=original;};
  });
  await page.locator('#save').click();
  await second.locator('#save').click();
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBeNull();
  await expect(page.locator('#save')).toBeDisabled();
  await expect(second.locator('#save')).toBeDisabled();
  await release();
  await expect(page.locator('#save')).toBeEnabled();
  await expect(second.locator('#save')).toBeEnabled();
  const messages=[await page.locator('#state').textContent(),await second.locator('#state').textContent()];
  for(const tab of [page,second])await tab.evaluate(()=>{(window as Window & {testRestoreGet?:()=>void}).testRestoreGet?.();});
  expect(messages.filter(text=>text==='Saved locally')).toHaveLength(1);
  expect(messages.filter(text=>text?.includes('Save failed'))).toHaveLength(1);
  const firstWon=messages[0]==='Saved locally';
  const winner=firstWon?firstCopy:secondCopy;
  const loser=firstWon?second:page;
  const loserCopy=firstWon?secondCopy:firstCopy;
  await expect.poll(()=>page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(winner.toString('base64'));
  expect((await download(loser,'#project')).equals(loserCopy)).toBe(true);
  const reopened=await context.newPage();await load(reopened,'./?backend=webgl');
  expect((await download(reopened,'#project')).equals(winner)).toBe(true);
});

test('saving is fail-closed when exclusive lock support is unavailable',async({page})=>{
  await page.addInitScript(()=>Object.defineProperty(navigator,'locks',{value:undefined}));
  await load(page,'./?backend=webgl');
  await page.locator('#morph-0').press('ArrowRight');
  const expected=await download(page,'#project');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toContainText('Save failed');
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBeNull();
  expect((await download(page,'#project')).equals(expected)).toBe(true);
});

test('edits made while a save waits remain unsaved and recoverable',async({page})=>{
  await load(page,'./?backend=webgl');
  await page.locator('#morph-0').press('ArrowRight');
  const requested=await download(page,'#project');
  const release=await holdSaveLock(page);
  await page.locator('#save').click();
  await expect(page.locator('#save')).toBeDisabled();
  await page.locator('#morph-0').press('ArrowRight');
  const newer=await download(page,'#project');
  expect(newer.equals(requested)).toBe(false);
  await release();
  await expect(page.locator('#state')).toHaveText('Saved earlier snapshot. Newer edits are unsaved.');
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(requested.toString('base64'));
  expect((await download(page,'#project')).equals(newer)).toBe(true);
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(newer.toString('base64'));
});

test('storage failure preserves the previous save and releases the lock',async({page})=>{
  await load(page,'./?backend=webgl');
  await page.locator('#morph-0').press('ArrowRight');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const before=await page.evaluate(()=>localStorage.getItem('formwright.project.v1'));
  await page.locator('#morph-0').press('ArrowRight');
  const next=await download(page,'#project');
  await page.evaluate(()=>{
    const original=Storage.prototype.setItem;
    Storage.prototype.setItem=function(key,value){
      if(key==='formwright.project.v1')throw new DOMException('Injected storage failure','QuotaExceededError');
      original.call(this,key,value);
    };
    (window as Window & {testRestoreStorage?:()=>void}).testRestoreStorage=()=>{Storage.prototype.setItem=original;};
  });
  await page.locator('#save').click();
  await expect(page.locator('#state')).toContainText('Save failed');
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(before);
  expect((await download(page,'#project')).equals(next)).toBe(true);
  await page.evaluate(()=>{(window as Window & {testRestoreStorage?:()=>void}).testRestoreStorage?.();});
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(next.toString('base64'));
});

test('legacy localStorage project migrates once and transactional reload wins',async({page,browser})=>{
  await load(page,'./?backend=webgl');
  await page.locator('#morph-0').press('ArrowRight');
  const legacy=await download(page,'#project');
  const context=await browser.newContext();
  try{
    await context.addInitScript(encoded=>localStorage.setItem('formwright.project.v1',encoded),legacy.toString('base64'));
    const migrated=await context.newPage();
    await load(migrated,page.url());
    expect((await download(migrated,'#project')).equals(legacy)).toBe(true);
    await migrated.locator('#morph-0').press('ArrowRight');
    const changed=await download(migrated,'#project');
    await migrated.locator('#save').click();
    await expect(migrated.locator('#state')).toHaveText('Saved locally');
    // The init script deliberately reinstates the stale legacy mirror
    // on reload. The migrated transaction must remain authoritative.
    await migrated.reload();
    await expect(migrated.locator('#viewport')).toHaveAttribute('data-rendered','true');
    expect((await download(migrated,'#project')).equals(changed)).toBe(true);
  }finally{await context.close();}
});
