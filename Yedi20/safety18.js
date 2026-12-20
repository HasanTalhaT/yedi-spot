'use strict';
// Fail closed for new buys if a component did not load or a handler crashed.
// Never display request bodies or error stacks from signed endpoints.
const Safety18=(()=>{
 let fault='';
 function fail(e){
  if(fault)return;
  const storage=['QuotaExceededError','SecurityError'].includes(e?.name);
  fault=storage?'Yerel kayıt alanı kullanılamıyor. Disk alanı ve depolama izinlerini kontrol edin.':
   e instanceof SyntaxError?'Uygulama veya kayıt verisi okunamadı. Kayıtları silmeden uygulamayı yeniden açın.':
   'Uygulama bileşeni çalıştırılamadı. Uygulamayı kapatıp güncel paketten yeniden açın.';
  const box=document.getElementById('system18');
  box.hidden=false;box.textContent=fault+' Yeni alımlar engellendi. Açık emirleri Binance TR’de kontrol edin.';
  window.dispatchEvent(new Event('freeze18'));
  document.getElementById('start17').disabled=true;
 }
 window.addEventListener('error',e=>{if(e.error||e.target?.tagName==='SCRIPT')fail(e.error)},true);
 window.addEventListener('unhandledrejection',e=>fail(e.reason));
 return {failed:()=>!!fault};
})();
