// SPDX-License-Identifier: GPL-3.0-only
const assert=require('node:assert/strict');
const {compute}=require('./metrics15.js');
const near=(a,b)=>assert.ok(Math.abs(a-b)<1e-8,a+' != '+b);
const t=Date.UTC(2025,1,1), day=86400000;
const empty={budget:1000,final:1000,keys:['BTC','ETH'],fee:.01,slip:.02,slots:2,events:[],equity:[]};
const flat=compute(empty);
assert.equal(flat.profitFactor,null);
assert.equal(flat.closed,0);
assert.equal(flat.bootstrap95,null);
assert.ok(flat.warnings.length);
const events=[
  {at:t-60000,k:'BTC',side:'buy',qty:2,price:100,feeTL:2,cash:798},
  {at:t,k:'ETH',side:'buy',qty:1,price:200,feeTL:2,cash:596},
  {at:t,k:'BTC',side:'sell',qty:2,price:150,feeTL:3,cash:893}
];
const value=893+180*.98*.99;
const mixed={...empty,events,marks:{ETH:180},final:value,equity:[[t-60000,990],[t,value]]};
const m=compute(mixed);
near(m.net,value-1000);
near(m.returnPct,(value-1000)/10);
near(m.realized,95);
near(m.unrealized,180*.98*.99-202);
near(m.fees,7);
near(m.ddPct,1);
assert.equal(m.open,1);
assert.equal(m.avgHoldMinutes,1);
assert.deepEqual(m.byPair[0],{k:'BTC',closed:1,wins:1,net:95});
assert.deepEqual(m.months,[{month:'2025-01',net:-10},{month:'2025-02',net:value-990}]);
const complete={...mixed,events:[...events,{at:t+60000,k:'ETH',side:'sell',qty:1,price:100,feeTL:1,cash:992}],
  final:992,equity:[...mixed.equity,[t+60000,992]]};
const c=compute(complete);
near(c.ddPct,(value-992)*100/value);
near(c.profitFactor,95/103);
near(c.winPct,50);
near(c.expectancy,-4);
assert.equal(c.maxLossStreak,1);
assert.equal(c.open,0);
const equity=Array.from({length:65},(_,i)=>[t+day*i,1000]);
assert.deepEqual(compute({...empty,equity}).bootstrap95,[0,0]);
assert.equal(compute({...empty,equity:equity.filter((_,i)=>i!==10)}).bootstrap95,null);
for(const change of [{slots:1},{marks:{}},{final:NaN},{final:1050},{equity:[[t,value],[t-1,value]]},
  {events:[events[0],events[0]]},{events:[events[2]]},{events:[...events.slice(0,2),{...events[2],qty:1}]},
  {events:[{...events[0],cash:0},...events.slice(1)]}]){
  assert.throws(()=>compute({...mixed,...change}),/geçersiz/);
}
console.log('Metrics15 tests passed');
