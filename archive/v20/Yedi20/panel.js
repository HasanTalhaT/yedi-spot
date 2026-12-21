const cooldown10=new Map();
async function public10(url,options){
 const host=new URL(url).host;
 if(Date.now()<cooldown10.get(host))throw Error('API bekleme süresi');
 const r=await fetch(url,options);
 if([418,429].includes(r.status)){
  const v=r.headers.get('Retry-After'),until=Number(v)>0?Date.now()+Number(v)*1000:Date.parse(v)||Date.now()+(r.status===418?180000:60000);
  cooldown10.set(host,Math.max(until,cooldown10.get(host)||0));
 }
 return r;
}


// Public spot feeds. No credentials, order access or third-party CORS proxies.
window.Pulse = (() => {
  'use strict';
  function pair(symbol) {
    if (!['BTCTRY','ETHTRY','SOLTRY','XRPTRY','BNBTRY','DOGETRY'].includes(symbol))
      throw Error('Desteklenmeyen işlem çifti');
    return symbol.slice(0,-3) + '-TRY';
  }

  async function get(url) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 4000);
    try {
      const response = await public10(url, {
        signal: controller.signal, cache: 'no-store', credentials: 'omit',
        redirect: 'error', referrerPolicy: 'no-referrer'
      });
      if (!response.ok) throw Error('HTTP ' + response.status);
      return await response.json();
    } catch (e) {
      if (controller.signal.aborted) throw Error('Zaman aşımı');
      if (e instanceof TypeError) throw Error('Bağlantı veya tarayıcı erişim hatası');
      throw e;
    } finally { clearTimeout(timer); }
  }

  async function binance(route, parse) {
    const api = route.startsWith('klines?') ? 'v1' : 'v3';
    return parse(await get('https://api.binance.me/api/' + api + '/' + route));
  }

  function positive(x) {
    if (!['string', 'number'].includes(typeof x) || !Number.isFinite(+x) || +x <= 0)
      throw Error('Geçersiz sayısal veri');
    return +x;
  }

  function fresh(ts) {
    const age = Date.now() - ts;
    return Number.isSafeInteger(ts) && age >= -2000 && age <= 10000;
  }

  function quote(symbolOK, b, a, time, primary=false) {
    if (!symbolOK) throw Error('Spot verisi alınamadı');
    const bid = positive(b), ask = positive(a), ts = positive(time);
    if (ask < bid || (!primary && (ask - bid) / bid > .001)) throw Error('Alış ve satış farkı geçersiz');
    if (!fresh(ts)) throw Error('Eski fiyat veya saat farkı');
    return {bid, ask, ts};
  }

  async function okx(id) {
    const d = await get('https://tr.okx.com/api/v5/market/ticker?instId=' + id);
    const r = d.data?.[0] || {};
    return quote(d.code === '0' && r.instType === 'SPOT' && r.instId === id,
      r.bidPx, r.askPx, r.ts);
  }

  function metric(value, minimum) {
    if (!['string','number'].includes(typeof value) || !String(value).trim() ||
        !Number.isFinite(+value) || +value <= minimum) return null;
    return +value;
  }

  function makeReaders(symbol) {
    const id = pair(symbol);
    return {
      Binance: () => binance('ticker/24hr?symbol=' + symbol,
        d => ({
          ...quote(d.symbol === symbol, d.bidPrice, d.askPrice, d.closeTime,true),
          last:metric(d.lastPrice,0), change:metric(d.priceChangePercent,-100),
          volume:metric(d.quoteVolume,0)
        })),
      async OKX() {
        if (id !== 'BNB-TRY') {
          try { return await okx(id); }
          catch { /* A tight cross-rate is required if the TRY book is unavailable or thin. */ }
        }
        const [base, fx] = await Promise.all([okx(id.replace('-TRY','-USDT')), okx('USDT-TRY')]);
        return {...quote(true,base.bid * fx.bid,base.ask * fx.ask,Math.min(base.ts, fx.ts)), cross:true};
      }
    };
  }

  function symbolOf(coin) {
    if (!['BTC','ETH','SOL','XRP','DOGE','BNB'].includes(coin)) throw Error('Desteklenmeyen varlık');
    return coin+'TRY';
  }
  // Remember the first local observation of each sequence, not its last poll.
  const sequence = new Map();
  function depthAtFive(symbol, data, q) {
    // Binance REST depth supplies an update ID, not an exchange timestamp.
    // Require a nearby book top on both sides and reject crossed snapshots.
    if (!Number.isSafeInteger(data.lastUpdateId) || data.lastUpdateId <= 0)
      throw Error('Geçersiz defter sıra numarası');
    const bookId=data.lastUpdateId, seen=sequence.get(symbol), now=Date.now();
    if (seen) {
      if (bookId<seen.id) throw Error('Defter sıra numarası geriledi');
      if (bookId===seen.id && (now-seen.at>=15000 || now<seen.at))
        throw Error('Defter 15 saniyedir yenilenmedi');
    }
    if (!seen || bookId>seen.id) sequence.set(symbol,{id:bookId,at:now});
    function volume(rows, sign, ref) {
      if (!Array.isArray(rows) || rows.length !== 5) throw Error('Eksik derinlik');
      let total = 0, previous;
      for (const row of rows) {
        if (!Array.isArray(row)) throw Error('Geçersiz kademe');
        const price=positive(row[0]), amount=positive(row[1]);
        if (previous === undefined ? Math.abs(price/ref-1) > .001 : (price-previous)*sign <= 0)
          throw Error('Defter ve fiyat uyumsuz');
        total+=amount;
        previous=price;
      }
      return positive(total);
    }
    const b=volume(data.bids,-1,q.bid), a=volume(data.asks,1,q.ask);
    const spread=+data.asks[0][0]/+data.bids[0][0]-1;
    if (spread<0 || spread>.001) throw Error('Defter makası geçersiz');
    const numbers=rows=>rows.map(([price,qty])=>[+price,+qty]);
    return {imbalance:(b-a)/positive(a+b), bookId, bids:numbers(data.bids), asks:numbers(data.asks)};
  }

  async function sample(coin='BTC') {
    const symbol=symbolOf(coin), readers=makeReaders(symbol);
    const start=performance.now();
    const [primary,book,peer]=await Promise.allSettled([
      readers.Binance(), binance('depth?symbol='+symbol+'&limit=5', d=>d), readers.OKX()
    ]);
    const ms=Math.round(performance.now()-start);
    if (primary.status==='rejected') throw Error('Binance TR • '+primary.reason.message);
    const q=primary.value;
    if (!fresh(q.ts)) throw Error('Binance TR fiyatı güncel değil');
    const issues=[];
    if ((q.ask-q.bid)/q.bid>.001) issues.push('Makas %0,10 üzerinde');
    if ([q.last,q.change,q.volume].includes(null)) issues.push('24 saatlik veriler eksik');
    let depth={bids:null,asks:null,bookId:null,imbalance:null};
    try {
      if (book.status==='rejected') throw Error('Derinlik alınamadı');
      depth=depthAtFive(symbol,book.value,q);
    } catch(e) { issues.push(e.message); }
    let source='Binance TR', peerBid=null, peerAsk=null;
    if (peer.status==='rejected' || !fresh(peer.value.ts)) {
      issues.push('OKX TR doğrulaması yok');
    } else {
      const p=peer.value;
      peerBid=p.bid;
      peerAsk=p.ask;
      source+=p.cross?' + OKX TR (çapraz)':' + OKX TR';
      if (['bid','ask'].some(k=>Math.max(q[k],p[k])/Math.min(q[k],p[k])-1>.003))
        issues.push('Borsalar arası fark %0,30 üzerinde');
    }
    return {...q,...depth,ms,peerBid,peerAsk,source,verified:!issues.length,reason:issues.join(' · ')};
  }

  async function bars(coin='BTC') {
    return binance('klines?symbol='+symbolOf(coin)+'&interval=1m&limit=500', rows=>{
      if (!Array.isArray(rows) || rows.length!==500) throw Error('Dakikalık mumlar eksik');
      const minute=Math.floor(Date.now()/60000)*60000;
      const closed=rows.filter(r=>Array.isArray(r) && r[0]<minute).slice(-499);
      if (closed.length!==499) throw Error('Kapanmış mumlar eksik');
      return closed.map((r,i)=>{
        const t=minute-(499-i)*60000;
        if (r[0]!==t || r[6]!==t+59999) throw Error('Kesintili veya eski mumlar');
        const [o,h,l,c]=r.slice(1,5).map(positive);
        if (l>Math.min(o,c) || h<Math.max(o,c)) throw Error('Geçersiz mum');
        const v=r[7];
        if (!['number','string'].includes(typeof v) || String(v).trim()==='' || !Number.isFinite(+v) || +v<0)
          throw Error('Geçersiz TRY hacmi');
        if(!Number.isFinite(+r[5])|| +r[5]<0)throw Error("Hacim eksik");return [t,o,h,l,c,+v,+r[5]];
      });
    });
  }
  return Object.freeze({sample,bars});
})();

// One-minute TRY spot. Only the 240 closed candles ending at i are read.
const Model6 = (() => {
  const maxBars = 180;
  const decision = (enter, reason) => ({enter, reason, stop: .015, target: .03, maxBars});
  function signal(rows,i) {
    if (!Number.isInteger(i) || i < 239 || !rows[i] || rows[i][0]-rows[i-239][0] !== 239*60000)
      return decision(false, 'Kesintisiz 240 dakika gerekli');
    const p = rows[i][4];
    if (!(rows[i][5] >= 10000 && p > rows[i][1]))
      return decision(false, 'Hacimli pozitif kapanış bekleniyor');
    let floor = Infinity, ceiling = 0;
    for (let j=i-5;j<i;j++) {
      floor = Math.min(floor, rows[j][3]);
      ceiling = Math.max(ceiling, rows[j][2]);
    }
    if (!(p > ceiling)) return decision(false, 'Son beş dakikanın zirvesi aşılmadı');
    if (!(floor >= rows[i-239][4]*1.04 && floor <= rows[i-30][4]*.985)) return decision(false, 'Yükselen piyasada geri çekilme bekleniyor');
    if (p > floor*1.02) return decision(false, 'Dipten uzaklaşıldı');
    let turnover = 0, active = 0;
    for (let j=i-239;j<=i;j++) {
      const bar=rows[j];
      if (bar[0] !== rows[i][0] - (i-j)*60000 || !(bar[4] > 0 && bar[5] >= 0))
        return decision(false,'Dakikalık veri eksik');
      if (j < i-59) continue;
      if (bar[5]>0) active++;
      turnover += bar[5];
    }
    if (active < 54 || turnover < 1000000) return decision(false,'Saatlik likidite yetersiz');
    return decision(true,'Güçlü yükselişte beş dakikalık zirve aşıldı');
  }
  return {signal,maxBars};
})();

// Signal only at a complete UTC close. No access to the next bar.
const Trend7=(()=>{
 const day=86400000;
 function point(rows,i=rows.length-1,n=100,band=.03){
  if(i<n-1||i>=rows.length)return null;
  let sum=0;
  for(let j=i-n+1;j<=i;j++){
    if(rows[j][0]!==rows[i][0]-(i-j)*day||!(rows[j][4]>0&&Number.isFinite(rows[j][4])))return null;
    sum+=rows[j][4];
  }
  const mean=sum/n,upper=mean*(1+band),lower=mean*(1-band),close=rows[i][4];
  return {mean,upper,lower,close,delta:100*(close/mean-1),event:close>upper?1:close<lower?-1:0,time:rows[i][0]+day};
 }
 function latest(rows){
  const last=point(rows);
  if(!last)return null;
  for(let i=rows.length-1;i>=99;i--){
    const x=point(rows,i);
    if(!x)return null;
    if(x.event)return {...last,side:x.event,sinceSignal:x.time};
  }
  return {...last,side:0,sinceSignal:null};
 }
 return {point,latest,day};
})();

const $=id=>document.getElementById(id),set=(id,t)=>$(id).textContent=t;
const coins=['BTC','ETH','SOL','XRP','BNB','DOGE'],colors=['#ed8f0c','#7058df','#009c85','#0c79dc','#b48b00','#db4983'],icons=['₿','Ξ','≋','X','◈','Ð'];
const data={},cacheVersion=6;
const fmt=(x,n=2)=>Number.isFinite(x)?x.toLocaleString('tr-TR',{minimumFractionDigits:n,maximumFractionDigits:n}):'—',px=x=>fmt(x,x<10?4:x<100?3:2),pct=x=>Number.isFinite(x)?(x>0?'+':'')+fmt(x,3)+'%':'—';
const clock=t=>new Date(t).toLocaleTimeString('tr-TR',{timeZone:'Europe/Istanbul'}),iso=t=>new Date(t).toISOString(),color=x=>x>0?'up':x<0?'down':'muted';
let selected='BTC',tf=0,page=0,loading=false,runId=0,report=[],lastGraph='';
const valid=s=>s.q&&Date.now()-s.q.ts<10000&&Date.now()-s.q.ts>=-2000,spread=q=>100*(q.ask/q.bid-1),ratio=q=>q.imbalance==null?null:(1+q.imbalance)*50;
function spark(k){
 const s=data[k],a=s.rows?.slice(-59).map(x=>x[4])||[];
 if(!a.length||!current(s))return '';
 if(valid(s)&&s.q.last)a.push(s.q.last);
 const lo=Math.min(...a),range=Math.max(...a)-lo||1;
 const d=a.map((v,i)=>(i?'L':'M')+i*2+' '+(30-27*(v-lo)/range).toFixed(2)).join('');
 return '<svg viewBox="0 0 120 34" preserveAspectRatio="none"><defs><linearGradient id="g'+k+'" x2="0" y2="1"><stop stop-color="var(--accent)" stop-opacity=".3"/><stop offset="1" stop-color="var(--accent)" stop-opacity="0"/></linearGradient></defs><path d="'+d+'L118 34H0Z" fill="url(#g'+k+')"/><path pathLength="1" class="'+(s.drawn?'':'trace')+'" d="'+d+'" stroke="var(--accent)" fill="none" stroke-width="1.6"/></svg>';
}
coins.forEach((k,i)=>{
 data[k]={rows:[],error:'Bağlanıyor'};
 const b=document.createElement('button');b.className='ticker';b.style.setProperty('--accent',colors[i]);b.id='c'+k;
 b.innerHTML='<strong><span class="coin">'+icons[i]+'</span>'+k+'</strong><div id="spark'+k+'"></div><b id="p'+k+'">—</b><span id="move'+k+'">—</span><small id="signal'+k+'">—</small>';
 b.onclick=()=>{choose(k)};
 $('coins').append(b);
});
Array.from($('tf').children).forEach((b,i)=>b.onclick=()=>{tf=[0,1,5,15,1440][i];Array.from($('tf').children).forEach(x=>x.classList.toggle('active',x===b));draw()});
function chart(src){
 if(tf===0)return chart12();
 const daily=tf===1440;
 const s=daily?{rows:src.daily||[],error:src.dayError}:src;
 set('timeLabel',daily?'Günlük kapanışlar · UTC':'Son kapanan mumlar · TSİ');
 $('legend7').innerHTML=daily?'<span class="gold">━ SMA 100</span> · <span class="up">+%3</span> / <span class="down">−%3</span>':'<span class="gold">━ SMA 9</span> · <span style="color:#ad92ff">━ SMA 30</span>';
 const ready=daily?dayValid(src):current(src);
 const key=selected+'-'+tf+'-'+s.rows.at(-1)?.[0]+'-'+ready;
 if(key===lastGraph)return;lastGraph=key;
 if(!ready){set('chart',s.error||'Mumlar bekleniyor');return}
 const all=[];
 for(const row of s.rows){
  if(row[0]%(tf*60000)===0)all.push([...row]);
  else if(all.length){const x=all.at(-1);x[2]=Math.max(x[2],row[2]);x[3]=Math.min(x[3],row[3]);x[4]=row[4];x[5]+=row[5]}
 }
 if(!daily&&all.at(-1)[0]+tf*60000>s.rows.at(-1)[0]+60000)all.pop();
 const bars=all.slice(-72),n=bars.length,w=718/n,bands=daily?bars.map((_,i)=>Trend7.point(all,all.length-n+i)):[],lo=Math.min(...bars.map(x=>x[3]),...bands.map(x=>x.lower)),hi=Math.max(...bars.map(x=>x[2]),...bands.map(x=>x.upper)),maxV=Math.max(1,...bars.map(x=>x[5]));
 const y=p=>14+218*(hi-p)/(hi-lo||1);
 let html='<svg viewBox="0 0 842 317" role="img" aria-label="Fiyat ve hacim mumları"><defs><clipPath id="bounds"><rect x="0" y="10" width="720" height="226"/></clipPath></defs>';
 for(let i=0;i<5;i++){
  const price=hi-(hi-lo)*i/4;
  html+='<path d="M0 '+y(price)+'H720" stroke="#e1e6ee" stroke-dasharray="4 4"/><text fill="#677380" x="841" y="'+(y(price)+4)+'" text-anchor="end" font-size="13">'+px(price)+'</text>';
 }
 bars.forEach(([t,o,h,l,c,v],i)=>{
  const col=c>=o?'#009a79':'#e0465a',x=(i+.5)*w;
  html+='<g fill="'+col+'"><title>'+(daily?iso(t).slice(0,10):clock(t))+' · A '+px(o)+' · Y '+px(h)+' · D '+px(l)+' · K '+px(c)+' · '+fmt(v,0)+' TRY</title><path d="M'+x+' '+y(h)+'V'+y(l)+'" stroke="'+col+'" stroke-width="1.3"/><rect x="'+(x-w*.32)+'" y="'+Math.min(y(c),y(o))+'" width="'+w*.64+'" height="'+Math.max(1,Math.abs(y(c)-y(o)))+'" rx="1"/><rect opacity=".46" x="'+(x-w*.32)+'" y="'+(285-v*40/maxV)+'" height="'+v*40/maxV+'" width="'+w*.64+'"/></g>';
 });
 for(const period of daily?[100]:[9,30]){
  const points=[];
  bars.forEach((r,i)=>{let j=all.length-n+i+1;if(j<period)return;const ma=all.slice(j-period,j).reduce((s,x)=>s+x[4],0)/period;
  points.push(((i+.5)*w)+','+y(ma))});
  html+='<polyline clip-path="url(#bounds)" points="'+points.join(' ')+'" fill="none" stroke="'+(period!==30?'#e39a13':'#795fc8')+'" stroke-width="1.6"/>';
 }
 if(daily)for(const field of ['upper','lower'])html+='<polyline stroke-dasharray="5 4" fill="none" stroke="'+(field==='upper'?'#00997e':'#e14960')+'" points="'+bands.map((r,j)=>((j+.5)*w)+','+y(r[field])).join(' ')+'"/>';
 for(let i=0;i<6;i++)html+='<text fill="#677380" x="'+i*136+'" y="310" font-size="13">'+(daily?iso(bars[Math.round(i*(n-1)/5)][0]).slice(5,10):clock(bars[Math.round(i*(n-1)/5)][0]).slice(0,5))+'</text>';
 $('chart').innerHTML=html+'</svg>';
}
function status(s){return !valid(s)?s.error||'Fiyat eski':!current(s)?'Mum yenileniyor':s.reason||'Doğrulandı'}
function draw(){
 let count=0;
 for(const k of coins){
  const s=data[k],ok=valid(s),b=$('c'+k);
  if(ok&&current(s)&&!s.reason)count++;
  b.classList.toggle('active',selected===k);
  const value=ok?px(s.q.last):'—',p=$('p'+k);
  if(p.textContent!==value){p.classList.toggle('downTick',ok&&s.q.last<s.shown);s.shown=s.q?.last;p.classList.remove('flash');void p.offsetWidth;p.classList.add('flash');p.textContent=value}
  const move=ok?s.q.change:null;
  set('move'+k,move==null?'—':(move>0?'+':'')+fmt(move)+'%');$('move'+k).className=color(move);
  const key=s.rows.at(-1)?.[0]+'-'+value+current(s);
  if(s.drawn!==key){$('spark'+k).innerHTML=spark(k);if(s.rows.length)s.drawn=key}
 }
 $('health').className='pill'+(count?'':' offline');$('health').innerHTML='<i class="dot"></i>'+count+'/6 doğrulandı';
 const s=data[selected],q=valid(s)?s.q:null;
 set('clock','TSİ '+clock(Date.now())+' · Piyasa sinyali');
 depth(s,q);
 tape();
 set('alertK',selected+'/TRY');
 set('pair',selected+' / TRY');set('price',q?px(q.last)+' ₺':'—');set('change',q?'Kotasyon '+clock(q.ts):'Veri bekleniyor');chart(s);dailyPanel();
 const r=q?ratio(q):null;
 set('bid','Alış '+(q?px(q.bid):'—'));set('ask','Satış '+(q?px(q.ask):'—'));
 $('bar').parentElement.style.opacity=r==null?.12:1;$('bar').style.width=(r??50)+'%';
 set('bidRatio',r==null?'—':'Alış %'+fmt(r,1));set('askRatio',r==null?'—':'Satış %'+fmt(100-r,1));
 set('spread',q?'%'+fmt(spread(q),3):'—');set('delay',q?q.ms+' ms':'—');
 set('vol',current(s)&&s.f?fmt(s.f.v)+'×':'—');set('atr',current(s)&&s.f?'%'+fmt(100*s.f.range,3):'—');
 set('source',q?.source||'Fiyat doğrulaması bekleniyor');

 set('decision',!q||!current(s)||s.reason?status(s):filter(s)||'Takip koşulları sağlandı');
 $('radar').innerHTML=coins.map(k=>{
 const x=data[k],a=valid(x)?x.q:null,r=a?ratio(a):null,f=current(x)?x.f:null;
 const what=!a||x.reason||!f?status(x):filter(x)||'Koşullar uygun';
 return '<tr data-k="'+k+'"><td>'+k+'/TRY</td><td>'+fmt(a?.volume,0)+'</td><td>'+(a?'%'+fmt(spread(a),4):'—')+'</td><td>'+(r==null?'—':'%'+fmt(r,1))+'</td><td>'+fmt(f?.rsi,1)+'</td><td class="'+color(f?.vw)+'">'+pct(f?.vw)+'</td><td>'+(f&&f.v!=null?fmt(f.v)+'×':'—')+'</td><td class="'+(what==='Koşullar uygun'?'up':'muted')+'">'+what+'</td></tr>'
 }).join('');
}
const current=s=>s.rows.at(-1)?.[0]===Math.floor(Date.now()/60000)*60000-60000;
const value=levels=>levels?.reduce((n,[p,q])=>n+p*q,0);
const delta=q=>q.peerBid&&q.peerAsk?100*Math.max(Math.abs(q.bid/q.peerBid-1),Math.abs(q.ask/q.peerAsk-1)):null;
const defaults={maxSpread:.06,maxLag:2500,minRatio:55,minDepth:10000,maxGap:.25,minVol:1.2};
let config={...defaults},alarms=[],timer=0;
function save(){
 try{localStorage.setItem('yedi-live6',JSON.stringify({config,alarms}));return true}catch{return false}
}
function fillInputs(){for(const key in config)$(key).value=config[key]}
try{
 const saved=JSON.parse(localStorage.getItem('yedi-live6'));
 if(saved){
 for(const key in defaults){$(key).value=saved.config[key];if($(key).checkValidity()&&Number.isFinite(saved.config[key]))config[key]=saved.config[key]}
 alarms=saved.alarms.filter(x=>coins.includes(x.k)&&['up','down'].includes(x.direction)&&Number.isFinite(x.level)&&x.level>0);
 }
}catch{}
fillInputs();
function notice(msg){
 $('toast').hidden=false;set('toast',msg);clearTimeout(timer);timer=setTimeout(()=>$('toast').hidden=true,9000);
}
function apply(obj){
 config=obj;fillInputs();set('saved',save()?'Eşikler bu tarayıcıya kaydedildi.':'Tarayıcı kalıcı kayda izin vermedi. Eşikler bu sekmede geçerli.');
 for(const x of Object.values(data))x.streak=0;
 draw();
}
$('prefs').onsubmit=e=>{e.preventDefault();apply(Object.fromEntries(Object.keys(defaults).map(key=>[key,$(key).valueAsNumber])))};
$('reset').onclick=()=>apply({...defaults});
function listAlerts(){
 $('alerts').innerHTML=alarms.map((x,i)=>'<div class="line"><b>'+x.k+'/TRY</b><span>'+(x.direction==='up'?'↑':'↓')+' '+fmt(x.level,5)+' ₺</span><span>'+(x.fired?'Tetiklendi '+clock(x.fired):'İzleniyor')+'</span><button data-index="'+i+'">Sil</button></div>').join('');
}
$('alerts').onclick=e=>{if(e.target.dataset.index!=null){alarms.splice(+e.target.dataset.index,1);save();listAlerts()}};
$('alertForm').onsubmit=e=>{
 e.preventDefault();
 const level=$('level').valueAsNumber,direction=$('direction').value,s=data[selected];
 if(!valid(s)||!s.q.verified)return notice('Yeni uyarı için doğrulanmış fiyat bekleyin.');
 if(direction==='up'?level<=s.q.last:level>=s.q.last)return notice('Eşik güncel fiyatın '+(direction==='up'?'üzerinde':'altında')+' olmalı.');
 alarms.push({k:selected,level,direction});$('level').value='';notice(save()?'Uyarı kaydedildi.':'Uyarı bu sekmede etkin.');listAlerts()
};
function checkAlerts(k,q){
 if(!q?.verified)return;
 for(const x of alarms)if(x.k===k&&!x.fired&&(x.direction==='up'?q.last>=x.level:q.last<=x.level)){
 x.fired=Date.now();notice(k+'/TRY · '+px(q.last)+' ₺ · Fiyat eşiği geçildi');save();listAlerts()
 }
}
listAlerts();
function filter(s){
 const q=s.q,c=config;
 if(q.ms>c.maxLag)return 'Yanıt gecikti';
 if(spread(q)>c.maxSpread)return 'Makas geniş';
 if(delta(q)==null||delta(q)>c.maxGap)return 'Borsa farkı yüksek';
 if(Math.min(value(q.bids),value(q.asks))<c.minDepth)return 'Derinlik düşük';
 if(s.f?.v==null||s.f.v<c.minVol)return 'Hacim düşük';
 if(s.streak<2||ratio(q)<c.minRatio)return 'Alış teyidi bekleniyor';
 return '';
}
function choose(k){selected=k;window.dispatchEvent(new Event('pair11'));$('level').value='';draw();loadTape()}
$('radar').onclick=e=>{const tr=e.target.closest('tr');if(tr){choose(tr.dataset.k);$('coins').scrollIntoView({behavior:'smooth'})}};
function metric(id,pairs){$(id).innerHTML=pairs.map(([key,v])=>'<div><small>'+key+'</small><b>'+v+'</b></div>').join('')}
function table(headers,body){return '<table><thead><tr>'+headers.map(x=>'<th>'+x+'</th>').join('')+'</tr></thead><tbody>'+body+'</tbody></table>'}
function depth(s,q){
 set('depthTitle',selected+' / TRY');set('bookTime',q?.bookId?'Defter #'+q.bookId+' · '+clock(q.ts):'Derinlik bekleniyor');
 metric('liquidity',[['Alış toplamı ₺',fmt(value(q?.bids),0)],['Satış toplamı ₺',fmt(value(q?.asks),0)],['En büyük fiyat farkı',q&&delta(q)!=null?'%'+fmt(delta(q),4):'—']]);
 const max=Math.max(...[...(q?.bids||[]),...(q?.asks||[])].map(x=>x[0]*x[1]),1);
 for(const key of ['bids','asks']){
 let total=0;
 $(key).innerHTML=table(['Fiyat ₺','Miktar','Birikimli ₺'],(q?.[key]||[]).map(([p,n])=>{
 total+=p*n;
 const w=(100*p*n/max).toFixed(2),col=key==='bids'?'#009a7925':'#e0465a25';
 return '<tr style="background:linear-gradient(90deg,'+col+' '+w+'%,transparent '+w+'%)"><td>'+px(p)+'</td><td>'+fmt(n,6)+'</td><td>'+fmt(total)+'</td></tr>';
 }).join(''));
 }
 set('peerName',q?.source||'—');
 $('compare').innerHTML=table(['Kaynak','Alış ₺','Satış ₺'],[['Binance TR',q?.bid,q?.ask],[q?.source?.includes('çapraz')?'OKX TR · USDT çapraz':'OKX TR',q?.peerBid,q?.peerAsk]].map(([name,b,a])=>'<tr><td>'+name+'</td><td>'+px(b)+'</td><td>'+px(a)+'</td></tr>').join(''));
}
let tapeBusy=false;
async function loadTape(){
 if(tapeBusy)return;
 tapeBusy=true;
 const k=selected,s=data[k];
 try{
 const response=await public10('https://api.binance.me/api/v3/aggTrades?symbol='+k+'TRY&limit=100',{cache:'no-store',credentials:'omit',signal:AbortSignal.timeout(4500),redirect:'error'});
 if(!response.ok)throw Error();
 const list=await response.json();
 if(!Array.isArray(list)||!list.length||!list.every((x,i)=>Number.isSafeInteger(x.T)&&x.T>0&&x.T<=Date.now()+2000&&typeof x.m==='boolean'&&+x.p>0&&+x.q>0&&Number.isFinite(x.p*x.q)&&(!i||x.a>list[i-1].a)))throw Error();
 s.tape=list.reverse();s.tapeAt=Date.now();s.tapeError=false;
 }catch{s.tape=[];s.tapeError=true}
 finally{tapeBusy=false;{tape();if(k!==selected)loadTape()}}
}
function tape(){
 const s=data[selected],rows=Date.now()-s.tapeAt<12000?s.tape:[];
 set('tapeTitle',selected+'/TRY · Son '+(rows.length||'—')+' işlem');
 $('export').disabled=!rows.length;
 if(!rows.length){set('flows','');set('tape',s.tapeError?'İşlem akışına erişilemiyor.':'Akış bekleniyor…');return}
 const buy=rows.reduce((n,x)=>n+(x.m?0:x.p*x.q),0),total=rows.reduce((n,x)=>n+x.p*x.q,0);
 metric('flows',[['Alıcı başlattı ₺',fmt(buy,0)],['Satıcı başlattı ₺',fmt(total-buy,0)],['Son işlem',clock(rows[0].T)+' · '+Math.max(0,Math.floor((Date.now()-rows[0].T)/1000))+' sn önce']]);
 $('tape').innerHTML=table(['Saat','Başlatan','Fiyat ₺','Miktar','Tutar ₺'],rows.map(x=>'<tr><td>'+clock(x.T)+'</td><td class="'+(x.m?'down':'up')+'">'+(x.m?'Satıcı':'Alıcı')+'</td><td>'+px(+x.p)+'</td><td>'+fmt(+x.q,6)+'</td><td>'+fmt(x.p*x.q)+'</td></tr>').join(''));
}
$('export').onclick=()=>{
 const s=data[selected];if(Date.now()-s.tapeAt>=12000)return;
 const rows=['UTC,coin,side,priceTRY,qty,amountTRY',...s.tape.map(x=>[iso(x.T),selected,x.m?'sell':'buy',+x.p,+x.q,x.p*x.q].join(','))];
 const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([rows.join('\r\n')],{type:'text/csv'}));a.download=selected+'TRY.csv';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
};
function indicators(rows){
 const last=rows.at(-1),p=last[4];let rise=0,fall=0,tr=0,turn=0,qty=0,avg=0;
 for(let j=0;j<60;j++){
 const x=rows.at(-1-j),prev=rows.at(-2-j)[4];
 if(j<14){rise+=Math.max(0,x[4]-prev);fall+=Math.max(0,prev-x[4]);tr+=Math.max(x[2],prev)-Math.min(x[3],prev)}
 if(j>0&&j<=20)avg+=x[5]/20;
 turn+=x[5];qty+=x[6];
 }
 return {v:avg?last[5]/avg:null,range:tr/14/p,rsi:rise+fall?100*rise/(rise+fall):null,vw:qty&&turn?100*(p*qty/turn-1):null};
}
function shadow(k,s){
 const q=s.q;
 if(!valid(s)||!current(s)||s.reason)return;
 const now=Date.now(),a=s.hiddenPos;
 if(s.day!==Math.floor(now/86400000)){s.day=Math.floor(now/86400000);s.losses=0}
 if(a){
 if(now-a.last>18000)a.gap=true;
 a.last=now;
 if(q.bid<=a.stop||q.bid>=a.target||now>=a.until){
 if(!a.gap){
 const ret=q.bid/a.entry*.9982**2-1;if(ret<=0)s.losses++;
 try{const key='yedi6-research-'+k,log=JSON.parse(localStorage.getItem(key)||'[]');log.push([now,ret]);localStorage.setItem(key,JSON.stringify(log.slice(-100)))}catch{}
 }
 s.hiddenPos=null;
 }
 return;
 }
 const bar=s.rows.at(-1)[0];
 if(s.losses>=2||now-bar>90000||s.observed===bar||filter(s))return;
 const m=Model6.signal(s.rows,s.rows.length-1);
 if(!m.enter||Math.abs(q.ask/s.rows.at(-1)[4]-1)>.0015)return;
 s.observed=bar;s.hiddenPos={entry:q.ask,stop:q.ask*(1-m.stop),target:q.ask*(1+m.target),last:now,until:now+60000*m.maxBars};
}
async function poll(){
 if(loading)return;
 loading=true;
 try{
 await Promise.all(coins.map(async k=>{
 const s=data[k];
 const [rc,qc]=await Promise.allSettled([current(s)?s.rows:Pulse.bars(k),Pulse.sample(k)]);
 if(rc.status==='fulfilled'){s.rows=rc.value;s.f=indicators(s.rows)}
 else{s.rows=[];s.f=null}
 const q=s.q=qc.status==='fulfilled'?qc.value:null;
 s.error=q?'':qc.reason.message;
 s.reason=q?.reason||(!current(s)?'Mum bekleniyor':'');
 s.streak=valid(s)&&q.verified&&ratio(q)>=config.minRatio?(Date.now()-s.seen<13000&&q.bookId>s.lastBook?s.streak+1:1):0;
 s.seen=Date.now();s.lastBook=q?.bookId;
 if(valid(s))checkAlerts(k,q);
 const nowOK=valid(s)&&current(s)&&!s.reason&&!filter(s);
 if($('more').open&&nowOK&&!s.qualifies&&Date.now()-(s.noticed||0)>300000){
   s.noticed=Date.now();notice(k+'/TRY · Tarama eşikleri sağlandı');
 }
 s.qualifies=nowOK;
 shadow(k,s);
 }));
 }finally{loading=false;draw()}
}


const day7=86400000;
const dayOpen=()=>Math.floor(Date.now()/day7)*day7;
const dayValid=s=>s.daily?.at(-1)?.[0]===dayOpen()-day7;
function dailyPanel(){
 const s=data[selected],p=dayValid(s)?s.trend:null;
 set('dailyTitle',selected+'/TRY · Günlük trend');
 set('dStamp',p?'Son kapanış '+new Date(p.time-1).toISOString().slice(0,10)+' UTC':'Günlük veri bekleniyor');
 for(const [key,val] of Object.entries({dMean:p?.mean,dTop:p?.upper,dLow:p?.lower,dClose:p?.close}))set(key,px(val));
 set('dState',!p?'—':p.side===1?'Yukarı yön':p.side===-1?'Trend dışında':'Kararsız');
 $('dState').className=!p||!p.side?'muted':p.side===1?'up':'gold';
 set('dDistance',p?pct(p.delta):'—');
 const msg=!p?s.dayError||'Binance TR günlük mumları alınıyor…':p.event===1?'Kapanış üst bandın üzerinde.':p.event===-1?'Kapanış alt bandın altında.':'Kapanış bant içinde. Son yön korunuyor.';
 set('dMessage',msg);
 $('trendRows').innerHTML=coins.map(k=>{
 const a=data[k],x=dayValid(a)?a.trend:null;
 return '<tr data-k="'+k+'"><td>'+k+'/TRY</td><td>'+px(x?.close)+'</td><td>'+px(x?.mean)+'</td><td class="'+color(x?.delta)+'">'+pct(x?.delta)+'</td><td>'+px(x?.upper)+'</td><td>'+px(x?.lower)+'</td><td class="'+(x?.side>0?'up':'muted')+'">'+(!x?'—':x.side===1?'Yukarı':x.side===-1?'Dışarıda':'Kararsız')+'</td></tr>'
 }).join('');
}
async function loadDaily(k){
 const s=data[k];if(s.dailyBusy||dayValid(s))return;
 s.dailyBusy=true;
 try{
 const url='https://api.binance.me/api/v1/klines?symbol='+k+'TRY&interval=1d&limit=500';
 const res=await public10(url,{cache:'no-store',redirect:'error',credentials:'omit',signal:AbortSignal.timeout(9000)});
 if(!res.ok)throw Error();
 const rows=await res.json(),today=dayOpen();
 const days=rows.filter(r=>r[0]<today).slice(-499).map((r,i)=>{
 const t=today-(499-i)*day7;
 const [o,h,l,c,v]=[r[1],r[2],r[3],r[4],r[7]].map(Number);
 if(t!==r[0]||r[6]!==t+day7-1||![o,h,l,c,v].every(Number.isFinite)||!(v>=0&&l>0&&l<=Math.min(o,c)&&h>=Math.max(o,c)))throw Error();
 return [t,o,h,l,c,v];
 });
 if(days.length!==499)throw Error();
 const p=Trend7.latest(days);
 if(!p)throw Error();
 if(s.trend&&p.side!==s.trend.side&&p.side)notice(k+'/TRY · Günlük trend değişti');
 s.daily=days;s.trend=p;s.dayError='';
 }catch{s.dayError='Günlük API verisi eksik veya güncel değil.'}
 finally{s.dailyBusy=false;draw()}
}
function refreshDays(){for(const k of coins)loadDaily(k)}
$('trendRows').onclick=e=>{const tr=e.target.closest('tr');if(tr){choose(tr.dataset.k);$('coins').scrollIntoView({behavior:'smooth'})}};
refreshDays();setInterval(refreshDays,60000);

draw();poll();loadTape();setInterval(poll,5000);setInterval(loadTape,5000);setInterval(draw,2000);function chart12(){
 lastGraph='';
 set('timeLabel','Son 30 saniye · TSİ');
 $('legend7').innerHTML='<span class="up">━ Alış</span> · <span class="down">━ Satış</span>';
 const b=window.FastBook?.latest(selected),now=Date.now();
 set('price',b?px(b.ask)+' ₺':'—');
 set('change',b?'Satış · Makas %'+fmt(100*(b.ask/b.bid-1),3):'Yeni fiyat bekleniyor');
 if(!b){set('chart','Güncel emir defteri bekleniyor');return}
 const a=[...FastBook.history(selected)];
 if(a.at(-1)?.ts!==b.ts)a.push(b);
 const lo=Math.min(...a.map(q=>q.bid)),hi=Math.max(...a.map(q=>q.ask));
 const y=v=>245-(v-lo)/(hi-lo||1)*210,x=t=>710-690*(now-t)/30000;
 let html='<svg viewBox="0 0 842 317" role="img" aria-label="Son otuz saniyede en iyi alış ve satış fiyatları">';
 for(let i=0;i<=4;i++){
  const n=lo+(hi-lo)*i/4;
  html+='<path d="M20 '+y(n)+'H714" stroke="#e4eaf3" stroke-dasharray="4 4"/><text x="722" y="'+(y(n)+5)+'" fill="#5d697b" font-size="15">'+px(n)+'</text>';
 }
 for(const [key,color] of [['ask','#e45575'],['bid','#00a679']]){
  let prev,d='';
  for(const q of a){
   const t=x(q.ts);
   d+=prev&&q.ts-prev.ts<=2500?'H'+t+'V'+y(q[key]):'M'+t+' '+y(q[key]);
   prev=q;
  }
  html+='<path d="'+d+'" stroke="'+color+'" stroke-linejoin="round" stroke-width="3" fill="none"/><circle cx="'+x(b.ts)+'" cy="'+y(b[key])+'" r="5" fill="'+color+'"/>';
 }
 for(let i=0;i<=5;i++){
  const t=now-i*6000;
  html+='<text x="'+x(t)+'" y="291" text-anchor="'+(i===5?'start':'middle')+'" font-size="15" fill="#677380">'+clock(t)+'</text>';
 }
 $('chart').innerHTML=html+'</svg>';
}
setInterval(()=>{if(tf===0)chart12()},500);
