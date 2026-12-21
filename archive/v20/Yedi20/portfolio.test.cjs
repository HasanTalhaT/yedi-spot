// SPDX-License-Identifier: GPL-3.0-only
'use strict';
const test=require('node:test');
const assert=require('node:assert/strict');
const {run,prepare}=require('./portfolio.js');
const M=300000, at=i=>(1000+i)*M;
const close=(a,b)=>assert(Math.abs(a-b)<1e-7,a+' != '+b);
function fixture(keys=['BTC'],length=4){
 const data={},sig={},rules={},n=1000+length;
 for(const k of keys){
  data[k]=Array.from({length:n},(_,i)=>[i*M,100,100,100,100,5000]);
  sig[k]=data[k].map(([time])=>({time,entry:false,exit:false}));
  rules[k]={tick:.01,step:.001,min:10,low:.01,high:1e8,loQty:.001,hiQty:1e6,oco:true};
 }
 const prepared={keys,data,sig,n};
 function signal(i,k='BTC',entry=true,exit=false){Object.assign(sig[k][1000+i],{entry,exit})}
 function bar(i,o,h=o,l=o,c=o,v=5000,k='BTC'){data[k][1000+i]=[at(i),o,h,l,c,v]}
 function replay(opt={},p=prepared){return run(p,{budget:1000,fee:0,slip:0,profile:'oco',rules,...opt})}
 return {data,sig,rules,prepared,bar,signal,replay};
}
test('one slot cannot use proceeds or capacity released later in the same candle',()=>{
 const x=fixture(['BTC','ETH']);
 x.signal(-1);x.signal(0,'ETH');x.signal(1,'ETH');
 x.bar(1,100,101);
 const r=x.replay({slots:1});
 assert.equal(r.part,500);
 assert.equal(r.counts.slots,1);
 assert.deepEqual(r.events.map(e=>[e.k,e.side,e.at]),[
   ['BTC','buy',at(0)],['BTC','sell',at(1)],['ETH','buy',at(2)]
 ]);
 assert.equal(r.events[2].qty,5);
});
test('six simultaneous positions fit a cent-denominated budget and include entry fees',()=>{
 const keys=['BTC','ETH','BNB','DOGE','XRP','SOL'];
 const x=fixture(keys);
 keys.forEach(k=>x.signal(-1,k));
 const r=x.replay({budget:1000.01,fee:.0015});
 assert.deepEqual(r.open,keys);
 assert.equal(r.part,166.66);
 assert(r.cash>=0);
 let cash=1000.01;
 for(const e of r.events){
  assert(e.price*e.qty+e.feeTL<=r.part);
  cash-=e.qty*e.price*1.0015;
  close(e.cash,cash);
 }
 close(r.cash,cash);
});
test('two-sided fees, step rounding and cash reconcile through realized exit',()=>{
 const x=fixture();x.signal(-1);x.bar(0,100,102);
 const r=x.replay({fee:.0015});
 const [b,s]=r.events;
 assert.equal(b.qty,9.985);
 assert.equal(s.price,100.43);
 assert.equal(s.reason,'target');
 close(b.feeTL,100*b.qty*.0015);close(s.feeTL,100.43*s.qty*.0015);
 close(r.final,1000+9.985*(100.43*.9985-100*1.0015));
 close(r.final,r.cash);
});
test('open positions valued at last close net of estimated selling fee and slip, no fictitious sale',()=>{
 const x=fixture();x.signal(-1);x.bar(3,100,100,99.8,99.85);
 const r=x.replay({fee:.0015,slip:.0005,profile:'sample'});
 assert.deepEqual(r.open,['BTC']);assert.equal(r.events.length,1);
 assert.equal(r.marks.BTC,99.85);
 close(r.final,r.cash+r.events[0].qty*99.85*.9995*.9985);
 close(r.maxDD,1-r.final/1000);
});
test('ambiguous OCO bar defaults to stop, optimistic branch takes target',()=>{
 const x=fixture();x.signal(-1);x.bar(0,100,101,99.5);
 for(const optimistic of [false,true]){
  const r=x.replay({optimistic});
  assert.equal(r.counts.ambiguous,1);
  assert.equal(r.events[1].reason,optimistic?'target':'stop_limit');
  close(r.events[1].price,optimistic?100.12:99.65);
 }
});
test('gap below stop limit stays armed and cancels target until recovery',()=>{
 const x=fixture();x.signal(-1);
 x.bar(1,97,99,96);x.bar(2,98,99,97);x.bar(3,98,104,97);
 const early=x.replay({end:1003});
 assert.deepEqual(early.open,['BTC']);assert.equal(early.counts.gap,1);
 close(early.final,980);
 const r=x.replay();
 assert.equal(r.events[1].at,at(3));assert.equal(r.events[1].reason,'stop_limit');
 close(r.events[1].price,99.35);
});
test('sample gap stop cannot fill at better historical trigger',()=>{
 const x=fixture();x.signal(-1);x.bar(1,80,90,78);
 const r=x.replay({profile:'sample'});
 assert.equal(r.events[1].price,80);assert.equal(r.events[1].reason,'stop_loss');
 close(r.final,800);
});
test('exit collision, startup boundary, last candle entry and delayed signal handling',()=>{
 const x=fixture();
 x.signal(-2);x.signal(-1,'BTC',true,true);x.signal(3);
 assert.equal(x.replay().events.length,0);
 x.signal(0);
 for(const delay of [0,1]){
  const b=x.replay({delay}).events[0];
  assert.equal(b.at,at(1+delay));assert.equal(b.signalAt,at(0));
 }
});
test('no future information leaks through histories, final marking or event decisions',()=>{
 const x=fixture(['BTC','ETH'],8);
 x.signal(-1);x.signal(1,'ETH');x.bar(1,100,101);x.bar(4,100,100,99.5,100,5000,'ETH');
 x.signal(5);x.bar(7,100,110,70);
 const all=x.replay();
 for(let i=1;i<8;i++){
  const n=1000+i;
  const truncate=obj=>Object.fromEntries(Object.entries(obj).map(([k,rows])=>[k,rows.slice(0,n)]));
  const short=x.replay({},{keys:x.prepared.keys,data:truncate(x.data),sig:truncate(x.sig),n});
  assert.deepEqual(short,x.replay({end:n}));
  assert.deepEqual(short.events,all.events.filter(e=>e.at<at(i)));
  assert.deepEqual(short.equity,all.equity.slice(0,i));
 }
});
test('current high, low and close cannot change buy at open',()=>{
 const x=fixture();x.signal(-1);
 const buy=x.replay().events[0];
 x.bar(0,100,120,80,81);
 assert.deepEqual(x.replay().events[0],buy);
});
test('previous candle participation cap and actual fill volume both enforced',()=>{
 const x=fixture();x.signal(-1);x.bar(-1,100,100,100,100,999);
 assert.equal(x.replay().events.length,0);
 x.bar(-1,100);x.bar(0,100,100,100,100,1);
 assert.equal(x.replay().events.length,0,'entry exceeds entire candle volume');
});
test('malformed chronology, bad exchange constraints and bad configuration fail closed',()=>{
 const x=fixture();x.signal(-1);
 for(const opt of [{slots:7},{budget:100.001},{fee:.03},{delay:2},{rules:{}}])assert.throws(()=>x.replay(opt));
 x.rules.BTC.oco=false;assert.throws(()=>x.replay());
 x.data.BTC[1000][0]+=M;
 assert.throws(()=>prepare(x.data));
});
