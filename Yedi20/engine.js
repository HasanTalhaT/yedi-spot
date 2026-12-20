// SPDX-License-Identifier: GPL-3.0-only
// Yedi 14 JS port, modified from Freqtrade 2026.11 SampleStrategy and IStrategy.
// https://github.com/freqtrade/freqtrade/tree/5defb92b6064de80c19c197f7d7668015118f4ba/freqtrade
'use strict';
const FTEngine=(()=>{
 const frame=300000;
 const boundary=(now=Date.now())=>Math.floor(now/frame)*frame;
 function series(rows){
  const gains=[0,0],sums=[0,0,0],counts=[0,0,0],means=[0,0,0],out=[],typical=[];
  for(let i=0;i<rows.length;i++){
   const r=rows[i], [time,o,h,l,c,v]=r;
   if(r.length!==6||!r.every(Number.isFinite)||time%frame||i&&time-rows[i-1][0]!==frame||!(v>=0&&l>0&&l<=Math.min(c,o)&&h>=Math.max(c,o)))throw Error('5 dakikalık seri eksik veya geçersiz.');
   let rsi=null,tema=null;
   const delta=i?c-rows[i-1][4]:0;
   for(let j=0;j<2;j++){
    const move=Math.max(0,j?-delta:delta);
    gains[j]=i<=14?gains[j]+move:(gains[j]*13+move)/14;
    if(i===14)gains[j]/=14;
   }
   const size=gains[0]+gains[1];
   if(i>=14)rsi=size<1e-14?0:100*(gains[0]/size);
   let value=c;
   for(let j=0;j<3;j++){
    counts[j]++;
    if(counts[j]<=9){
     sums[j]+=value;
     if(counts[j]<9)break;
     means[j]=sums[j]/9;
    }else means[j]+=(value-means[j])*.2;
    value=means[j];
    if(j===2)tema=means[2]+3*(means[0]-means[1]);
   }
   typical.push((h+l+c)/3);if(typical.length>20)typical.shift();
   const mid=typical.reduce((s,n)=>s+n,0)/typical.length;
   const prev=out.at(-1),ready=i>=25&&v>0;
   const entry=ready&&prev.rsi<=30&&rsi>30&&tema<=mid&&tema>prev.tema;
   const exit=ready&&prev.rsi<=70&&rsi>70&&tema>mid&&tema<prev.tema;
   out.push({time,close:c,entry,exit,rsi,tema,mid});
  }
  return out;
 }
 function roi(age){return age>=60?.01:age>=30?.02:.04}
 function reason({age,entry,price,fee,exit,enter}){
  if(![age,entry,price,fee].every(Number.isFinite)||age<0||entry<=0||price<=0||fee<0||fee>=1)throw Error('Çıkış verisi eksik');
  if(exit&&!enter)return 'exit_signal';
  if(price<=entry*.9)return 'stop_loss';
  return Number((price*(1-fee)/(entry*(1+fee))-1).toFixed(8))>roi(age)?'roi':null;
 }
 const cache=new Map(),pending=new Map(),retry=new Map();
 const latest=k=>{const x=cache.get(k);return x?.time===boundary()-frame?x:null};
 async function load(k){
  if(latest(k))return latest(k);
  if(pending.has(k))return pending.get(k);
  if(Date.now()<retry.get(k))throw Error('5 dk veri yenileniyor');
  if(!['BTC','ETH','SOL','XRP','BNB','DOGE'].includes(k))throw Error('Geçersiz parite');
  const start=boundary();retry.set(k,Date.now()+15000);
  const job=(async()=>{
   const r=await public10('https://api.binance.me/api/v1/klines?symbol='+k+'TRY&interval=5m&limit=1000&endTime='+(start-1),{signal:AbortSignal.timeout(8500),redirect:'error',cache:'no-store',credentials:'omit'});
   if(!r.ok)throw Error('Piyasa verisi alınamadı');
   const a=await r.json();
   if(!Array.isArray(a)||a.length!==1000||a.at(-1)[0]!==start-frame||start!==boundary())throw Error('Eski veya eksik mum');
   const rows=a.map(r=>{
    if(r[6]!==r[0]+frame-1||r.slice(1,6).some(n=>n==null||String(n).trim()===''))throw Error('Mum kapanışı doğrulanamadı');
    return r.slice(0,6).map(Number);
   });
   const signals=series(rows),result={...signals.at(-1),signals,rows};
   cache.set(k,result);return result;
  })();
  pending.set(k,job);
  try{return await job}finally{pending.delete(k)}
 }
 return {frame,boundary,series,reason,roi,latest,load};
})();
if(typeof module!=='undefined')module.exports=FTEngine;
