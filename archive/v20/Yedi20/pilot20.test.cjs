const {test}=require('node:test'),assert=require('node:assert/strict'),P=require('./pilot17.js');
test('Dalga requires both abnormal volume and a fresh RSI rebound',()=>{
 const a=Array.from({length:145},(_,j)=>[j*300000,100,100.1,99.9,100,100]);
 const s=a.map(()=>({rsi:40,exit:false}));
 a[139][3]=97;a[139][5]=300;
 a[143]=[143*300000,98,98.3,97.7,98,100];
 a[144]=[144*300000,98,99.1,98,99,100];
 const signal=()=>P.signal('wave',a,s,144);
 assert.equal(signal(),false);s[143].rsi=33;assert.equal(signal(),true);
 a[139][5]=100;assert.equal(signal(),false);
});
test('Akış only at hourly close after recovery',()=>{
 const i=875,a=Array.from({length:i+1},(_,j)=>{const c=j<731?98:102;return [j*300000,c,c+.5,c-.2,c,100]});
 const s=a.map(()=>({rsi:55,exit:false}));
 a[i-12][4]=101.8;a[i-12][3]=100.7;a[i][4]=102.3;
 const signal=()=>P.signal('flow',a,s,i);
 assert.equal(signal(),true);a[i][0]-=300000;assert.equal(signal(),false);
 a[i][0]+=300000;s[i].exit=true;assert.equal(signal(),false);
 s[i].exit=false;a[i][4]=101.9;assert.equal(signal(),false);
});
test('Research profiles cannot enter automatic trading even with ideal training results',()=>{
 const train={closed:40,wins:40,grossProfit:50,grossLoss:0,net:50,ddPct:0,open:0,returnPct:10};
 for(const id of ['wave','flow','channel','other']){
  assert.equal(P.choose([{id,train}]),null);
  assert.ok(P.decision({id,train,test:train,stress:train,lag:train,halves:[train,train]}));
 }
 assert.equal(P.choose([{id:'base',train}]),'base');
});
test('Targets, stops and floors use integer ticks',()=>{
 assert.deepEqual(P.levels('flow',10000n,1n,0),{target:10500n,stop:9780n,floor:9700n});
 assert.deepEqual(P.levels('wave',10000n,1n,0),{target:10165n,stop:9885n,floor:9825n});
 for(const id of ['wave','flow']){
  const r=P.levels(id,10000n,7n,.0015);
  assert.ok(r.target>P.levels(id,10000n,1n,0).target);
  for(const price of Object.values(r))assert.equal(price%7n,0n);
 }
});
