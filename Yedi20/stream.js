// Binance TR partial depth snapshots. ts is local receipt time, not exchange time.
window.FastBook = (() => {
  'use strict';
  const keys=['BTC','ETH','SOL','XRP','DOGE','BNB'];
  const channels=new Map(keys.map(k=>[k.toLowerCase()+'try@depth5@100ms',k]));
  const url='wss://stream-cloud.binance.tr/stream?streams='+[...channels.keys()].join('/');
  const state=new Map(keys.map(k=>[k,{samples:[],lastStream:0,busy:false}]));
  const fresh=(ts,limit)=>{const age=Date.now()-ts;return age>=0 && age<=limit};
  let socket, retry, poll, watchdog, failures=0, closed=false;

  function levels(rows,sign){
    if(!Array.isArray(rows)||rows.length!==5)throw Error('Eksik kademe');
    let before;
    return Object.freeze(rows.map(row=>{
      if(!Array.isArray(row)||row.length!==2||!row.every(x=>
        ['string','number'].includes(typeof x)&&Number.isFinite(+x)&&+x>0))
        throw Error('Geçersiz kademe');
      const [price,size]=row.map(Number);
      if(before!==undefined&&(price-before)*sign<=0)throw Error('Sıralama');
      before=price;
      return Object.freeze([price,size]);
    }));
  }
  function receive(k,data,source){
    const ts=Date.now(),s=state.get(k),bookId=data.lastUpdateId;
    if(!s||!Number.isSafeInteger(bookId)||bookId<=0||closed)return;
    // An unchanged sequence cannot refresh the freshness clock.
    if(s.current&&bookId<=s.current.bookId)return;
    const bids=levels(data.bids,-1),asks=levels(data.asks,1);
    const bid=bids[0][0],ask=asks[0][0];
    if(bid>=ask)return;
    const volume=rows=>rows.reduce((sum,row)=>sum+row[1],0);
    const b=volume(bids),a=volume(asks);
    if(!Number.isFinite(a+b))return;
    const sample=Object.freeze({ts,bid,ask,bids,asks,bookId,imbalance:(b-a)/(b+a)});
    if(source==='WebSocket')s.lastStream=ts;
    s.current=sample;s.source=source;
    s.samples=s.samples.filter(x=>fresh(x.ts,30000));
    if(!s.samples.length||ts-s.samples[s.samples.length-1].ts>=500)s.samples.push(sample);
  }
  function latest(k){
    const x=state.get(k)?.current;
    return x&&fresh(x.ts,2500)?x:null;
  }
  function source(k){return latest(k)?state.get(k).source:'Bekleniyor'}
  function history(k){return (state.get(k)?.samples||[]).filter(x=>fresh(x.ts,30000))}

  // 6 symbols x 30 requests/min x weight 5 = 900/min if all feeds fail.
  // Binance TR exchangeInfo advertises 6000/min per IP, shared with other clients.
  async function backup(k){
    const s=state.get(k);
    if(closed||s.busy||fresh(s.lastStream,1750))return;
    s.busy=true;
    const started=Date.now();
    try{
      const r=await public10('https://api.binance.me/api/v3/depth?symbol='+k+'TRY&limit=5',
        {signal:AbortSignal.timeout(1900),credentials:'omit',redirect:'error',cache:'no-store'});
      if(!r.ok)return;
      const d=await r.json();
      if(fresh(started,1900)&&s.lastStream<started)receive(k,d,'REST (yedek)');
    }catch{}finally{s.busy=false}
  }

  function reconnect(){
    if(closed||retry)return;
    retry=setTimeout(()=>{retry=null;connect()},Math.min(30000,1000*2**Math.min(5,failures++))+Math.random()*500);
  }
  function connect(){
    if(closed||socket)return;
    try{
      const ws=new WebSocket(url);
      socket=ws;
      let active=Date.now();
      function drop(){
        if(socket!==ws)return;
        socket=null;clearInterval(watchdog);
        try{ws.close()}catch{}
        reconnect();
      }
      watchdog=setInterval(()=>{if(!fresh(active,10000))drop()},2000);
      ws.onmessage=e=>{
        if(ws!==socket)return;
        try{
          const {stream,data}=JSON.parse(e.data),k=channels.get(stream);
          if(!k)return;
          receive(k,data,'WebSocket');
          if(state.get(k).lastStream>active){active=state.get(k).lastStream;failures=0}
        }catch{}
      };
      ws.onclose=ws.onerror=drop;
    }catch{reconnect()}
  }
  function start(){
    if(poll)return;
    closed=false;connect();
    poll=setInterval(()=>keys.forEach(backup),2000);
  }
  function stop(){
    closed=true;
    clearTimeout(retry);clearInterval(poll);clearInterval(watchdog);
    retry=poll=null;
    const old=socket;socket=null;
    try{old?.close()}catch{}
  }
  window.addEventListener('pagehide',stop);
  window.addEventListener('pageshow',start);
  start();
  return Object.freeze({latest,source,history});
})();
