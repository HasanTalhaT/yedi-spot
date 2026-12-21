'use strict';
const Scalp=(()=>{
 const hold=reason=>({allow:false,reason});
 function decide(history,q,now){
  if(!q||now-q.ts>2500||q.ts>now)return hold('Güncel defter bekleniyor');
  const rows=history.filter(r=>r.ts>=now-12000&&r.ts<=now);
  if(rows.length<5||rows[0].ts>now-8000||rows.some((r,i)=>i&&(r.ts-rows[i-1].ts>3000||r.bookId<=rows[i-1].bookId)))return hold('Kesintisiz 8 sn veri bekleniyor');
  const last=rows.slice(-3);
  if(last.some(r=>!(r.bid>0&&r.ask>r.bid&&r.ask/r.bid<=1.0006))||!(q.ask>q.bid&&q.ask/q.bid<=1.0006))return hold('Makas geniş');
  if(!last.every(r=>r.imbalance>=.2)||!(q.imbalance>=.2))return hold('Alış ağırlığı yetersiz');
  const move=(q.bid+q.ask)/(rows[0].bid+rows[0].ask)-1;
  if(!(move>=.0003&&move<=.0025)||q.bid<last[0].bid)return hold('İvme uygun değil');
  return {allow:true,reason:'Alış baskısı ve ivme uyumlu'};
 }
 // Price thresholds in 1e-8 exchange units. Aim for a 12 bp net margin on the saleable amount.
 function levels(entry,tick,rate){
  if(!(entry>0n&&tick>0n&&Number.isFinite(rate)&&rate>=0&&rate<=.003))throw Error('TRY işlem ücreti doğrulanamadı.');
  const s=100000000n,f=BigInt(Math.ceil(rate*1e8)),den=(s-f)*(s-f)*10000n*tick;
  const target=((entry*s*s*10012n+den-1n)/den)*tick;
  const stop=entry*9965n/10000n/tick*tick,floor=entry*9935n/10000n/tick*tick;
  if(!(target>entry&&entry>stop&&stop>floor&&floor>0n))throw Error('Fiyat adımı uygun değil.');
  return {target,stop,floor};
 }
 function mark(x,book){
  if(!book||!['protected','local14'].includes(x.phase)||!Number.isFinite(x.fee)||!(+x.buyValue>0&&+x.sellQty>0&&+x.qty>=+x.sellQty))return null;
  let left=+x.sellQty,gross=0;
  for(const [price,n] of book.bids){
   if(!(price>0&&n>0))return null;
   const size=Math.min(n,left);gross+=price*size;left-=size;
   if(left<=1e-12)break;
  }
  if(left>1e-12)return null;
  const cost=x.buyValue*x.sellQty/(x.qty*(1-x.fee));
  return {cost,net:gross*(1-x.fee)-cost};
 }
 function settled(x,buys,sells){
  const k=x.symbol.split('_')[0];
  function sum(rows,order,buy,qty){
   let amount=0,value=0,baseFee=0,tryFee=0;
   const ids=new Set();
   for(const r of rows){
    if(r.symbol!==x.symbol||String(r.orderId)!==String(order)||+r.isBuyer!==+buy||r.tradeId==null||ids.has(r.tradeId)||!(+r.qty>0&&+r.quoteQty>0&&Number.isFinite(+r.commission)&&+r.commission>=0))return null;
    ids.add(r.tradeId);
    if(r.commissionAsset==='TRY')tryFee+=+r.commission;
    else if(r.commissionAsset===k)baseFee+=+r.commission;
    else if(+r.commission!==0)return null;
    amount+=+r.qty;value+=+r.quoteQty;
   }
   if(Math.abs(amount-qty)>1e-9||!Number.isFinite(value))return null;
   return {amount,value,baseFee,tryFee};
  }
  const a=sum(buys,x.buyOrder,true,+x.qty),b=sum(sells,x.sellOrder,false,+x.sellQty);
  if(!a||!b||!(a.amount>a.baseFee)||b.amount+b.baseFee>a.amount-a.baseFee+1e-9)return null;
  return b.value-b.tryFee-(a.value+a.tryFee)*(b.amount+b.baseFee)/(a.amount-a.baseFee);
 }
 return {decide,levels,mark,settled};
})();
if(typeof module!=='undefined')module.exports=Scalp;
