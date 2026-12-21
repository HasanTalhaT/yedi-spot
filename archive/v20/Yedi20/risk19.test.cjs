const test=require('node:test'),assert=require('node:assert/strict'),risk=require('./risk19.js'),p=require('./pilot17.js');
const now=Date.UTC(2026,0,1,21),base={now,budget:500,history:[],marks:[]};
test('loss on both sides triggers at 10 TRY, not percent sums',()=>{
 const a=risk.measure({...base,history:[{at:now,net:-8}],marks:[{net:-2,floorNet:-4}]});
 assert.equal(a.hit,true);assert.equal(a.remaining,0);assert(!a.ok)
});
test('Istanbul day rolls at 21:00 UTC and lock survives budget increase',()=>{
 const history=[{at:now-1,net:-99}];
 assert.equal(risk.measure({...base,history,lockedDay:risk.day(now-1)}).remaining,10);
 assert(!risk.measure({...base,history,budget:5000,lockedDay:risk.day(now)}).ok);
});
test('unknown prices, missing fees and nonfinite values deny entry',()=>{
 assert(!risk.measure({...base,marks:[null]}).ok);
 assert(!risk.measure({...base,history:[{at:now,net:null}]}).ok);
 assert(!risk.measure({...base,budget:NaN}).ok);
});
test('open risks reserved without spending floating gains',()=>{
 const r=risk.measure({...base,marks:[{net:12,floorNet:-2},{net:-3,floorNet:-1}]});assert.equal(r.remaining,5)
});
test('sale quantity after fee is rounded down, not up',()=>{
 const opt={qty:1100000000n,price:100000000n,step:100000000n,min:900000000n,minQty:100000000n,floor:99000000n,fee:.0015,remaining:2};
 assert.equal(risk.exitCheck(opt).sell,1000000000n);
 assert.throws(()=>risk.exitCheck({...opt,min:1000000000n}));
 assert.throws(()=>risk.exitCheck({...opt,remaining:.01}));
});
test('expire 10 second check and reject old signal',()=>{
 assert(risk.fresh(now-10000,now,now-100,now-300000));
 assert(!risk.fresh(now-10001,now,now,now-300000));
 assert(!risk.fresh(now,now,now,now-600000));
 assert(!risk.fresh(now,now,now-10500,now-300000))
});
test('research-only channel cannot authorise orders and two slices must pass',()=>{
 const m={net:3,ddPct:1,returnPct:1,closed:25,open:0,wins:16,grossProfit:6,grossLoss:3};
 const row={id:'trend',train:m,test:m,stress:m,lag:m,halves:[m,m]};
 assert.equal(p.decision(row),'');
 assert(p.decision({...row,id:'channel'}));
 assert(p.decision({...row,halves:[m,{...m,net:-1}]}));
 assert(p.decision({...row,stress:{...m,net:0}}))
});
