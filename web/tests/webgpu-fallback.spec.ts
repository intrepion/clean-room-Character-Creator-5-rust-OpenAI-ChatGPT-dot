import {expect,test} from '@playwright/test';

test('failed WebGPU surface/readback uses a fresh WebGL2 canvas and preserves controls',async({page})=>{
  await page.addInitScript(()=>{
    const proto=HTMLCanvasElement.prototype;
    const original=proto.getContext;
    (window as any).__gpuCanvas=null;
    (window as any).__gpuFailureInjected=false;
    proto.getContext=function(kind:string,...args:unknown[]){
      const result=(original as any).call(this,kind,...args);
      if(kind==='webgpu'&&result){
        (window as any).__gpuCanvas=this;
        const buffer=(window as any).GPUBuffer?.prototype;
        if(buffer){
          const map=buffer.mapAsync;
          buffer.mapAsync=function(...params:unknown[]){
            if(!(window as any).__gpuFailureInjected){
              (window as any).__gpuFailureInjected=true;
              return Promise.reject(new DOMException('Injected GPU readback failure','AbortError'));
            }
            return map.apply(this,params);
          };
        }
      }
      return result;
    } as typeof proto.getContext;
  });
  await page.goto('./?backend=webgpu');
  await expect(page.locator('#viewport')).toHaveAttribute('data-rendered','true',{timeout:30000});
  await expect(page.locator('#backend')).toContainText('WebGL2');
  expect(await page.evaluate(()=>{
    const w=window as any;
    return !!w.__gpuCanvas&&w.__gpuFailureInjected&&w.__gpuCanvas!==document.querySelector('#viewport');
  })).toBe(true);
  const canvas=page.locator('#viewport');
  const before=await canvas.screenshot();
  expect(before.length).toBeGreaterThan(5000);
  await page.locator('#morph-0').press('ArrowRight');
  await expect(page.locator('#value-0')).toHaveText('100');
  await canvas.press('ArrowRight');
  await expect.poll(async()=>!(await canvas.screenshot()).equals(before)).toBe(true);
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
});

test('unmodified experimental backend must display a character, either GPU or fallback',async({page},info)=>{
  const errors:string[]=[];page.on('pageerror',e=>errors.push(String(e)));
  await page.goto('./?backend=webgpu');
  const canvas=page.locator('#viewport');
  await expect(canvas).toHaveAttribute('data-rendered','true',{timeout:30000});
  await expect.poll(async()=>(await canvas.screenshot()).length,{timeout:10000}).toBeGreaterThan(5000);
  console.log('Actual selected backend:',await page.locator('#backend').textContent());
  await canvas.screenshot({path:info.outputPath('recovered.png')});
  await page.locator('#skin').selectOption('2');
  await page.locator('#save').click();
  await expect(page.locator('#state')).toHaveText('Saved locally');
  expect(errors).toEqual([]);
});
