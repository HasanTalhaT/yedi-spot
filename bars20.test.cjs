'use strict';
const {test}=require('node:test');
const assert=require('node:assert/strict');
const {validate,load}=require('./Yedi20/bars15.js');
const frame=300000,end=Date.UTC(2026,0,1);
function page(url,options){
 const u=new URL(url);
 assert.equal(u.origin,'https://api.binance.me');
 assert.equal(options.credentials,'omit');
 assert.equal(u.searchParams.get('interval'),'5m');
 const n=+u.searchParams.get('limit');
 const until=+u.searchParams.get('endTime')+1;
 return Array.from({length:n},(_,i)=>{
  const at=until-(n-i)*frame;
  return [at,'10.00','11','8','10','0',at+frame-1];
 });
}
test('OHLC and chronology',()=>{
 const first=[0,1,2,1,2,0];
 assert.equal(validate([first]).length,1);
 for(const r of [[],[first,first],[first,[2*frame,...first.slice(1)]],[[1,1,2,1,2,0]],[[0,2,1,1,2,0]],[[0,1,2,0,2,0]],[[0,1,2,1,2,-1]],[[0,1,2,1,2,NaN]],[[0,1,2,1,2,'3']]])assert.throws(()=>validate(r));
});
test('invalid input and cancellation never request data',async()=>{
 for(const keys of [[],['BTC','BTC'],['XYZ'],['BTC&key=']])await assert.rejects(load(keys));
 for(const opts of [{days:5},{end:end-1},{end:Date.now()+frame}])await assert.rejects(load(['BTC'],opts));
 await assert.rejects(load(['BTC'],{signal:AbortSignal.abort()}),{name:'AbortError'});
});
test('retry and assemble exact closed pages and progress',async()=>{
 let calls=0;
 global.public10=async (url,opts)=>++calls===1?{ok:false,status:503}:{ok:true,json:()=>page(url,opts)};
 const progress=[];
 const {BTC}=await load(['BTC'],{days:7,end,progress:(n,total)=>progress.push([n,total])});
 assert.equal(BTC.length,3016);
 assert.equal(BTC[0][0],end-3016*frame);
 assert.equal(BTC.at(-1)[0],end-frame);
 assert.equal(calls,5);
 assert.deepEqual(progress,[[0,4],[1,4],[2,4],[3,4],[4,4]]);
});
test('stale page, malformed volume and rate-limit fail closed',async()=>{
 for (const fix of [r=>r[0][0]-=frame,r=>r[1][5]=null]){
  global.public10=async(url,opt)=>({ok:true,json:()=>{const r=page(url,opt);fix(r);return r}});
  await assert.rejects(load(['ETH'],{days:90,end}));
 }
 let calls=0;
 global.public10=async()=>{calls++;return {ok:false,status:429}};
 await assert.rejects(load(['BTC'],{days:30,end}),/429/);
 assert.equal(calls,1);
});
test('abort in-flight fetch and disallow overlapping jobs',async()=>{
 const ctl=new AbortController();
 global.public10=async(url,opt)=>new Promise((_,reject)=>{
  opt.signal.addEventListener('abort',()=>reject(Error('abort')));
  ctl.abort();
 });
 const job=load(['SOL'],{end,signal:ctl.signal});
 await assert.rejects(load(['XRP'],{end}),/sürüyor/);
 await assert.rejects(job,{name:'AbortError'});
});
test('incremental update requests three new 5m bars and last close',async()=>{
 let sizes=[];
 global.public10=async(url,opts)=>{const data=page(url,opts);sizes.push(data.length);return {ok:true,json:()=>data}};
 const reuse=await load(['ETH'],{days:7,end});
 sizes=[];
 const next=await load(['ETH'],{days:7,end:end+3*frame,reuse});
 assert.deepEqual(sizes,[4]);
 assert.deepEqual(next.ETH.slice(0,-3),reuse.ETH.slice(3));
 assert.equal(next.ETH.at(-1)[0],end+2*frame);
 const change=structuredClone(reuse);change.ETH.at(-1)[4]=9;
 sizes=[];
 const fresh=await load(['ETH'],{days:7,end:end+3*frame,reuse:change});
 assert.equal(sizes.length,5);assert.deepEqual(fresh,next);
});
