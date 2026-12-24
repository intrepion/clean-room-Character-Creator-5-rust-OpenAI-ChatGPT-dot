import { projectKey as key, readProject, writeProject } from './project-store';
import initialise, { BrowserModel, BrowserStudio } from './generated/formwright_web.js';
import { prepareOffline } from './offline';

const field = <T extends HTMLElement>(id: string): T => {
  const node = document.getElementById(id);
  if (!node) throw new Error('Missing control: ' + id);
  return node as T;
};
const state = field<HTMLParagraphElement>('state');
const projectDirty = field<HTMLParagraphElement>('project-dirty');
const backend = field<HTMLParagraphElement>('backend');
const ranges=Array.from(document.querySelectorAll<HTMLInputElement>('[data-morph]'));
const poseRanges=Array.from(document.querySelectorAll<HTMLInputElement>('[data-joint]'));
let canvas=field<HTMLCanvasElement>('viewport');
let model: BrowserModel;
let studio: BrowserStudio | undefined;
let yaw=0,pitch=0,distance=3.4,inspection=0,orthographic=false,light=0;
let scheduled=false, pending=false, retry=0, recovering=false;
let resizeObserver:ResizeObserver|undefined;
let previous:string|null=null;
let saved='';
let storeUsable=true;
let dragging=false, x=0, y=0;
let importVersion=0;
let pendingImport:Uint8Array|undefined;

const encode=(bytes:Uint8Array)=>btoa(String.fromCharCode(...bytes));
const message=(text:string)=>{state.textContent=text;};
const bytes=()=>encode(model.snapshot());
const dirty=()=>bytes()!==saved;
const preventLoss=(event:BeforeUnloadEvent)=>{event.preventDefault();event.returnValue='';};

function update(text?:string){
  for(const range of ranges){
    const index=Number(range.dataset.morph);
    range.value=String(model.morph(index));
    field<HTMLOutputElement>('value-'+index).value=range.value;
  }
  for(const range of poseRanges){
    const index=Number(range.dataset.joint);
    range.value=String(model.joint(index));
    field<HTMLOutputElement>('pose-value-'+index).value=String(Number(range.value)/10)+'°';
  }
  field<HTMLSelectElement>('skin').value=String(model.appearance(0));
  field<HTMLSelectElement>('eyes').value=String(model.appearance(1));
  field<HTMLSelectElement>('hair').value=String(model.appearance(2));
  field<HTMLSelectElement>('outfit').value=String(model.appearance(3));
  field<HTMLSelectElement>('hair-color').value=String(model.appearance(4));
  field<HTMLSelectElement>('top-color').value=String(model.appearance(5));
  field<HTMLSelectElement>('bottom-color').value=String(model.appearance(6));
  const dimensions=model.rig_dimensions();
  ['rig-shoulder','rig-hip','rig-arm','rig-leg'].forEach((id,i)=>{
    field(id).textContent=dimensions[i]+' mm';
  });
  const unsaved=dirty();
  projectDirty.dataset.dirty=String(unsaved);
  projectDirty.textContent=unsaved?'Unsaved edits':'No unsaved edits';
  if(unsaved)window.addEventListener('beforeunload',preventLoss);
  else window.removeEventListener('beforeunload',preventLoss);
  const comparing=model.is_comparing();
  field('compare').setAttribute('aria-pressed',String(comparing));
  field('comparison-state').textContent=comparing?'Reference view. Controls, saves and exports use your working character.':'Working view';
  message(text??(unsaved?'Unsaved changes':'Project ready'));
  schedule();
}

function size(){
  const dpr=Math.min(devicePixelRatio||1,2);
  const w=Math.min(2048,Math.round(canvas.clientWidth*dpr));
  const h=Math.min(2048,Math.round(canvas.clientHeight*dpr));
  if(w!==canvas.width)canvas.width=w;
  if(h!==canvas.height)canvas.height=h;
}
function schedule(){
  if(!studio)return;
  if(scheduled){pending=true;return;}
  scheduled=true;
  requestAnimationFrame(()=>{
    size();
    pending=false;
    try{
      studio?.set_light(light);
      if(studio?.draw(model,yaw,pitch,distance,inspection,orthographic)){
        canvas.dataset.rendered='true';
        canvas.dataset.frame=String(Number(canvas.dataset.frame??0)+1);
        retry=0;
      }else if(retry++<2){schedule();}
    }catch(error){
      if(studio?.backend()==='WebGPU')void fallbackToGL(error);
      else backend.textContent='Render failed: '+String(error);
    }
    finally{scheduled=false;if(pending)schedule();}
  });
}
function zoom(delta:number){distance=Math.max(.18,Math.min(8,distance+delta));schedule();}
function orbit(dx:number,dy:number){
  const nextYaw=(yaw+dx)%(2*Math.PI),nextPitch=Math.max(-1.45,Math.min(1.45,pitch+dy));
  if(nextYaw===yaw&&nextPitch===pitch)return;
  yaw=nextYaw;pitch=nextPitch;
  field<HTMLSelectElement>('view-angle').value='free';schedule();
}
function orient(angle:string){
  const turns=['front','side-a','back','side-b'].indexOf(angle);
  if(turns<0)return;
  yaw=turns*Math.PI/2;pitch=0;schedule();
}
function attachCanvas(){
  canvas.addEventListener('pointerdown',e=>{
    if(!e.isPrimary||e.button!==0)return;
    dragging=true;x=e.clientX;y=e.clientY;canvas.setPointerCapture(e.pointerId);canvas.focus();
  });
  canvas.addEventListener('pointermove',e=>{
    if(!dragging||!e.isPrimary)return;
    orbit((e.clientX-x)*.008,(e.clientY-y)*.008);x=e.clientX;y=e.clientY;
  });
  for(const name of ['pointerup','pointercancel','lostpointercapture'])canvas.addEventListener(name,()=>{dragging=false;});
  canvas.addEventListener('wheel',e=>{e.preventDefault();zoom(e.deltaY*.003);},{passive:false});
  canvas.addEventListener('keydown',e=>{
    switch(e.key){
      case 'ArrowLeft':orbit(-.15,0);break;
      case 'ArrowRight':orbit(.15,0);break;
      case 'ArrowUp':orbit(0,.1);break;
      case 'ArrowDown':orbit(0,-.1);break;
      case 'PageUp':zoom(-.25);break;
      case 'PageDown':zoom(.25);break;
      default:return;
    }
    e.preventDefault();
  });
  resizeObserver?.disconnect();
  resizeObserver=new ResizeObserver(()=>schedule());resizeObserver.observe(canvas);
}

async function createWithDeadline(target:HTMLCanvasElement,webgl:boolean){
  let timedOut=false;
  let timer:number|undefined;
  const building=BrowserStudio.create(target,webgl).then(created=>{
    if(timedOut){created.free();throw new Error('Renderer startup expired');}
    return created;
  });
  try{
    return await Promise.race([building,new Promise<never>((_,reject)=>{
      timer=window.setTimeout(()=>{timedOut=true;reject(new Error('Renderer startup timed out'));},8000);
    })]);
  }finally{if(timer!==undefined)window.clearTimeout(timer);}
}
async function fallbackToGL(reason:unknown){
  if(recovering)return;
  recovering=true;
  backend.textContent='WebGPU unavailable; recovering with WebGL2…';
  try{
    resizeObserver?.disconnect();
    dragging=false;
    studio?.free();studio=undefined;
    const focused=document.activeElement===canvas;
    // A lost GPU process can temporarily reject even a new WebGL context.
    // Bound retries and use a fresh canvas each time; never touch the model.
    let last:unknown;
    for(const delay of [0,250,1000]){
      if(delay)await new Promise(resolve=>window.setTimeout(resolve,delay));
      const fresh=canvas.cloneNode(false) as HTMLCanvasElement;
      delete fresh.dataset.rendered;delete fresh.dataset.frame;
      canvas.replaceWith(fresh);canvas=fresh;size();
      if(focused)canvas.focus();
      try{studio=await createWithDeadline(canvas,true);break;}
      catch(error){last=error;}
    }
    if(!studio)throw last??new Error('WebGL2 unavailable');
    backend.textContent='WebGL2 (WebGPU unavailable)';
    attachCanvas();retry=0;schedule();
  }catch(error){backend.textContent='Renderer unavailable: '+String(error);}
  finally{recovering=false;}
  console.info('Formwright WebGPU fallback:',String(reason));
}
async function save(){
  const button=field<HTMLButtonElement>('save');
  if(button.disabled)return;
  button.disabled=true;
  try{
    const locks=navigator.locks;
    if(!locks||typeof locks.request!=='function')throw new Error('Exclusive local saving is unavailable. Download a project copy.');
    const snapshot=bytes();
    message('Waiting to save locally…');
    // The compare and write are one same-origin exclusive operation.
    // Capture the requested edit now; later edits remain unsaved.
    await locks.request(key,{mode:'exclusive'},async()=>{
      if(!storeUsable)throw new Error('Local project unavailable. Download a project copy.');
      await writeProject(previous,snapshot);previous=snapshot;saved=snapshot;
    });
    update(dirty()?'Saved earlier snapshot. Newer edits are unsaved.':'Saved locally');
  }catch(error){message('Save failed: '+String(error));}
  finally{button.disabled=false;}
}
function download(data:Uint8Array,name:string,type:string){
  if(!data.length){message('Export failed');return;}
  const url=URL.createObjectURL(new Blob([new Uint8Array(data)],{type}));
  const link=document.createElement('a');link.href=url;link.download=name;link.click();
  setTimeout(()=>URL.revokeObjectURL(url),1000);
  message('Downloaded '+name);
}

function cancelImport(){
  ++importVersion;
  pendingImport=undefined;
  field('import-pending').hidden=true;
}
function applyImport(data:Uint8Array){
  cancelImport();
  if(!model.restore(data)){message('Import failed: invalid project. Existing edits preserved.');return;}
  update('Project opened. Save locally to store this copy.');
}
async function readImport(file:File){
  cancelImport();
  const ticket=importVersion;
  try{
    if(file.size>model.project_max_bytes())throw new Error('Formwright project exceeds the shared size limit');
    const data=new Uint8Array(await file.arrayBuffer());
    if(ticket!==importVersion)return;
    const candidate=new BrowserModel();
    try{
      if(!candidate.restore(data))throw new Error('invalid project checksum or values');
    }finally{candidate.free();}
    if(dirty()){
      pendingImport=data;
      field('import-pending').hidden=false;
      message('Confirm before replacing unsaved edits.');
      field('import-confirm').focus();
    }else applyImport(data);
  }catch(error){
    if(ticket===importVersion)message('Import failed: '+String(error)+'. Existing edits preserved.');
  }
}
async function readComponentImport(file:File,label:string,copy:(data:Uint8Array)=>number){
  // Share the import generation: a later open or pose copy must supersede
  // an earlier asynchronous read, including a pending replacement prompt.
  cancelImport();
  const ticket=importVersion;
  try{
    if(file.size>model.project_max_bytes())throw new Error('Formwright project exceeds the shared size limit');
    const data=new Uint8Array(await file.arrayBuffer());
    if(ticket!==importVersion)return;
    const result=copy(data);
    if(result<0)throw new Error('invalid project checksum or values');
    if(result===0)message(label+' already matches. Existing edits preserved.');
    else update(label+' copied. Save locally to keep this edit.');
  }catch(error){
    if(ticket===importVersion)message(label+' import failed: '+String(error)+'. Existing edits preserved.');
  }
}
// A one-unit native range keeps imported fractional-step edits exact.
function bindRangeKeys(range:HTMLInputElement,coarse:number,commit:(value:number)=>void){
  range.addEventListener('keydown',event=>{
    if(event.altKey||event.ctrlKey||event.metaKey)return;
    const direction=event.key==='ArrowRight'||event.key==='ArrowUp'?1:
      event.key==='ArrowLeft'||event.key==='ArrowDown'?-1:0;
    if(!direction)return;
    event.preventDefault();
    const current=Number(range.value);
    const next=Math.max(Number(range.min),Math.min(Number(range.max),current+direction*(event.shiftKey?1:coarse)));
    if(next!==current)commit(next);
  });
}
async function main(){
  void prepareOffline(field('offline-state'));
  await initialise();
  model=new BrowserModel();
  let loadNotice:string|undefined;
  try{
    previous=await readProject();
    if(previous!==null){
      if(previous.length>4*Math.ceil(model.project_max_bytes()/3)||!model.restore(Uint8Array.from(atob(previous),c=>c.charCodeAt(0))))throw new Error('Invalid saved project');
    }
  }catch(error){storeUsable=false;loadNotice='Saved project unavailable; download edits as a separate copy.';}
  saved=bytes();
  for(const range of ranges){
    const index=Number(range.dataset.morph);
    range.addEventListener('input',()=>{field<HTMLOutputElement>('value-'+index).value=range.value;});
    const commit=(value:number)=>{model.set_morph(index,value);update();};
    range.addEventListener('change',()=>commit(Number(range.value)));
    bindRangeKeys(range,100,commit);
  }
  const regionButtons=Array.from(document.querySelectorAll<HTMLButtonElement>('[data-shape-group]'));
  const regionRows=ranges.map(range=>({
    row:range.closest<HTMLElement>('[data-shape-row]')!,
    region:model.morph_region(Number(range.dataset.morph))===0?'body':'face'
  }));
  for(const button of regionButtons){
    button.addEventListener('click',()=>{
      const group=button.dataset.shapeGroup;
      for(const item of regionRows)item.row.hidden=group!=='all'&&item.region!==group;
      for(const item of regionButtons)item.setAttribute('aria-pressed',String(item===button));
    });
  }
  for(const range of poseRanges){
    const index=Number(range.dataset.joint);
    range.addEventListener('input',()=>{field<HTMLOutputElement>('pose-value-'+index).value=String(Number(range.value)/10)+'°';});
    const commit=(value:number)=>{model.set_joint(index,value);update();};
    range.addEventListener('change',()=>commit(Number(range.value)));
    bindRangeKeys(range,50,commit);
  }
  const poseGroupButtons=Array.from(document.querySelectorAll<HTMLButtonElement>('[data-pose-group]'));
  const poseRegionRows=poseRanges.map(range=>({
    row:range.closest<HTMLElement>('[data-pose-row]')!,
    region:['core','arms','legs'][model.joint_region(Number(range.dataset.joint))]
  }));
  for(const button of poseGroupButtons){
    button.addEventListener('click',()=>{
      const group=button.dataset.poseGroup;
      for(const item of poseRegionRows)item.row.hidden=group!=='all'&&item.region!==group;
      for(const item of poseGroupButtons)item.setAttribute('aria-pressed',String(item===button));
    });
  }
  for(const button of document.querySelectorAll<HTMLButtonElement>('[data-reset-morph]')){
    button.addEventListener('click',()=>{model.set_morph(Number(button.dataset.resetMorph),0);update();});
  }
  for(const button of document.querySelectorAll<HTMLButtonElement>('[data-reset-joint]')){
    button.addEventListener('click',()=>{model.set_joint(Number(button.dataset.resetJoint),0);update();});
  }
  for(const [id,index] of [['skin',0],['eyes',1],['hair',2],['outfit',3],['hair-color',4],['top-color',5],['bottom-color',6]] as const){
    field<HTMLSelectElement>(id).addEventListener('change',e=>{model.set_appearance(index,Number((e.target as HTMLSelectElement).value));update();});
  }
  for(const button of document.querySelectorAll<HTMLButtonElement>('[data-preset]')){
    button.addEventListener('click',()=>{model.preset(Number(button.dataset.preset));update();});
  }
  for(const button of document.querySelectorAll<HTMLButtonElement>('[data-body-preset]')){
    button.addEventListener('click',()=>{if(model.body_preset(Number(button.dataset.bodyPreset)))update();});
  }
  for(const button of document.querySelectorAll<HTMLButtonElement>('[data-face-preset]')){
    button.addEventListener('click',()=>{model.face_preset(Number(button.dataset.facePreset));update();});
  }
  for(const button of document.querySelectorAll<HTMLButtonElement>('[data-expression-preset]')){
    button.addEventListener('click',()=>{if(model.expression_preset(Number(button.dataset.expressionPreset)))update();});
  }
  for(const button of document.querySelectorAll<HTMLButtonElement>('[data-pose-preset]')){
    button.addEventListener('click',()=>{if(model.pose_preset(Number(button.dataset.posePreset)))update();});
  }
  field('mirror-pose').addEventListener('click',()=>{model.mirror_pose();update();});
  field('reset-pose').addEventListener('click',()=>{model.reset_pose();update();});
  field('mark-reference').addEventListener('click',()=>{model.mark_reference();update('Reference set');});
  field('compare').addEventListener('click',()=>{model.toggle_comparison();update();});
  field('undo').addEventListener('click',()=>{model.undo();update();});
  field('redo').addEventListener('click',()=>{model.redo();update();});
  field('save').addEventListener('click',save);
  field('export').addEventListener('click',()=>download(model.glb(),'character.glb','model/gltf-binary'));
  field('export-rigged').addEventListener('click',()=>download(model.rigged_glb(),'character.rigged.glb','model/gltf-binary'));
  field('export-expression').addEventListener('click',()=>download(model.expression_glb(),'character.expression.glb','model/gltf-binary'));
  field('export-cage').addEventListener('click',()=>{
    const selected=Number(field<HTMLSelectElement>('cage-field').value);
    download(model.cage_morph_glb(selected),'character.cage.glb','model/gltf-binary');
  });
  field('project').addEventListener('click',()=>download(model.snapshot(),'character.formwright','application/octet-stream'));
  const importFile=field<HTMLInputElement>('import-file');
  importFile.addEventListener('change',()=>{
    const file=importFile.files?.[0];
    importFile.value='';
    if(file)void readImport(file);
  });
  const poseImportFile=field<HTMLInputElement>('pose-import-file');
  poseImportFile.addEventListener('change',()=>{
    const file=poseImportFile.files?.[0];
    poseImportFile.value='';
    if(file)void readComponentImport(file,'Pose',data=>model.copy_pose(data));
  });
  const expressionImportFile=field<HTMLInputElement>('expression-import-file');
  expressionImportFile.addEventListener('change',()=>{
    const file=expressionImportFile.files?.[0];
    expressionImportFile.value='';
    if(file)void readComponentImport(file,'Expression',data=>model.copy_expression(data));
  });
  const shapeImportFile=field<HTMLInputElement>('shape-import-file');
  shapeImportFile.addEventListener('change',()=>{
    const file=shapeImportFile.files?.[0];
    shapeImportFile.value='';
    const region=Number(field<HTMLSelectElement>('shape-copy-region').value);
    if(file)void readComponentImport(file,region===0?'Body shape':'Face shape',data=>model.copy_shape(data,region));
  });
  field('import-confirm').addEventListener('click',()=>{
    if(pendingImport)applyImport(pendingImport);
  });
  field('import-cancel').addEventListener('click',()=>{cancelImport();update('Import canceled. Existing edits preserved.');});
  field('zoom-in').addEventListener('click',()=>zoom(-.25));
  field('zoom-out').addEventListener('click',()=>zoom(.25));
  const views=['reset-view','face-view','left-hand-view','right-hand-view','left-foot-view','right-foot-view','lower-body-view'];
  field<HTMLSelectElement>('studio-light').addEventListener('change',e=>{
    const next=Number((e.target as HTMLSelectElement).value);
    if(next===light)return;
    light=next;schedule();
  });
  const angle=field<HTMLSelectElement>('view-angle');
  angle.addEventListener('change',()=>orient(angle.value));
  const frame=(view:number)=>{inspection=view;yaw=0;pitch=0;angle.value='front';distance=[3.4,.95,.60,.60,.60,.60,1.9][view];views.forEach((id,i)=>field(id).setAttribute('aria-pressed',String(i===view)));schedule();};
  views.slice(1).forEach((id,i)=>field(id).addEventListener('click',()=>frame(i+1)));
  field('reset-view').addEventListener('click',()=>frame(0));
  field('orthographic-view').addEventListener('click',()=>{
    orthographic=!orthographic;
    field('orthographic-view').setAttribute('aria-pressed',String(orthographic));
    schedule();
  });
  size();
  const experimentalWebGPU=new URLSearchParams(location.search).get('backend')==='webgpu';
  try{
    if(!experimentalWebGPU||!('gpu' in navigator)){
      studio=await createWithDeadline(canvas,true);
    }else{
      try{studio=await createWithDeadline(canvas,false);}
      catch(error){await fallbackToGL(error);update(loadNotice);return;}
    }
    backend.textContent=studio.backend()+(studio.backend()==='WebGPU'?' (experimental)':'');
    attachCanvas();
  }catch(error){backend.textContent='Renderer unavailable: '+String(error);}
  update(loadNotice);
}
main().catch(error=>{message('Startup failed: '+String(error));});
