'use strict';
const Archive18=(()=>{
 const get=id=>document.getElementById(id),say=(id,s)=>get(id).textContent=s;
 const date=t=>new Date(t).toLocaleString('tr-TR',{timeZone:'Europe/Istanbul',dateStyle:'medium',timeStyle:'short'});
 const pct=x=>Number.isFinite(x)?x.toLocaleString('tr-TR',{style:'percent',minimumFractionDigits:2,maximumFractionDigits:2}):'—';
 const metric=x=>pct(x.returnPct/100)+' · '+x.closed+' kapanış · '+x.open+' açık · En büyük düşüş '+pct(x.ddPct/100);
 const problem=()=>{
  get('storage18').hidden=false;say('storage18','Test geçmişine erişilemiyor. Cihazdaki boş alanı ve uygulamanın depolama iznini kontrol edin.');
 };
 function route(){
  const id=['orders','markets','tests'].includes(location.hash.slice(1))?location.hash.slice(1):'plan';
  document.querySelectorAll('.screen18').forEach(p=>p.hidden=p.id!==id);
  document.querySelectorAll('#links18 a').forEach(a=>{
   if(a.hash==='#'+id){a.setAttribute('aria-current','page');document.title='Yedi · '+a.textContent}
   else a.removeAttribute('aria-current');
  });
  if(id==='tests')refresh();
  window.scrollTo(0,0);
 }
 let db,limit=12;
 function open(){
  return db??=new Promise((resolve,reject)=>{
   const req=indexedDB.open('YediAnaliz18',1);
   req.onupgradeneeded=()=>req.result.createObjectStore('tests',{autoIncrement:true});
   req.onsuccess=()=>resolve(req.result);req.onerror=reject;req.onblocked=reject;
  });
 }
 async function store(row){
  try{
   const d=await open();
   await new Promise((ok,no)=>{
    const t=d.transaction('tests','readwrite');t.oncomplete=ok;t.onabort=no;
    t.objectStore('tests').add({saved:Date.now(),...row});
   });
   if(!get('tests').hidden)refresh();
  }catch{problem()}
 }
 async function read(full=false){
  const d=await open();
  return new Promise((ok,no)=>{
   const t=d.transaction('tests'),s=t.objectStore('tests'),n=s.count(),q=s.openCursor(null,'prev'),rows=[];
   t.onabort=no;t.oncomplete=()=>ok({rows,count:n.result});
   q.onsuccess=()=>{const c=q.result;if(c&&(full||rows.length<limit)){rows.push(c.value);c.continue()}};
  });
 }
 function describe(row){
  const r=row.result;
  if(row.reason)return row.reason;
  if(!r.rows)return metric(r)+'\nNet sonuç '+r.net.toFixed(2)+' TL · Komisyon '+r.fees.toFixed(2)+' TL';
  return (r.reason||(r.pass?'Test koşulları sağlandı.':'Alım koşulları sağlanmadı.'))+'\n'+r.rows.map(v=>Pilot17.names[v.id]+(v.id===r.pick?' (aday)':'')+'\nİlk 20 gün '+metric(v.train)+'\nSon 10 gün '+metric(v.test)+'\nYüksek maliyet '+pct(v.stress.returnPct/100)+' · Gecikme '+pct(v.lag.returnPct/100)+(v.zero?'\nÜcret ve kayma yokken '+metric(v.zero)+'\nÖdenen ücret '+v.test.fees.toFixed(2)+' TL · 5 günlük bölümler '+v.halves.map(h=>pct(h.returnPct/100)).join(' / ')+'\n'+(v.reason||'İlk aşama geçti'):'')).join('\n\n');
 }
 function item(row){
  const box=document.createElement('details'),title=document.createElement('summary'),body=document.createElement('p');
  title.textContent=[date(row.saved),row.kind,row.keys?.join(' / '),row.config?.budget+' TL'].filter(Boolean).join(' · ');
  body.textContent=(row.config?.fee!=null?'Komisyon '+pct(row.config.fee)+' · Kayma '+pct(row.config.slip)+'\n':'')+describe(row);
  box.append(title,body);return box;
 }
 async function refresh(){
  try{
   const {rows,count}=await read();say('count18',count+' kayıt');
   get('runs18').replaceChildren(...rows.map(item));get('older18').hidden=count<=rows.length;
   if(!count)say('runs18','İlk test tamamlandığında sonuç burada görünecek.');
  }catch{problem()}
 }
 get('older18').onclick=()=>{limit+=12;refresh()};
 let prior;
 const previous=async()=>prior??=await fetch('prior18.json').then(r=>r.json());
 get('prior18').ontoggle=async()=>{
  if(!get('prior18').open)return;
  try{
   const old=await previous();
   const rows=old.v17.map(result=>({kind:'V17 · 30 gün',result,saved:result.end,config:{budget:500}}));
   get('previous18').replaceChildren(...rows.map(item));
   const p=document.createElement('p');p.textContent='V15 · Portföy senaryoları\n'+old.v15.map(r=>r.file+' · '+r.budget+' TL · '+metric(r)).join('\n');
   get('previous18').append(p);
  }catch{say('previous18','Önceki araştırma dosyası okunamadı.')}
 };
 get('export18').onclick=async()=>{
  try{
   const {rows}=await read(true),data={records:rows,research:await previous()};
   const a=document.createElement('a');a.download='Yedi-test-gecmisi.json';
   a.href=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:'application/json'}));a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000);
  }catch{problem()}
 };
 window.addEventListener('hashchange',route);route();
 let cache={},idle=null,paused=false,next=Date.now()+1800,reader;
 const interval=900000;
 function freeze(){
  if(idle){idle.abort.abort();idle=null}
 }
 async function compute(a,progress){
  const signal=a.abort.signal;
  if(reader)await reader.catch(()=>{});
  signal.throwIfAborted();
  const fetchData=Bars15.load(a.keys,{days:30,signal,progress,reuse:cache});
  reader=fetchData;
  const data=await fetchData;signal.throwIfAborted();cache=data;
  const r=await new Promise((ok,no)=>{
   const w=a.worker=new Worker('worker18.js');
   const clean=()=>{clearTimeout(timer);w.terminate();signal.removeEventListener('abort',stop)};
   const stop=()=>{clean();no(Error('Durduruldu'))};
   const timer=setTimeout(()=>{clean();no(Error('Test motoru zaman aşımına uğradı.'))},45000);
   signal.addEventListener('abort',stop,{once:true});
   w.onmessage=e=>{clean();e.data.error?no(Error(e.data.error)):ok(e.data)};
   w.onerror=()=>{clean();no(Error('Test motoru başlatılamadı.'))};
   w.postMessage({data,list:a.list,config:a.config});
  });
  signal.throwIfAborted();
  if(!Number.isSafeInteger(r.end)||Date.now()-r.end>600000||r.end>Date.now()||r.pass&&!Object.hasOwn(Pilot17.names,r.pick))throw Error('Sonuç güncelliğini kaybetti.');
  return r;
 }
 function log(a,result,reason){
  store({keys:a.keys,config:a.config,kind:reason?'Tamamlanamadı':a.live?'Gerçek mod kontrolü':a===idle?'Arka plan':'Otomatik analiz',result,reason});
 }
 function pause(on){paused=on;freeze();next=on?Infinity:Date.now()+1200;say('pause18',on?'Testlere devam et':'Testleri duraklat')}
 function setNext(time){say('next17',time>Date.now()&&Number.isFinite(time)?'Sonraki test '+date(time)+' TSİ':'')}
 function connect(fn){
  get('pause18').onclick=()=>{if(!fn().active)pause(!paused)};
  setInterval(async()=>{
   const s=fn();get('pause18').disabled=!!s.active;
   if(s.active)return;
   setNext(next);
   if(paused){s.warning('');say('job18','Testler duraklatıldı.');return}
   if(Safety18.failed()||idle||Date.now()<next||s.busy)return;
   if(!s.keys.length||s.config.budget<10*s.keys.length){say('job18','Geçerli bir plan bekleniyor.');return}
   const a=idle={keys:s.keys,config:s.config,abort:new AbortController()};
   try{
    say('job18','Borsa kuralları kontrol ediliyor…');
    a.list=await s.rules();a.abort.signal.throwIfAborted();
    const r=await compute(a,(n,t)=>{say('job18','Arka plan testi · '+n+' / '+t+' sayfa');get('bar17').style.width=100*n/t+'%'});
    if(idle!==a)return;
    log(a,r);s.display(r);say('job18','Arka plan testi tamamlandı');s.warning('');next=r.end+interval;
   }catch(e){
    if(idle!==a)return;
    const reason=s.problem(e);
    log(a,null,reason);say('job18',reason);s.warning(reason);next=Date.now()+300000;
   }finally{if(idle===a)idle=null}
  },1000);
 }
 return {connect,pause,freeze,compute,log,store,interval,setNext,reset:()=>{if(!paused){freeze();next=Date.now()+2000}}};
})();
