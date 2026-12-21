// SPDX-License-Identifier: GPL-3.0-only
// Tests for the Freqtrade adaptation documented in protect.js.
const {test} = require('node:test');
const assert = require('node:assert/strict');
const {locks,spread} = require('./protect.js');
const m = 60000;
const btc='BTC_TRY', eth='ETH_TRY';
const trade=(mins, ratio=-0.001, pair=btc, stopped=false) =>
  ({at: mins*m, ratio, net:100*ratio, pair, stopped});
const globalLock=(rows,t,cfg)=>locks(rows,t*m,cfg).find(x=>x.pair==='*');

test('Spread uses ask and validates quotes even with filter disabled',()=>{
  assert(spread(99,100,0.01));
  assert(!spread(98.99,100,0.01));
  assert(spread(90,100,0));
  for(const x of [NaN,Infinity,0,-1,101,'100']) assert(!spread(x,100,0.03));
});
test('Cooldown expires on the exact minute and ignores future rows',()=>{
  const rows=[trade(11),trade(8)];
  assert.equal(locks(rows,8*m)[0].until,9*m);
  assert.deepEqual(locks(rows,9*m),[]);
  assert.equal(locks(rows,9*m,{cooldown:5})[0].until,13*m);
  assert.equal(rows[0].at,11*m);
});
test('StoplossGuard uses negative stops only and persists beyond lookback',()=>{
  const rows=[trade(0,-.001,btc,true),trade(14,-.001,eth,true),trade(17,.02,btc,true),trade(59,-.001,btc,true)];
  assert(!globalLock(rows,18));
  assert.equal(globalLock(rows,88).until,89*m);
  assert(!globalLock(rows,89));
  assert.equal(globalLock(rows,15,{stopCount:2}).until,44*m);
});
test('MaxDrawdown includes zero baseline, requires four and locks after recovery',()=>{
  const rows=[trade(1,-.02),trade(2,-.019,eth),trade(3,.06),trade(1440,.002)];
  assert(!globalLock(rows,3));
  assert.equal(globalLock(rows,1499).until,1500*m);
  assert(!globalLock(rows,1500));
  assert(!globalLock(rows,1440,{drawdown:.039}));
});
test('LowProfitPairs isolates pairs and uses ratio sums',()=>{
  const rows=[trade(1),trade(2,.001),trade(3,-.001,eth),{...trade(360),net:100}];
  assert.deepEqual(locks(rows,10*m),[]);
  const active=locks(rows,389*m);
  assert.equal(active.length,1);
  assert.equal(active[0].pair,btc);
  assert.equal(active[0].until,390*m);
  assert.deepEqual(locks(rows,390*m),[]);
});
test('Reject invalid ratio or configuration',()=>{
  assert.throws(()=>locks([trade(1,NaN)],m),TypeError);
  assert.throws(()=>locks([],m,{stopCount:0}),RangeError);
});
