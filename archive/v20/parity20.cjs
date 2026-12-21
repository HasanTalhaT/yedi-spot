'use strict';
const E=require('./Yedi20/engine.js'),assert=require('node:assert/strict');
for(const {k,rows,ref} of require('./reference14.json')){
 const a=E.series(rows),err=[0,0,0];assert.equal(a.length,ref.length);
 a.forEach((x,i)=>{
  const b=ref[i];
  [x.rsi,x.tema,x.mid].forEach((v,j)=>{
   if(v===null||b[j]===null)assert.equal(v,b[j]);
   else err[j]=Math.max(err[j],Math.abs(v-b[j]));
  });
  assert.deepEqual([x.entry,x.exit],b.slice(3),k+' '+i);
 });
 for(let i=200;i<rows.length;i+=37)assert.deepEqual(E.series(rows.slice(0,i+1)).at(-1),a[i]);
 assert(Math.max(...err)<1e-7);
 console.log(k,a.length,a.filter(x=>x.entry).length,a.filter(x=>x.exit).length,err);
}
assert.throws(()=>E.series([[0,1,1,1,1,1],[600000,1,1,1,1,1]]));
const cases=require('./exit_cases14.json');
for(const v of cases)assert.equal(E.reason(v),v.reason,JSON.stringify(v));
console.log('Exit cases passed:',cases.length);
