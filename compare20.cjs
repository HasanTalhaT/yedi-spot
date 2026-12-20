const fs=require('fs'),z=require('zlib'),P=require('./Yedi20/pilot17.js'),M=require('./Yedi20/metrics15.js'),B=require('./Yedi20/portfolio.js'),crypto=require('crypto');
const report=[];
for(const dir of ['data15','data20']){
 const manifest=require('./'+dir+'/manifest.json');
 const data=Object.fromEntries(['ETH','SOL','XRP','BNB','DOGE'].map(k=>{
  const name=k+'.json.gz',buf=fs.readFileSync(dir+'/'+name);
  if(crypto.createHash('sha256').update(buf).digest('hex')!==manifest.files[name].sha256)throw Error(name);
  return [k,JSON.parse(z.gunzipSync(buf))];
 }));
 const prep=B.prepare(data),rules=B.filters(require('./symbols15.json').data.list,prep.keys);
 for(const id of Object.keys(P.names)){
  const sig={};
  for(const k of prep.keys)sig[k]=prep.sig[k].map((s,i)=>({...s,entry:P.signal(id,data[k],prep.sig[k],i)}));
  for(const [name,extra] of Object.entries({normal:{},stress:{fee:.003,slip:.0015},delay:{delay:1}})){
   const r=B.run({...prep,sig},{rules,budget:500,slots:2,fee:.0015,slip:.0005,profile:'oco',...extra,levels17:(price,tick,fee)=>{
    const levels=P.levels(id,BigInt(Math.round(price*1e8)),BigInt(Math.round(tick*1e8)),fee);
    return Object.fromEntries(Object.entries(levels).map(([k,v])=>[k,Number(v)/1e8]));
   }});
   const m=M.compute(r);
   if(['wave','flow'].includes(id)||name==='normal')console.log(dir,id,name,m.returnPct.toFixed(2),m.ddPct.toFixed(2),m.closed,m.open,m.fees.toFixed(2));
   report.push({dir,id,name,start:r.equity[0][0],end:r.equity.at(-1)[0]+300000,...m});
  }
 }
}
fs.writeFileSync('compare20.json',JSON.stringify(report,null,2));
