// Service worker readiness refers to the exact application scope, never a
// controller belonging to another application on a shared hosting origin.
export async function prepareOffline(status:HTMLElement){
  if(!('serviceWorker' in navigator)){
    status.textContent='Offline installation unavailable';
    return;
  }
  const manifest=document.querySelector<HTMLLinkElement>('link[rel=manifest]');
  if(!manifest){status.textContent='Offline manifest unavailable';return;}
  const url=new URL('sw.js',manifest.href);
  const scope=new URL('./',url).href;
  try{
    const registration=await navigator.serviceWorker.register(url,{scope});
    const refresh=()=>{
      if(navigator.serviceWorker.controller?.scriptURL===url.href){
        status.textContent=registration.waiting?'Update ready after closing all studio tabs':'Ready offline';
      }else if(registration.installing?.state==='redundant'){
        status.textContent='Offline cache unavailable';
      }
    };
    navigator.serviceWorker.addEventListener('controllerchange',refresh);
    const watch=()=>{
      const installing=registration.installing;
      if(installing){
        installing.addEventListener('statechange',()=>{
          if(installing.state==='redundant'&&navigator.serviceWorker.controller?.scriptURL!==url.href){
            status.textContent='Offline cache unavailable';
          }else refresh();
        });
      }
    };
    registration.addEventListener('updatefound',watch);
    watch();
    refresh();
  }catch(error){
    status.textContent='Offline cache unavailable';
    console.warn('Formwright offline registration:',error);
  }
}
