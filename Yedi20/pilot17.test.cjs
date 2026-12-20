const {test}=require('node:test'),assert=require('node:assert/strict'),p=require('./pilot17.js'),scalp=require('./scalp.js');
const good={closed:21,net:2,ddPct:1,open:0,wins:13,grossProfit:10,grossLoss:6,returnPct:3};
test('selection never ranks by holdout',()=>{
 assert.equal(p.choose([{id:'trend',train:good,test:{returnPct:-99}},{id:'base',train:{...good,returnPct:2},test:{returnPct:99}}]),'trend');
});
test('incomplete and negative training blocks fail',()=>{
 for(const x of [{net:-2},{open:1},{grossLoss:9},{closed:19},{ddPct:5.1},{wins:0}])assert.equal(p.choose([{id:'base',train:{...good,...x}}]),null)
});
test('base OCO uses the existing live tick math',()=>{
 for(const t of [1n,1000n,100000000n])assert.deepEqual(p.levels('base',24000000000000n,t,.0015),scalp.levels(24000000000000n,t,.0015));
});
test('future prices cannot change breakout',()=>{
 const a=Array.from({length:146},(_,i)=>[i,100,100.1,99.9,i>119?100:99,100]),s=a.map(()=>({rsi:55,exit:false}));
 a[144]=[144,100,100.3,99.99,100.2,200];assert.ok(p.signal('breakout',a,s,144));
 a[145][2]=10000;assert.ok(p.signal('breakout',a,s,144));a[144][5]=0;assert.ok(!p.signal('breakout',a,s,144));
});
