'use strict';
const fs=require('fs'),z=require('zlib'),assert=require('node:assert/strict'),P=require('./Yedi20/pilot17.js'),E=require('./Yedi20/engine.js');
let n=0,signals=0;const by={};
for(const k of ['ETH','SOL','XRP','BNB','DOGE','BTC']){
 const a=JSON.parse(z.gunzipSync(fs.readFileSync('data15/'+k+'.json.gz'))),s=E.series(a);
 for(let i=999;i<a.length;i+=521){
  const b=a.slice(i-999,i+1),short=E.series(b);
  for(const id of Object.keys(P.names)){
   const value=P.signal(id,a,s,i);
   assert.equal(value,P.signal(id,b,short,999),k+' '+i+' '+id);
   n++;signals+=+value;
  }
 }
 for(const id of Object.keys(P.names)){
  const f=s.flatMap((_,i)=>i>=1000&&P.signal(id,a,s,i)?[i]:[]);
  for(let j=0;j<Math.min(30,f.length);j++){
   const i=f[Math.floor(j*f.length/Math.min(30,f.length))],cut=a.slice(i-999,i+1);
   assert(P.signal(id,cut,E.series(cut),999),k+' '+i+' '+id);
   by[id]=(by[id]||0)+1;
  }
 }
}
console.log(JSON.stringify({comparisons:n,signals,extraPositiveChecks:by}));
