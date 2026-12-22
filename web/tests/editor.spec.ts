import { expect, test, type Page } from '@playwright/test';
import { readFile, writeFile } from 'node:fs/promises';
async function load(page:Page,path:string){
  await page.goto(path);
  await expect(page.locator('#viewport')).toHaveAttribute('data-rendered','true',{timeout:30_000});
  await expect(page.locator('#backend')).toHaveText(/^(WebGPU|WebGL2)$/);
}
async function download(page:Page,id:string){
  const [file]=await Promise.all([page.waitForEvent('download'),page.locator(id).click()]);
  return readFile(await file.path());
}
async function changedFrame(page:Page, action:()=>Promise<unknown>){
  const old=Number(await page.locator('#viewport').getAttribute('data-frame'));
  await action();
  await expect.poll(async()=>Number(await page.locator('#viewport').getAttribute('data-frame'))).toBeGreaterThan(old);
}
test('real WebGL2 editor: keyboard, palette, orbit, resize, save and export',async({page},info)=>{
  const errors:string[]=[];
  page.on('pageerror',e=>errors.push(String(e)));
  await load(page,'./?backend=webgl');
  await expect(page.locator('#backend')).toHaveText('WebGL2');
  const canvas=page.locator('#viewport');
  const front=await canvas.screenshot({path:info.outputPath('front.png')});
  expect(front.length).toBeGreaterThan(2000);
  await changedFrame(page,()=>page.locator('#morph-0').press('ArrowRight'));
  await expect(page.locator('#value-0')).toHaveText('100');
  await changedFrame(page,()=>page.locator('#skin').selectOption('1'));
  const edited=await canvas.screenshot({path:info.outputPath('edited.png')});
  expect(edited.equals(front)).toBe(false);
  await changedFrame(page,()=>canvas.press('ArrowRight'));
  const turned=await canvas.screenshot({path:info.outputPath('orbit.png')});
  expect(turned.equals(edited)).toBe(false);
  await changedFrame(page,()=>page.locator('#undo').click());
  await expect(page.locator('#skin')).toHaveValue('0');
  await changedFrame(page,()=>page.locator('#redo').click());
  await expect(page.locator('#skin')).toHaveValue('1');
  await changedFrame(page,()=>page.setViewportSize({width:640,height:900}));
  await canvas.screenshot({path:info.outputPath('resized.png')});
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const project=await download(page,'#project');
  expect(project.length).toBe(44);
  expect(project.subarray(0,8).toString()).toBe('FWRIGHT1');
  expect(project.readInt16LE(8)).toBe(100);
  expect(project[32]).toBe(1);
  const glb=await download(page,'#export');
  expect(glb.subarray(0,4).toString()).toBe('glTF');
  expect(glb.length).toBeGreaterThan(100_000);
  await writeFile(info.outputPath('character.glb'),glb);
  await writeFile(info.outputPath('character.formwright'),project);
  await page.reload();
  await expect(canvas).toHaveAttribute('data-rendered','true');
  await expect(page.locator('#value-0')).toHaveText('100');
  await expect(page.locator('#skin')).toHaveValue('1');
  expect((await download(page,'#project')).equals(project)).toBe(true);
  expect((await download(page,'#export')).equals(glb)).toBe(true);
  expect(errors).toEqual([]);
});
test('default renderer and same-origin conflict protects a newer save', async({page,context},info)=>{
  const errors:string[]=[];
  page.on('pageerror',e=>errors.push(String(e)));
  await load(page,'./');
  await expect(page.locator('#backend')).toHaveText('WebGL2');
  await expect.poll(async()=> (await page.locator('#viewport').screenshot()).length,{timeout:10_000}).toBeGreaterThan(5000);
  await page.locator('#viewport').screenshot({path:info.outputPath('default.png')});
  await page.screenshot({path:info.outputPath('studio.png')});
  const stale=await context.newPage();
  await load(stale,'./?backend=webgl');
  await page.locator('#morph-0').press('ArrowRight');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const before=await page.evaluate(()=>localStorage.getItem('formwright.project.v1'));
  await stale.locator('#skin').selectOption('2');
  await stale.locator('#save').click();
  await expect(stale.locator('#state')).toContainText('Save failed');
  expect(await page.evaluate(()=>localStorage.getItem('formwright.project.v1'))).toBe(before);
  expect((await download(stale,'#project'))[32]).toBe(2);
  expect(errors).toEqual([]);
});

test('fitted outfit controls change actual displayed geometry and preserve selected style',async({page},info)=>{
  await load(page,'./');
  const canvas=page.locator('#viewport');
  const neutral=await canvas.screenshot({path:info.outputPath('outfit-jersey.png')});
  await changedFrame(page,()=>page.locator('#outfit').selectOption('1'));
  const long=await canvas.screenshot({path:info.outputPath('outfit-long-sleeve.png')});
  expect(long.equals(neutral)).toBe(false);
  await changedFrame(page,()=>page.locator('#outfit').selectOption('2'));
  const shorts=await canvas.screenshot({path:info.outputPath('outfit-shorts.png')});
  expect(shorts.equals(long)).toBe(false);
  await changedFrame(page,()=>page.locator('#undo').click());
  await expect(page.locator('#outfit')).toHaveValue('1');
  await changedFrame(page,()=>page.locator('#redo').click());
  await expect(page.locator('#outfit')).toHaveValue('2');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  const project=await download(page,'#project');
  expect(project[35]).toBe(2);
  await page.reload();
  await expect(canvas).toHaveAttribute('data-rendered','true');
  await expect(page.locator('#outfit')).toHaveValue('2');
  expect((await download(page,'#project')).equals(project)).toBe(true);
  const glb=await download(page,'#export');
  await writeFile(info.outputPath('outfit.glb'),glb);
});
