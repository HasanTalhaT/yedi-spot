// SPDX-License-Identifier: GPL-3.0-only
// Shared-clock Yedi spot replay. Monetary values in TRY, fees as ratios.
'use strict';
const Portfolio15=(()=>{
 const node=typeof module!=='undefined'&&module.exports;
 const indicators=node?require('./engine.js'):FTEngine;
 const guards=node?require('./protect.js'):FTProtect;
 const bars=node?require('./bars15.js'):Bars15;
 const M=300000;
 const down=(v,t)=>Number((Math.floor(v/t+1e-9)*t).toFixed(8));
 const up=(v,t)=>Number((Math.ceil(v/t-1e-9)*t).toFixed(8));
 const check=(yes,text)=>{if(!yes)throw Error(text)};
 function filters(list,keys){
  const result={};
  for(const k of keys){
   const market=list.find(m=>m.symbol===k+'_TRY');
   check(market&&market.type===1&&market.spotTradingEnable===1,'Piyasa kapalı veya kural eksik · '+k);
   const f=Object.fromEntries(market.filters.map(x=>[x.filterType,x]));
   const a=f.PRICE_FILTER,l=f.LOT_SIZE;
   result[k]={tick:+a.tickSize,step:+l.stepSize,min:+(f.NOTIONAL||f.MIN_NOTIONAL).minNotional,low:+a.minPrice,high:+a.maxPrice,loQty:+l.minQty,hiQty:+l.maxQty,oco:market.ocoEnable===1};
  }
  return result;
 }
 function prepare(data){
  const keys=Object.keys(data),sig={};
  check(keys.length>0&&keys.length<=6,'Piyasa seçin.');
  const first=data[keys[0]];
  for(const k of keys){
   check(['BTC','ETH','SOL','XRP','BNB','DOGE'].includes(k),'Parite geçersiz.');
   const rows=data[k];bars.validate(rows);
   check(first.length===rows.length&&first[0][0]===rows[0][0]&&rows.length>1000,'Parite tarihleri eşleşmiyor.');
   sig[k]=indicators.series(rows);
  }
  return {keys,data,sig,n:first.length};
 }
 function run(prepared,opt){
  const {keys,data,sig,n}=prepared;
  const {budget,fee=.0015,slip=.0005,slots=6,profile='sample',rules,start=1000,end=n,delay=0,optimistic=false}=opt;
  check(Number.isFinite(budget)&&budget>=10&&budget<=1e10&&Math.abs(Math.round(budget*100)-budget*100)<1e-5,'TL bütçesi geçersiz.');
  check(['sample','oco'].includes(profile)&&[fee,slip].every(x=>Number.isFinite(x)&&x>=0&&x<=.02),'Profil veya maliyet geçersiz.');
  check([start,end,slots,delay].every(Number.isInteger)&&slots>=1&&slots<=6&&start>=1000&&end<=n&&end>start&&delay>=0&&delay<=1,'Simülasyon aralığı geçersiz.');
  const part=Math.floor(Math.round(budget*100)/keys.length)/100;
  const available={},positions=new Map(),events=[],equity=[],history=[],marks={},wait={},attempts=[];
  const counts={signals:0,slots:0,locked:0,rate:0,drift:0,size:0,liquidity:0,gap:0,ambiguous:0,missed:0};
  for(const k of keys){
   const f=rules[k];check(f&&[f.tick,f.step,f.min,f.high,f.hiQty].every(v=>Number.isFinite(v)&&v>0)&&f.loQty>=0&&f.low>=0&&(profile!=='oco'||f.oco),'Kural eksik · '+k);
   available[k]=part;
  }
  let cash=budget,peak=budget,underwater=0,locked=[];
  function record(k,side,at,price,qty,reason,signalAt){
   const paid=price*qty,feeTL=paid*fee;
   const change=(side==='buy'?-paid:paid)-feeTL;
   cash+=change;available[k]=Math.min(part,available[k]+change);
   check(cash>=-1e-6&&available[k]>=-1e-6&&price>0&&qty>0,'Bakiye uyuşmazlığı');
   events.push({k,side,at,price,qty,feeTL,cash,reason,signalAt});
  }
  for(let i=start;i<end;i++){
   const t=data[keys[0]][i][0];let reserved=0;
   // Entry decisions only use completed signals, previous liquidity and next open.
   // Never reuse proceeds or slots from exits later in the same candle.
   for(const k of keys){
    const j=i-1-delay,s=sig[k][j];
    if(j<start-1||!s.entry||s.exit)continue;
    counts.signals++;
    if(positions.has(k)||positions.size+reserved>=slots){counts.slots++;continue}
    if(wait[k]>t||locked.some(r=>r.until>t&&(r.pair==='*'||r.pair===k+'_TRY'))){counts.locked++;continue}
    while(attempts.length&&attempts[0]<=t-3600000)attempts.shift();
    if(profile==='oco'&&attempts.length>=6){counts.rate++;continue}
    const f=rules[k],[,o,,,,v]=data[k][i],prev=data[k][i-1];
    const price=up(o*(1+slip),f.tick);
    if(Math.abs(price/data[k][j][4]-1)>.005){counts.drift++;continue}
    const qty=down(Math.min(cash,available[k])/(price*(1+fee)),f.step);
    if(qty<f.loQty||qty>f.hiQty||qty+1e-12<11*f.step||price<f.low||price>f.high||(qty-f.step)*price*.95<f.min){counts.size++;continue}
    if(qty>prev[5]*.01){counts.liquidity++;continue}
    const {stop,floor,target}=opt.levels17?opt.levels17(price,f.tick,fee):{stop:down(price*.9965,f.tick),floor:down(price*.9935,f.tick),target:up(price*1.0012/(1-fee)**2,f.tick)};
    if(profile==='oco'&&(!(target>price&&stop<o&&stop>floor)||floor<f.low||target>f.high)){counts.size++;continue}
    const exitQty=down(qty*(1-fee),f.step);
    if(exitQty<f.loQty||exitQty*(profile==='sample'?down(price*.90*(1-slip),f.tick):floor)<f.min){counts.size++;continue}
    if(profile==='oco')attempts.push(t);
    // Do not let a fill rejection based on total bar volume free a slot at that bar's open.
    if(v<qty){reserved++;counts.liquidity++;continue}
    record(k,'buy',t,price,qty,'entry',s.time);
    positions.set(k,{price,qty,start:t,stop,floor,target,armed:false});
   }
   for(const [k,p] of positions){
    const [,o,h,l,c,v]=data[k][i],f=rules[k],tick=f.tick;
    if(v<p.qty*(t===p.start?2:1)){
     if(profile==='oco'&&v>0&&l<=p.stop)p.armed=true;
     counts.missed++;continue;
    }
    let price=0,reason='',signalAt=null;
    const taker=q=>down(q*(1-slip),tick);
    if(profile==='sample'){
     const prev=sig[k][i-1-delay];
     const stop=p.price*.9,goal=indicators.roi((t-p.start)/60000);
     const roiHit=price=>Number((price*(1-fee)/(p.price*(1+fee))-1).toFixed(8))>goal;
     const level=up(p.price*(1+fee)*(1+goal)/(1-fee),tick);
     const target=roiHit(level)?level:up(level+tick,tick);
     if(p.start<t&&prev.exit&&!prev.entry){price=taker(o);reason='exit_signal';signalAt=prev.time}
     else if(o<=stop){price=taker(o);reason='stop_loss';counts.gap++}
     else if(roiHit(o)){price=taker(o);reason='roi'}
     else {
      const both=l<=stop&&roiHit(h);
      if(both)counts.ambiguous++;
      if(l<=stop&&!(optimistic&&both)){price=taker(stop);reason='stop_loss'}
      else if(roiHit(h)){price=taker(Math.min(h,target));reason='roi'}
     }
    }else{
     if(p.armed){
      if(h>=p.floor){price=p.floor;reason='stop_limit'}
     }else if(o>=p.target){price=p.target;reason='target'}
     else{
      const both=o>p.stop&&l<=p.stop&&h>=p.target;
      if(both)counts.ambiguous++;
      if(l<=p.stop&&!(optimistic&&both)){
       p.armed=true;
       if(o<p.floor||l<p.floor)counts.gap++;
       const execution=taker(Math.min(o,p.stop));
       if(l>=p.floor&&execution>=p.floor)price=execution;
       else if(c>=p.floor||o<=p.stop&&h>=p.floor)price=p.floor;
       if(price)reason='stop_limit';
      }else if(h>=p.target){price=p.target;reason='target'}
     }
    }
    if(!reason)continue;
    if(price*p.qty<f.min||price<f.low||price>f.high){counts.missed++;continue}
    record(k,'sell',t,price,p.qty,reason,signalAt);
    positions.delete(k);
    const stopped=reason.startsWith('stop'),net=p.qty*(price*(1-fee)-p.price*(1+fee));
    // Bar close is the first guaranteed known time for an intrabar exit.
    const at=t+M;
    wait[k]=at+(profile==='oco'&&stopped?900000:60000);
    history.push({pair:k+'_TRY',at,net,ratio:net/(p.qty*p.price*(1+fee)),stopped});
    while(history[0].at<at-26*3600000)history.shift();
    locked=guards.locks(history,at);
   }
   let total=cash;
   for(const [k,p] of positions)total+=p.qty*data[k][i][4]*(1-slip)*(1-fee);
   check(Number.isFinite(total)&&total>=0,'Geçersiz portföy değeri.');
   peak=Math.max(total,peak);underwater=Math.max(underwater,1-total/peak);
   equity.push([t,total]);
  }
  for(const k of keys)marks[k]=data[k][end-1][4];
  return {keys,budget,fee,slip,slots,profile,part,delay,optimistic,events,equity,marks,counts,cash,final:equity.at(-1)[1],maxDD:underwater,open:[...positions.keys()]};
 }
 return Object.freeze({prepare,run,filters});
})();
if(typeof module!=='undefined')module.exports=Portfolio15;
