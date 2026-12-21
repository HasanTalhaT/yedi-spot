const pilot=require('./Yedi20/pilot17.js'),fs=require('fs'),z=require('zlib');
const data=Object.fromEntries(['ETH','SOL','XRP','BNB','DOGE'].map(k=>[k,JSON.parse(z.gunzipSync(fs.readFileSync('data15/'+k+'.json.gz')))]));
const results=[];
for(let start=1000;start+8640<=data.ETH.length;start+=8640){
 const slice=Object.fromEntries(Object.entries(data).map(([k,v])=>[k,v.slice(start-1000,start+8640)]));
 const x=pilot.evaluate(slice,require('./symbols15.json').data.list,{budget:500,slots:2,fee:.0015,slip:.0005});
 console.log(new Date(x.end).toISOString().slice(0,10),x.pick,x.pass,x.rows.map(r=>r.test.returnPct.toFixed(2)));
 results.push(x);
}
fs.writeFileSync('results20.json',JSON.stringify(results,null,2))
