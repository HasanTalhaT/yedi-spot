// Isolated from the live order loop. Only public data and a snapshot of plan settings are used.
'use strict';
const Lab15=(()=>{
 const $=id=>document.getElementById(id),out=(id,v)=>$(id).textContent=v;
 const num=(v,d=2)=>Number.isFinite(v)?v.toLocaleString('tr-TR',{minimumFractionDigits:d,maximumFractionDigits:d}):'—';
 const money=v=>num(v)+' ₺',pct=v=>num(v)+'%',day=t=>new Date(t).toISOString().slice(0,10);
 let cancel,worker,latest,connect;
 $('end15').max=day(Date.now()-86400000);
 function showPlan(){
  const s=connect();out('scope15',s.keys.join(' · ')+'   /   '+money(s.budget)+'   /   En fazla '+s.slots+' pozisyon');
 }
 function cards(id,items){
  $(id).replaceChildren(...items.map(([key,value,c])=>{
   const box=document.createElement('div'),title=document.createElement('small'),b=document.createElement('b');
   title.textContent=key;b.textContent=value;b.className=c>0?'up':c<0?'down':'';box.append(title,b);return box;
  }));
 }
 function table(id,head,rows){
  const table=document.createElement('table');
  for(const [i,r] of [head,...rows].entries()){
   const tr=table.insertRow();
   for(const v of r){const cell=document.createElement(i?'td':'th');cell.textContent=v;tr.append(cell)}
  }
  $(id).replaceChildren(table);
 }
 function curve(r){
  const eq=r.equity,v=eq.map(row=>row[1]);v.unshift(r.budget);
  const lo=Math.min(...v),hi=Math.max(...v),y=a=>hi===lo?86:154-132*(a-lo)/(hi-lo),step=Math.max(1,Math.ceil(v.length/420));
  let d='M0 '+y(r.budget);
  for(let i=0;i<v.length;i+=step){
   const slice=v.slice(i,i+step),a=slice.indexOf(Math.min(...slice)),b=slice.indexOf(Math.max(...slice));
   for(const j of [Math.min(a,b),Math.max(a,b)])d+='L'+((i+j)*896/(v.length-1)).toFixed(1)+' '+y(slice[j]).toFixed(2);
  }
  d+='L896 '+y(r.final);
  $('curve15').innerHTML='<svg role="img" aria-label="Portföy değeri, TL" viewBox="0 0 1020 180"><defs><linearGradient x2="0" y2="1" id="area15"><stop stop-color="#6559f0" stop-opacity=".2"/><stop offset="1" stop-color="#6559f0" stop-opacity="0"/></linearGradient></defs><path d="M0 '+y(r.budget)+'H896" stroke="#9eabc0" stroke-dasharray="4 5"/><path d="'+d+'V163H0Z" fill="url(#area15)"/><path d="'+d+'" fill="none" stroke="#5547da" stroke-width="1.8"/><g fill="#53617a" font-size="13"><text x="906" y="25">'+money(hi)+'</text><text x="906" y="155">'+money(lo)+'</text><text x="0" y="178">'+day(eq[0][0])+'</text><text x="896" text-anchor="end" y="178">'+day(eq.at(-1)[0])+'</text></g></svg>';
 }
 function render({result:r,stats:m,stress,lag,path,hold}){
  latest=r;
  $('result15').hidden=false;
  out('label15',(r.profile==='sample'?'SampleStrategy':'OCO')+' · '+r.keys.join('/')+' · '+money(r.budget)+' · '+r.slots+' pozisyon · %'+num(r.fee*100,3)+' ücret / %'+num(r.slip*100,3)+' kayma');
  cards('cards15',[['Son değer',money(r.final)],['Net değişim',money(m.net),m.net],['Getiri',pct(m.returnPct),m.net],['En büyük düşüş',pct(m.ddPct)],['Kapanan / açık',m.closed+' / '+m.open],['Kârlı işlem',m.closed?pct(m.winPct):'—'],['Ödenen ücret',money(m.fees)],['Açık K/Z',money(m.unrealized),m.unrealized]]);
  cards('cases15',[['Al ve tut',pct(hold),hold],['Yüksek maliyet',pct(stress),stress],['5 dk gecikme',pct(lag),lag],['Önce hedef',pct(path),path]]);
  curve(r);
  table('pairs15',['Piyasa','Kârlı / kapanan','Net'],m.byPair.map(p=>[p.k,p.wins+' / '+p.closed,money(p.net)]));
  table('months15',['Ay · UTC','Net'],m.months.map(p=>[p.month,money(p.net)]));
  out('notes15',r.counts.signals+' giriş sinyali · '+r.counts.size+' tutar engeli · '+r.counts.locked+' kilit · '+r.counts.ambiguous+' belirsiz mum · Kâr faktörü '+num(m.profitFactor)+' · En uzun kayıp serisi '+m.maxLossStreak+'. '+m.warnings.join(' ')+(m.bootstrap95?' Günlük ortalama getiri için %95 blok örnekleme aralığı %'+num(m.bootstrap95[0],3)+' ile %'+num(m.bootstrap95[1],3)+'.':''));
 }
 function download(){
  if(!latest)return;
  const lines=['mum_UTC,parite,yon,fiyat_TL,miktar,komisyon_TL,kalan_TL,neden'];
  for(const e of latest.events)lines.push([new Date(e.at).toISOString(),e.k,e.side,e.price,e.qty,e.feeTL,e.cash,e.reason].join(','));
  const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([lines.join('\r\n')],{type:'text/csv'}));a.download='Yedi15-'+latest.profile+'-'+day(latest.equity.at(-1)[0])+'.csv';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),10000);
 }
 async function run(){
  if(cancel)return;
  latest=null;$('result15').hidden=true;
  const controller=new AbortController();cancel=controller;
  $('run15').hidden=true;$('cancel15').hidden=false;
  try{
   const {keys,budget,slots,busy,filters}=connect(),days=+$('days15').value;
   if(busy)throw Error('Canlı işlemlerle aynı bağlantıyı meşgul etmemek için testi işlem kapalıyken çalıştırın.');
   if(!keys.length||!(budget>=10*keys.length))throw Error('İşlem planında piyasa başına en az 10 TL ayırın.');
   if(!$('fee15').value||!$('slip15').value)throw Error('Maliyetleri girin.');
   const config={budget,slots,profile:$('strategy15').value,fee:+$('fee15').value/100,slip:+$('slip15').value/100};
   if(![config.fee,config.slip].every(v=>Number.isFinite(v)&&v>=0&&v<=.02))throw Error('Oranlar %0 ile %2 arasında olmalı.');
   const end=$('end15').value?Date.parse($('end15').value+'T00:00:00Z')+86400000:undefined;
   out('progress15','Borsa kuralları okunuyor…');
   const list=await filters();controller.signal.throwIfAborted();
   Archive18.freeze();const data=await Bars15.load(keys,{days,end,signal:controller.signal,progress:(n,t)=>out('progress15',n+' / '+t+' veri sayfası · '+keys.join(', '))});
   out('progress15','Portföy ve maliyet senaryoları hesaplanıyor…');
   const result=await new Promise((resolve,reject)=>{
    worker=new Worker('runner15.js');
    worker.onmessage=e=>e.data.error?reject(Error(e.data.error)):resolve(e.data);
    worker.onerror=()=>reject(Error('Test iş parçacığı başlatılamadı.'));
    controller.signal.addEventListener('abort',()=>reject(controller.signal.reason),{once:true});
    worker.postMessage({data,config,list});
   });
   controller.signal.throwIfAborted();render(result);Archive18.store({keys,config,kind:'Manuel · '+days+' gün · '+config.profile,result:result.stats,events:result.result.events,stress:result.stress,lag:result.lag,hold:result.hold});
   out('progress15',days+' gün · '+num(days*288*keys.length,0)+' test mumu · Her piyasada 1.000 hazırlık mumu');
  }catch(e){out('progress15',controller.signal.aborted?'Test iptal edildi.':e.message)}
  finally{worker?.terminate();worker=null;cancel=null;$('run15').hidden=false;$('cancel15').hidden=true}
 }
 function init(fn){
  connect=fn;$('lab15').ontoggle=showPlan;$('run15').onclick=run;$('cancel15').onclick=()=>cancel?.abort();$('csv15').onclick=download;
  setInterval(()=>{if($('lab15').open)showPlan();if(cancel&&connect().busy)cancel.abort()},1000);
 }
 return {init};
})();
