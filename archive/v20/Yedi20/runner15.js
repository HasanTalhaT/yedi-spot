'use strict';
importScripts('engine.js','bars15.js','protect.js','portfolio.js','metrics15.js');
onmessage=({data:{data,config,list}})=>{
 try{
  const p=Portfolio15.prepare(data),rules=Portfolio15.filters(list,p.keys);
  function model(opts){
   const result=Portfolio15.run(p,{...config,rules,...opts});
   return {result,stats:Metrics15.compute(result)};
  }
  const base=model({}),stress=model({slip:Math.max(.0015,config.slip*2),fee:Math.max(config.fee,.003)}),lag=model({delay:1}),path=model({optimistic:true});
  const hold=p.keys.reduce((s,k)=>s+data[k].at(-1)[4]/data[k][1000][1]*(1-config.fee)*(1-config.slip)/(1+config.slip)/(1+config.fee),0)/p.keys.length;
  postMessage({...base,stress:stress.stats.returnPct,lag:lag.stats.returnPct,path:path.stats.returnPct,hold:100*(hold-1)});
 }catch(e){postMessage({error:e.message})}
};
