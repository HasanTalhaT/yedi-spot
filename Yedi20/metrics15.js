// SPDX-License-Identifier: GPL-3.0-only
// All money values in TRY. Input costs are rates. Output percentages use 1 = 1%.
const Metrics15 = (() => {
  'use strict';
  const day = 86400000;
  function check(condition, detail) {
    if (!condition) throw new Error('Performans verisi geçersiz. ' + detail);
  }
  const money = x => Number.isFinite(x) && x >= 0;
  const timestamp = x => Number.isSafeInteger(x) && x >= 0 && x <= 8640000000000000;
  const close = (x,y) => Math.abs(x-y) <= 1e-6 + 1e-9 * Math.max(Math.abs(x),Math.abs(y));

  // Seeded circular 7-day block bootstrap of the arithmetic mean, in % per day.
  // Estimates sampling variability within the observed period, not future returns.
  function bootstrap(values) {
    const n = values.length;
    if (n < 60) return null;
    let seed = 1507;
    const sums = values.map((_,i) => {
      let total = 0;
      for (let j=0; j<7; j++) total += values[(i+j)%n];
      return total;
    });
    const estimates = [];
    for (let i=0; i<1000; i++) {
      let sum = 0;
      for (let t=0; t<n; t+=7) {
        seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
        const start = Math.floor(seed / 4294967296 * n);
        if (t+7<=n) sum += sums[start];
        else for (let j=0; j<n-t; j++) sum += values[(start+j)%n];
      }
      estimates.push(sum/n);
    }
    estimates.sort((a,b) => a-b);
    return [estimates[24], estimates[974]];
  }

  function compute(result) {
    check(result && typeof result==='object','Sonuç eksik.');
    const {budget, final, keys, events, equity, marks={}, fee=0, slip=0} = result;
    check(money(budget) && budget>0 && money(final),'Bakiye hatalı.');
    check(money(fee) && fee<1 && money(slip) && slip<1,'Maliyet oranı hatalı.');
    check(Array.isArray(keys) && keys.length && keys.every(k=>typeof k==='string' && k.trim())
      && new Set(keys).size===keys.length,'Pariteler eksik veya tekrarlı.');
    check(Array.isArray(events) && Array.isArray(equity),'İşlem veya değer dizisi eksik.');
    const slots = result.slots ?? keys.length;
    check(Number.isInteger(slots) && slots>0,'Pozisyon sınırı hatalı.');
    const pairs = new Map(keys.map(k=>[k,{k,net:0,closed:0,wins:0}]));
    const positions = new Map();
    let realized=0, fees=0, cash=budget, closed=0, wins=0, grossProfit=0, grossLoss=0;
    let maxLossStreak=0, streak=0, held=0, previous=-1;
    for (const e of events) {
      check(e && pairs.has(e.k) && timestamp(e.at) && e.at>=previous,'İşlem sırası veya parite hatalı.');
      previous=e.at;
      const {k,side,qty,price,feeTL}=e;
      const amount=qty*price;
      check(money(price) && price>0 && money(qty) && qty>0 && money(feeTL)
        && Number.isFinite(amount) && amount>0,'Fiyat, miktar veya komisyon hatalı.');
      fees+=feeTL;
      if (side==='buy') {
        check(!positions.has(k) && positions.size<slots,'Aynı paritede ikinci alış veya pozisyon sınırı aşıldı.');
        const cost=amount+feeTL;
        positions.set(k,{cost,qty,at:e.at});
        cash-=cost;
      } else {
        const p=positions.get(k);
        check(side==='sell' && p && Math.abs(p.qty-qty)<=1e-9*p.qty,'Satış miktarı açık pozisyonla uyuşmuyor.');
        const net=amount-feeTL-p.cost;
        cash+=amount-feeTL;
        realized+=net;
        closed++;
        held+=e.at-p.at;
        const pair=pairs.get(k);
        pair.net+=net;
        pair.closed++;
        if (net>0) {wins++; pair.wins++; grossProfit+=net;}
        if (net<0) grossLoss-=net;
        streak=net<0?streak+1:0;
        maxLossStreak=Math.max(maxLossStreak,streak);
        positions.delete(k);
      }
      check(Number.isFinite(cash) && cash>=-1e-6 && (e.cash==null || (Number.isFinite(e.cash) && close(cash,e.cash))),
        'Nakit hareketi uyuşmuyor.');
    }
    let unrealized=0;
    for (const [k,p] of positions) {
      check(marks && money(marks[k]) && marks[k]>0,'Son fiyat eksik. '+k);
      const pnl=p.qty*marks[k]*(1-slip)*(1-fee)-p.cost;
      unrealized+=pnl;
      pairs.get(k).net+=pnl;
    }
    const net=final-budget;
    check(Number.isFinite(unrealized) && close(final,budget+realized+unrealized),'İşlem toplamları son bakiyeyle uyuşmuyor.');
    let peak=budget, ddPct=0, last=budget, lastTime=-1, lastDay=-1;
    const months=[], daily=[], warnings=[];
    let gap=false;
    for (const point of equity) {
      check(Array.isArray(point) && timestamp(point[0]) && point[0]>=lastTime && money(point[1]),'Değer eğrisi hatalı.');
      const [at,value]=point;
      const d=Math.floor(at/day);
      if (d!==lastDay) {
        if (lastDay>=0 && d!==lastDay+1) gap=true;
        daily.push(value);
        lastDay=d;
        const month=new Date(d*day).toISOString().slice(0,7);
        if (months.at(-1)?.month!==month) months.push({month,net:0});
      } else daily[daily.length-1]=value;
      months.at(-1).net+=value-last;
      peak=Math.max(peak,value);
      ddPct=Math.max(ddPct,100*(peak-value)/peak);
      last=value;
      lastTime=at;
    }
    check(close(last,final) && previous<=lastTime,'Değer eğrisi son bakiye veya işlem zamanıyla uyuşmuyor.');
    // Exclude both endpoint days, which can have only partial observations.
    const returns=[];
    for(let i=1;i<daily.length-1;i++) {
      if (daily[i-1]<=0) {gap=true; break;}
      returns.push((daily[i]/daily[i-1]-1)*100);
    }
    if (closed<30) warnings.push('30’dan az kapanmış işlem var. Sonuçlar sınırlı bir örneğe dayanıyor.');
    if (positions.size) warnings.push('Açık pozisyonlar tahmini satış maliyeti düşülerek değerlendi.');
    if (gap) warnings.push('Günlük seri kesintili. Güven aralığı hesaplanmadı.');
    else if (returns.length<60) warnings.push('Günlük ortalama getiri aralığı için 60 tam gün gerekiyor.');
    return {net,returnPct:net/budget*100,ddPct,profitFactor:grossLoss?grossProfit/grossLoss:null,
      closed,wins,winPct:closed?wins/closed*100:0,realized,unrealized,fees,open:positions.size,
      byPair:[...pairs.values()],months,expectancy:closed?realized/closed:null,
      avgHoldMinutes:closed?held/closed/60000:null,grossProfit,grossLoss,maxLossStreak,
      days:daily.length,bootstrap95:gap?null:bootstrap(returns),warnings};
  }
  return Object.freeze({compute});
})();
if (typeof module!=='undefined' && module.exports) module.exports=Metrics15;
