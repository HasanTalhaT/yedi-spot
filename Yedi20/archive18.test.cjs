'use strict';
const vm=require('node:vm'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),{test}=require('node:test');
test('background scheduler renews at 15min, retries failed feed and stops cleanly',async()=>{
 let now=1e9,tick,count=0,fail=false,success=0,warning='';
 const els={};
 const el=id=>els[id]??={hidden:true,style:{},textContent:'',addEventListener(){}};
 const c={Date:class extends Date{static now(){return now}},window:{addEventListener(){},scrollTo(){}},location:{hash:''},document:{getElementById:el,querySelectorAll:()=>[]},setInterval:fn=>tick=fn,setTimeout,clearTimeout,AbortController,
  Safety18:{failed:()=>false},Bars15:{load:async()=>{count++;if(fail)throw Error('network');return {}}},
  Worker:class{postMessage(){this.onmessage({data:{end:now,pass:false}})}terminate(){}},
  indexedDB:{open(){return {}}}};
 vm.runInNewContext(fs.readFileSync(path.join(__dirname,'archive18.js'),'utf8')+';this.api=Archive18',c);
 c.api.connect(()=>({busy:false,keys:['ETH'],config:{budget:100},rules:async()=>[],warning:x=>warning=x,display:()=>success++,problem:e=>e.message}));
 now+=2000;await tick();assert.equal(success,1);
 now+=899999;await tick();assert.equal(count,1);
 fail=true;now++;await tick();assert.equal(warning,'network');assert.equal(count,2);
 fail=false;now+=299999;await tick();assert.equal(count,2);
 now++;await tick();assert.equal(count,3);assert.equal(success,2);assert.equal(warning,'');
 c.api.pause(true);now+=1800000;await tick();assert.equal(count,3);
 c.api.pause(false);now+=2000;await tick();assert.equal(success,3);
});
