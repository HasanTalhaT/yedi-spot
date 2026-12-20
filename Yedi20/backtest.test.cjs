// SPDX-License-Identifier: GPL-3.0-or-later
const test = require('node:test');
const assert = require('node:assert/strict');
const {run} = require('./backtest.js');

function fixture(n=216) {
  const rows = Array.from({length:n}, (_,i)=>[i*300000,100,100,100,100,10]);
  const signals = rows.map((_,i)=>({entry:i===200, exit:false}));
  function bar(i,o,h,l,c=o,v=10) { rows[i]=[i*300000,o,h,l,c,v]; }
  return {rows,signals,bar,replay:(profile='sample',fee=0)=>run(rows,signals,{profile,fee})};
}
test('startup trim precedes shift, final entry suppressed, collisions ignored',()=>{
  const x=fixture();
  x.signals[199].entry=true;
  x.signals[200].exit=true;
  x.signals[214].entry=true;
  assert.deepEqual(x.replay(),{trades:[],open:false});
});
test('signal takes precedence over stop and ROI on next open',()=>{
  const x=fixture();
  x.signals[201].exit=true;
  x.bar(202,99,108,80);
  assert.deepEqual(x.replay().trades,[{start:201*300000,end:202*300000,entry:100,exit:99,reason:'exit_signal',pnl:-.01}]);
});
test('entry-bar stop has priority, gap below stop uses open',()=>{
  const x=fixture();
  x.bar(201,100,105,89);
  assert.equal(x.replay().trades[0].exit,90);
  x.bar(201,100,100,100);
  x.bar(202,82,88,80);
  assert.equal(x.replay().trades[0].exit,82);
});
test('ROI strictly above threshold, new tier at 30 and 60 minutes',()=>{
  const x=fixture();
  x.bar(201,100,104,100);
  x.bar(207,103,104,99);
  assert.equal(x.replay().trades[0].exit,103);
  x.bar(207,100,102,100);
  x.bar(213,100,102,99);
  assert.equal(x.replay().trades[0].pnl,.01);
});
test('sample applies two-sided fees and final open liquidation',()=>{
  const x=fixture();
  x.bar(215,99,100,97,98);
  const a=x.replay('sample',.0015).trades[0];
  assert.equal(a.reason,'force_exit');
  assert.equal(a.exit,99);
  assert.ok(Math.abs(a.pnl-(.99*.9985/1.0015-1))<1e-8);
  x.bar(201,100,105,100);
  assert.equal(x.replay('sample',.0015).trades[0].pnl,.04);
});
test('OCO ignores exit signal, subtracts both fees and gives stop precedence',()=>{
  const x=fixture();
  x.signals[201].exit=true;
  x.bar(202,100,100.3,100);
  x.bar(203,100,101,100);
  const t=run(x.rows,x.signals,{profile:'oco'}).trades[0];
  assert.equal(t.pnl,.0012);
  assert.equal(t.end,203*300000);
  x.bar(203,100,101,99.6);
  assert.equal(x.replay('oco',.0015).trades[0].reason,'stop_limit');
});
test('OCO below limit remains open until a subsequent fill, target cancelled',()=>{
  const x=fixture(204);
  x.bar(202,100,101,98,98);
  x.bar(203,98,99,97);
  assert.deepEqual(x.replay('oco'),{trades:[],open:true});
  x.bar(203,98,102,98);
  assert.equal(x.replay('oco').trades[0].pnl,-.0065);
});
test('missing candles and unknown profiles rejected',()=>{
  const x=fixture();
  assert.throws(()=>x.replay('other'));
  x.rows[101][0]+=300000;
  assert.throws(()=>x.replay());
});
