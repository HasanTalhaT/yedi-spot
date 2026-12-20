// SPDX-License-Identifier: GPL-3.0-only
'use strict';
const Risk19=(()=>{
 const day=t=>Math.floor((t+10800000)/86400000);
 const finite=Number.isFinite;
 function measure({budget,history,marks,now,lockedDay}){
  const limit=Math.floor(budget*2+1e-7)/100;
  const locked=day(now)===lockedDay;
  const unknown=reason=>({ok:false,locked,limit,reason});
  if(!finite(limit)||limit<=0||!Number.isSafeInteger(now))return unknown('Geçerli bir bütçe girin.');
  let realized=0,open=0,reserved=0;
  for(const x of history){
   if(!Number.isSafeInteger(x.at)||x.at>now+5000)return unknown('İşlem zamanı doğrulanamadı. Windows saatini kontrol edin.');
   if(day(x.at)!==day(now))continue;
   if(!finite(x.net))return unknown('Kapanan işlemin ücreti eksik. Binance TR geçmişini kontrol edin.');
   realized+=x.net;
  }
  for(const m of marks){
   if(!finite(m?.net)||!finite(m.floorNet))return unknown('Açık pozisyon fiyatı eksik. Güncel defter bekleniyor.');
   open+=m.net;
   reserved+=Math.max(0,-m.net,-m.floorNet);
  }
  const used=Math.max(0,-realized)+reserved;
  const loss=Math.max(0,-realized)+Math.max(0,-open);
  const hit=loss>=limit-1e-8;
  const remaining=Math.max(0,limit-used);
  const reason=locked||hit?'Günlük zarar eşiği aşıldı. Otomatik alımlar TSİ 00.00’a kadar kapalı.':remaining<.01?'Açık işlemlerin tahmini riski günlük payı doldurdu.':'';
  return {ok:!reason,locked,limit,realized,open,loss,remaining,hit,reason};
 }
 function exitCheck({qty,price,step,min,minQty,floor,fee,remaining}){
  if(![qty,price,step,min,minQty,floor].every(x=>typeof x==='bigint'&&x>0n)||floor>=price||!finite(fee)||fee<0||fee>.003||!finite(remaining))throw Error('Satış hesabı doğrulanamadı.');
  const unit=100000000n,rate=BigInt(Math.ceil(fee*1e8));
  const sell=qty*(unit-rate)/unit/step*step;
  if(sell<minQty||sell*floor<min*unit)throw Error('Ücret sonrası stop satışı asgari tutarı karşılamıyor.');
  // Estimate economic loss on the sellable portion. Remaining base-asset dust is not cash.
  const loss=Number(sell)/1e8*(Number(price)/1e8/(1-fee)-Number(floor)/1e8*(1-fee));
  if(!finite(loss)||loss>remaining+1e-8)throw Error('Tahmini stop kaybı günlük kalan risk payını aşıyor.');
  return {sell,loss};
 }
 function fresh(start,now,quoteTime,signalTime){
  return [start,now,quoteTime,signalTime].every(Number.isSafeInteger)&&now>=start&&now-start<=10000&&now>=quoteTime-2000&&now-quoteTime<=10000&&signalTime===Math.floor(now/300000)*300000-300000;
 }
 return Object.freeze({day,measure,exitCheck,fresh});
})();
if(typeof module!=='undefined')module.exports=Risk19;
