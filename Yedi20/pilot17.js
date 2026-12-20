// SPDX-License-Identifier: GPL-3.0-only
'use strict';
const Pilot17=(()=>{
 const names={base:'RSI dönüşü',trend:'Trend dönüşü',breakout:'Hacimli kırılım',channel:'4 saatlik kanal',wave:'Dalga',flow:'Akış'};
 // All inputs through i are closed. Live and historical filters use the same window.
 function signal(id,a,s,i){
  if(id==='flow'){
   // Hourly sample of a three-day trend, then a pullback and reclaim.
   if(i<864||s[i].exit||(a[i][0]+300000)%3600000||a[i][5]<=0)return false;
   let fast=0,slow=0,peak=0,bottom=Infinity;
   for(let j=i-864;j<i;j++){
    slow+=a[j][4];
    if(j>=i-144){fast+=a[j][4];peak=Math.max(peak,a[j][2])}
    if(j>=i-24)bottom=Math.min(bottom,a[j][3]);
   }
   const c=a[i][4],ma=fast/144,day=c/a[i-288][4]-1;
   return ma>slow/864*1.01&&day>.02&&day<.12&&peak>bottom*1.015&&bottom<ma&&
    c>=ma&&c<ma*1.01&&c>a[i-12][4]&&c>a[i][1]&&s[i].rsi<67;
  }
  if(id==='wave'){
   // First closed-bar recovery after an abnormal downswing. No intra-bar path assumed.
   if(i<144||s[i].exit||!(s[i-1].rsi<=33&&s[i].rsi>33))return false;
   const [,o,h,l,c,v]=a[i];
   if(!(v>0&&c>o&&c>a[i-1][2]&&h>l&&(c-l)/(h-l)>=.65))return false;
   let low=Infinity,vol=0,range=0,maxVol=0;
   for(let j=i-144;j<i;j++){
    const b=a[j];
    if(j<i-12){range+=(b[2]-b[3])/b[4];vol+=b[5]}
    else{low=Math.min(low,b[3]);maxVol=Math.max(maxVol,b[5])}
   }
   const drop=1-low/a[i-12][4];
   return vol>0&&drop>=Math.max(.016,5*range/132)&&drop<=.07&&
    maxVol>2*vol/132&&c/low<=1.025&&c<a[i-12][4]&&c>a[i-144][4]*.90;
  }
  if(id==='base')return s[i].entry&&!s[i].exit;
  if(id==='channel'){
   if(i<288||s[i].exit||a[i][5]<=0||!(s[i].rsi>50&&s[i].rsi<75))return false;
   let ceiling=0,volume=0;
   for(let j=i-48;j<i;j++){ceiling=Math.max(ceiling,a[j][2]);volume+=a[j][5]}
   const price=a[i][4];
   return volume>0&&a[i][5]>volume/48&&price>ceiling&&price<=ceiling*1.003&&price>a[i-288][4]&&a[i][4]>a[i][1];
  }
  if(i<144||!['trend','breakout'].includes(id)||s[i].exit)return false;
  const c=a[i][4],v=a[i][5],r=s[i].rsi;
  if(!v||!Number.isFinite(r)||r>70||r<38)return false;
  let slow=0,fast=0,vol=0,high=0,range=0;
  for(let j=i-144;j<i;j++){
   const x=a[j];slow+=x[4];
   if(j>=i-24){fast+=x[4];vol+=x[5];high=Math.max(high,x[2]);range+=(x[2]-x[3])/x[4]}
  }
  if(!(fast/24>slow/144&&vol>0&&range/24<.008&&range/24>.0008))return false;
  return id==='trend'?a[i-1][4]<=fast/24&&c>fast/24&&v>=vol/24&&r<=60:
    c>high&&c<high*1.004&&v>1.6*vol/24;
 }
 function levels(id,entry,tick,fee){
  if(!Object.hasOwn(names,id)||entry<=0n||tick<=0n||!Number.isFinite(fee)||fee<0||fee>.02)throw Error('Geçersiz fiyat veya maliyet');
  const flow=id==='flow',wave=id==='wave',base=id==='base',d=100000000n,f=BigInt(Math.ceil(fee*1e8)),den=(d-f)**2n*10000n*tick;
  return {stop:entry*(flow?9780n:wave?9885n:base?9965n:9955n)/10000n/tick*tick,floor:entry*(flow?9700n:wave?9825n:base?9935n:9915n)/10000n/tick*tick,
   target:((entry*d*d*(flow?10500n:wave?10165n:base?10012n:10085n)+den-1n)/den)*tick};
 }
 function qualified(m,min){
  return m.closed>=min&&m.net>0&&m.ddPct<=5&&m.open===0&&m.wins>0&&m.grossProfit>1.2*m.grossLoss;
 }
 function choose(rows){
  return rows.filter(x=>['base','trend','breakout'].includes(x.id)&&qualified(x.train,20)).sort((a,b)=>(b.train.returnPct-b.train.ddPct)-(a.train.returnPct-a.train.ddPct))[0]?.id||null;
 }
 function evaluate(data,list,config){
  const node=typeof module!=='undefined'&&module.exports;
  const p=node?require('./portfolio.js'):Portfolio15,m=node?require('./metrics15.js'):Metrics15;
  const prep=p.prepare(data),rules=p.filters(list,prep.keys),split=1000+20*288;
  if(prep.n!==1000+30*288)throw Error('30 gün tamamlanmadı.');
  const profiles={};
  function run(id,opts){
   const result=p.run(profiles[id],{...config,profile:'oco',rules,levels17:(price,tick,fee)=>{
    const x=levels(id,BigInt(Math.round(price*1e8)),BigInt(Math.round(tick*1e8)),fee);
    return Object.fromEntries(Object.entries(x).map(([k,v])=>[k,Number(v)/1e8]));
   },...opts});
   const {returnPct,closed,net,ddPct,open,wins,grossProfit,grossLoss,fees}=m.compute(result);
   return {returnPct,closed,net,ddPct,open,wins,grossProfit,grossLoss,fees,counts:result.counts};
  }
  const rows=Object.keys(names).map(id=>{
   const sig={};
   for(const k of prep.keys)sig[k]=prep.sig[k].map((s,i)=>({...s,entry:signal(id,data[k],prep.sig[k],i)}));
   profiles[id]={...prep,sig};
   return {id,train:run(id,{end:split})};
  });
  // Rank only the original, live-enabled candidates. The channel stays research-only.
  const pick=choose(rows);
  for(const row of rows){
   row.test=run(row.id,{start:split});
   row.halves=[run(row.id,{start:split,end:split+1440}),run(row.id,{start:split+1440})];
   row.zero=run(row.id,{start:split,fee:0,slip:0});
   row.reason=explain(row.train,20);
   row.stress=run(row.id,{start:split,fee:Math.max(.003,config.fee*2),slip:.0015});
   row.lag=run(row.id,{start:split,delay:1});
  }
  const best=rows.find(r=>r.id===pick);
  const reason=decision(best);
  return {rows,pick,pass:!reason,reason,end:data[prep.keys[0]].at(-1)[0]+300000};
 }
 function explain(x,min){
  if(!x||![x.net,x.closed,x.open,x.ddPct,x.grossProfit,x.grossLoss,x.wins,x.returnPct].every(Number.isFinite))return 'Ölçüm eksik';
  if(x.closed<min)return 'Yetersiz kapanış ('+x.closed+'/'+min+')';
  if(x.net<=0)return 'Net kazanç yok';
  if(x.ddPct>5)return 'En büyük düşüş %5 üzerinde';
  if(x.open!==0)return 'Açık pozisyon var';
  if(!qualified(x,min))return 'Kâr faktörü 1,20 eşiğini geçemedi';
  return '';
 }
 function decision(best){
  if(!best||!['base','trend','breakout'].includes(best.id))return 'İlk 20 günde uygun aday çıkmadı.';
  for(const [title,m,n] of [['İlk 20 gün',best.train,20],['Son 10 gün',best.test,10],['Yüksek maliyet',best.stress,5],['Gecikme',best.lag,5]]){
   const why=explain(m,n);if(why)return title+' · '+why;
  }
  if(best.halves?.length!==2||!best.halves.every(h=>Number.isFinite(h?.net)&&h.net>0&&h.closed>=3&&h.open===0))return 'Son iki 5 günlük bölümde tutarlı sonuç yok.';
  return '';
 }
 return {names,signal,levels,qualified,choose,evaluate,decision,explain};
})();
if(typeof module!=='undefined')module.exports=Pilot17;
