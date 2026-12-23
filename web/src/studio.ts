import { projectKey as key, readProject, writeProject } from './project-store';
import initialise, { BrowserModel, BrowserStudio } from './generated/formwright_web.js';
import { prepareOffline } from './offline';

const field = <T extends HTMLElement>(id: string): T => {
  const node = document.getElementById(id);
  if (!node) throw new Error('Missing control: ' + id);
  return node as T;
};
const state = field<HTMLParagraphElement>('state');
const backend = field<HTMLParagraphElement>('backend');
const ranges=Array.from(document.querySelectorAll<HTMLInputElement>('[data-morph]'));
let canvas=field<HTMLCanvasElement>('viewport');
let model: BrowserModel;
let studio: BrowserStudio | undefined;
let yaw=0,pitch=0,distance=3.4;
let scheduled=false, pending=false, retry=0;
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
  field<HTMLSelectElement>('skin').value=String(model.appearance(0));
  field<HTMLSelectElement>('eyes').value=String(model.appearance(1));
  if(dirty())window.addEventListener('beforeunload',preventLoss);
  else window.removeEventListener('beforeunload',preventLoss);
  message(text??(dirty()?'Unsaved changes':'Project ready'));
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
      if(studio?.draw(model,yaw,pitch,distance)){
        canvas.dataset.rendered='true';
        canvas.dataset.frame=String(Number(canvas.dataset.frame??0)+1);
        retry=0;
      }else if(retry++<2){schedule();}
    }catch(error){backend.textContent='Render failed: '+String(error);}
    finally{scheduled=false;if(pending)schedule();}
  });
}
function zoom(delta:number){distance=Math.max(.18,Math.min(8,distance+delta));schedule();}
function orbit(dx:number,dy:number){yaw=(yaw+dx)%(2*Math.PI);pitch=Math.max(-1.45,Math.min(1.45,pitch+dy));schedule();}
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
  new ResizeObserver(()=>schedule()).observe(canvas);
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
    if(file.size!==44)throw new Error('expected a 44-byte Formwright project');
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
async function main(){
  void prepareOffline(field('offline-state'));
  await initialise();
  model=new BrowserModel();
  let loadNotice:string|undefined;
  try{
    previous=await readProject();
    if(previous!==null){
      if(previous.length!==60||!model.restore(Uint8Array.from(atob(previous),c=>c.charCodeAt(0))))throw new Error('Invalid saved project');
    }
  }catch(error){storeUsable=false;loadNotice='Saved project unavailable; download edits as a separate copy.';}
  saved=bytes();
  for(const range of ranges){
    const index=Number(range.dataset.morph);
    range.addEventListener('input',()=>{field<HTMLOutputElement>('value-'+index).value=range.value;});
    range.addEventListener('change',()=>{model.set_morph(index,Number(range.value));update();});
  }
  for(const [id,index] of [['skin',0],['eyes',1]] as const){
    field<HTMLSelectElement>(id).addEventListener('change',e=>{model.set_appearance(index,Number((e.target as HTMLSelectElement).value));update();});
  }
  field('undo').addEventListener('click',()=>{model.undo();update();});
  field('redo').addEventListener('click',()=>{model.redo();update();});
  field('save').addEventListener('click',save);
  field('export').addEventListener('click',()=>download(model.glb(),'character.glb','model/gltf-binary'));
  field('project').addEventListener('click',()=>download(model.snapshot(),'character.formwright','application/octet-stream'));
  const importFile=field<HTMLInputElement>('import-file');
  importFile.addEventListener('change',()=>{
    const file=importFile.files?.[0];
    importFile.value='';
    if(file)void readImport(file);
  });
  field('import-confirm').addEventListener('click',()=>{
    if(pendingImport)applyImport(pendingImport);
  });
  field('import-cancel').addEventListener('click',()=>{cancelImport();update('Import canceled. Existing edits preserved.');});
  field('zoom-in').addEventListener('click',()=>zoom(-.25));
  field('zoom-out').addEventListener('click',()=>zoom(.25));
  field('reset-view').addEventListener('click',()=>{yaw=0;pitch=0;distance=3.4;schedule();});
  size();
  const experimentalWebGPU=new URLSearchParams(location.search).get('backend')==='webgpu';
  try{
    if(!experimentalWebGPU||!('gpu' in navigator)){
      studio=await BrowserStudio.create(canvas,true);
    }else{
      try{studio=await BrowserStudio.create(canvas,false);}
      catch{
        // A canvas that acquired a WebGPU context cannot be reused as WebGL.
        const fresh=canvas.cloneNode(false) as HTMLCanvasElement;
        canvas.replaceWith(fresh);canvas=fresh;size();
        studio=await BrowserStudio.create(canvas,true);
      }
    }
    backend.textContent=studio.backend()+(studio.backend()==='WebGPU'?' (experimental)':'');
    attachCanvas();
  }catch(error){backend.textContent='Renderer unavailable: '+String(error);}
  update(loadNotice);
}
main().catch(error=>{message('Startup failed: '+String(error));});
