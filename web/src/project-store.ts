// The IndexedDB record is authoritative; localStorage is a legacy mirror.
// Compare and write in a single readwrite transaction so tab-local storage
// caches cannot let two writers accept the same previous revision.
const databaseName='formwright-projects';
const storeName='projects';
export const projectKey='formwright.project.v1';

function openDatabase():Promise<IDBDatabase>{
  return new Promise((resolve,reject)=>{
    const request=indexedDB.open(databaseName,1);
    request.onupgradeneeded=()=>request.result.createObjectStore(storeName);
    request.onsuccess=()=>resolve(request.result);
    request.onerror=()=>reject(request.error);
    request.onblocked=()=>reject(new Error('Local project database is blocked.'));
  });
}
export async function readProject():Promise<string|null>{
  const db=await openDatabase();
  try{return await new Promise<string|null>((resolve,reject)=>{
    const tx=db.transaction(storeName,'readwrite');
    const store=tx.objectStore(storeName);
    let value:string|null=null;
    let failure:unknown;
    tx.oncomplete=()=>resolve(value);
    tx.onabort=()=>reject(failure??tx.error??new Error('Local project read aborted.'));
    const request=store.get(projectKey);
    request.onsuccess=()=>{
      try{
        if(request.result===undefined){
          value=localStorage.getItem(projectKey);
          store.put(value,projectKey);
        }else value=request.result;
      }catch(error){failure=error;tx.abort();}
    };
  });}finally{db.close();}
}
export async function writeProject(previous:string|null,snapshot:string):Promise<void>{
  const db=await openDatabase();
  try{await new Promise<void>((resolve,reject)=>{
    const tx=db.transaction(storeName,'readwrite');
    const store=tx.objectStore(storeName);
    let failure:unknown;
    let mirrored=false;
    tx.oncomplete=()=>resolve();
    tx.onabort=()=>{
      // The transaction remains authoritative even if rollback of the
      // legacy mirror is impossible (for example a storage quota error).
      if(mirrored){
        try{if(previous===null)localStorage.removeItem(projectKey);else localStorage.setItem(projectKey,previous);}
        catch{/* The authoritative previous transaction survived. */}
      }
      reject(failure??tx.error??new Error('Local project write aborted.'));
    };
    const request=store.get(projectKey);
    request.onsuccess=()=>{
      if(request.result!==previous){
        failure=new Error('Local project changed or is unavailable. Download a project copy.');tx.abort();return;
      }
      const put=store.put(snapshot,projectKey);
      put.onsuccess=()=>{
        try{localStorage.setItem(projectKey,snapshot);mirrored=true;}
        catch(error){failure=error;tx.abort();}
      };
    };
  });}finally{db.close();}
}
