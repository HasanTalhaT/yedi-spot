'use strict';
// Contract: 499 already CLOSED, consecutive UTC candles, [ms,o,h,l,c,quoteVolume].
// score: regression estimate in percentage points of one trade, NOT a probability.
// Independent of V10 trend gate. No mutable state shared between pairs or calls.
function model11(rows) {
  const target=4;
  const hold=reason=>({allow:false,target,score:0,reason});
  if(!Array.isArray(rows)||rows.length<499)return hold('499 kapalı günlük mum gerekli');
  const r=rows.slice(-499);
  for(let i=0;i<499;i++){
    const row=r[i];
    if(!Array.isArray(row)||row.length<6||!row.slice(0,6).every(Number.isFinite))return hold('Eksik fiyat veya hacim');
    const [t,o,h,l,c,v]=row;
    if(t%86400000!==0||t!==r[0][0]+i*86400000||!(l>0&&l<=Math.min(o,c)&&h>=Math.max(o,c)&&v>=0))
      return hold('Günlük seri kesintili veya hatalı');
  }
  if(!r[498][5])return hold('Son günlük mumda işlem yok');
  const clamp=x=>Math.max(-3,Math.min(3,x));
  function vector(i) {
    const [, ,h,l,c]=r[i];
    let rms=0,turnover=0;
    for(let j=i;j>i-20;j--){
      rms+=Math.log(r[j][4]/r[j-1][4])**2;
      turnover+=r[j-1][5];
    }
    const vol=Math.sqrt(rms/20);
    const inputs=[Math.log(c/r[i-1][4])/.04, Math.log(c/r[i-5][4])/.09,
      Math.log(c/r[i-20][4])/.18,vol/.04-1,
      h>l?(2*c-h-l)/(h-l):0,Math.log((1+r[i][5])/(1+turnover/20))];
    return {x:[1,...inputs.map(clamp)],vol};
  }
  const current=vector(498);
  if(!(current.vol>=.005 && current.vol<=.10))return hold('20 günlük oynaklık aralık dışında');
  // Last feature index 488. Its final label price is the already closed day 498.
  const p=7, a=Array.from({length:p},()=>new Float64Array(p+1));
  for(let i=20;i<=488;i++){
    const x=vector(i).x;
    const entry=r[i+1][1];
    let result=100*(r[i+10][4]/entry-1);
    for(let j=i+1;j<=i+10;j++){
      if(r[j][3]<=entry*.97){result=-3.1;break}
      if(r[j][2]>=entry*1.04){result=target;break}
    }
    for(let b=0;b<p;b++){
      for(let k=0;k<p;k++)a[b][k]+=x[b]*x[k];
      a[b][p]+=x[b]*(result-.60);
    }
  }
  // Positive definite ridge normal equations with unpenalized intercept.
  for(let j=1;j<p;j++)a[j][j]+=100;
  for(let j=0;j<p;j++){
    const pivot=a[j][j];
    if(!(pivot>0))return hold('Model hesaplanamadı');
    for(let k=j;k<=p;k++)a[j][k]/=pivot;
    for(let b=0;b<p;b++)if(b!==j){
      const f=a[b][j];
      for(let k=j;k<=p;k++)a[b][k]-=f*a[j][k];
    }
  }
  const score=current.x.reduce((s,x,i)=>s+x*a[i][p],0);
  if(!Number.isFinite(score))return hold('Model tahmini geçersiz');
  const allow=score>.25;
  return {allow,target,score,reason:allow?'Net tahmin +0,25 puanı aştı':'Net tahmin giriş eşiğini aşmadı'};
}
if(typeof module!=='undefined')module.exports=model11;
