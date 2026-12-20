'use strict';
(()=>{
const el=id=>document.getElementById(id);
const out=(id,value)=>el(id).textContent=value;
const msg=value=>out('msg',value);
const allowed=['BTC','ETH','SOL','XRP','BNB','DOGE'];
const recordKey='YediTR-LastOrder-8';
const statuses={'-2':'İşleniyor',0:'Yeni',1:'Kısmi gerçekleşti',2:'Tamamlandı',3:'İptal edildi',4:'İptal bekliyor',5:'Reddedildi',6:'Süresi doldu'};
let session=null,preview=null,busy=false,book=null,market=null,assets={},accountOK=false,readId=0;
const coin=()=>el('coin').value;
const symbol=()=>coin()+'_TRY';
const assert=(ok,reason)=>{if(!ok)throw Error(reason)};
const encoder=new TextEncoder();
const scale=100000000n;
function units(s){
 const v=String(s).trim().replace(',','.').replace(/(\.\d{8})0+$/,'$1');
 assert(/^\d{1,15}(\.\d{1,8})?$/.test(v),'Geçerli bir sayı girin. En fazla 8 ondalık basamak kullanın.');
 const [a,b='']=v.split('.');
 return BigInt(a)*scale+BigInt(b.padEnd(8,'0'));
}
function decimal(n,d=8){
 const s=n.toString().padStart(d+1,'0');
 return (s.slice(0,-d)+'.'+s.slice(-d)).replace(/0+$/,'').replace(/\.$/,'');
}
const free=k=>assets[k]??'0';
function last(){return JSON.parse(localStorage.getItem(recordKey)||'null')}
function store(x){localStorage.setItem(recordKey,JSON.stringify(x));assert(last().id===x.id,'Emir kaydı saklanamadı.')}
function status(){
 el('fills').disabled=!session||busy;
 el('pair10').disabled=busy;
 if(session&&el('fees').textContent==='Hesap bağlantısı gerekli.')clearFills();
 autoStatus();
 const x=last();
 out('record',x?[x.symbol,x.side==='0'?'Alış':'Satış',x.qty+' × '+x.price+' TL',x.state,'Referans '+x.id,x.order?'Emir '+x.order:'',x.pending?'Yeni emir kilitli. Sonucu doğrulayın.':''].filter(Boolean).join('\n'):'Henüz emir yok.');
 el('query').disabled=busy||!session||!x;
 el('reconcile').hidden=!x?.pending||busy||!session;
 el('preview').disabled=!!pilot||busy||!session||!accountOK||!!x?.pending||running||blocked();
 el('submit').disabled=!!pilot||busy||!preview;
 el('connect').disabled=busy;
 for(const key of ['refresh','disconnect','coin','side','qty','limitPrice','copy','cancel'])el(key).disabled=busy;
}
function discard(){
 preview=null;el('review').hidden=true;status();
}
function change(){
 discard();
 try{out('total','Limitte emir değeri '+decimal(units(el('limitPrice').value)*units(el('qty').value),16)+' TL + olası komisyon')}
 catch{out('total','Emir değeri —')}
}
async function tr(path,params={}){
 let key='',payload='';
 if(path==='orders'&&String(params.side)==='0')assert(!Safety18.failed(),'Uygulama hatası nedeniyle alım kapalı.');
 if(!path.startsWith('common/')){
  const auth=session;
  assert(auth,'Bağlantı gerekli.');
  key=auth.key;
  payload=new URLSearchParams({...params,recvWindow:'5000',timestamp:String(Date.now())}).toString();
  const buf=await crypto.subtle.sign('HMAC',auth.signer,encoder.encode(payload));
  payload+='&signature='+Array.from(new Uint8Array(buf),x=>x.toString(16).padStart(2,'0')).join('');
 }
 const res=await fetch('/tr',{method:'POST',headers:{'Content-Type':'application/json','X-Yedi':'8'},body:JSON.stringify({Path:path,Key:key,Params:payload}),credentials:'same-origin',redirect:'error',signal:AbortSignal.timeout(14000)});
 if([418,429].includes(res.status))throw Error('Borsa istek sınırı aşıldı. '+(res.headers.get('Retry-After')||60)+' saniye bekleyin.');
 if(res.status===502)throw Error('Binance TR’ye ulaşılamadı. Ağınızı ve borsa erişimini kontrol edin.');
 const raw=await res.text();
 const reply=JSON.parse(raw.replace(/("(?:tradeId|orderId|orderListId)"\s*:\s*)(\d+)/g,'$1"$2"'));
 if(path==='common/time'&&res.ok&&reply.code===0)return Number(reply.timestamp);
 if(reply.code===-2015)throw Error('API hatası −2015. Anahtarın geçerliliğini, IP kısıtını ve okuma iznini kontrol edin.');
 if(reply.code===-1021)throw Error('API hatası −1021. Windows tarih ve saat ayarlarında Şimdi eşitle seçeneğini kullanın.');
 if(reply.code===-1022)throw Error('API imzası doğrulanamadı. Key ve Secret değerlerinin aynı anahtara ait olduğundan emin olun.');
 assert(res.ok&&reply.code===0&&reply.data,'Binance TR yanıtı reddedildi. Kod '+String(reply.code??res.status).slice(0,15)+'. İzinleri, saati, bakiyeyi ve IP kısıtını kontrol edin.');
 return reply.data;
}
async function clockCheck(){
 const start=Date.now(),server=await tr('common/time'),end=Date.now();
 assert(end>=start&&end-start<=2000&&Math.abs(server-(start+end)/2)<1000,'Saat sapması veya gecikme yüksek. Windows saatini eşitleyin.');
}
async function balances(){
 try{await readAccount16();accountError16=''}
 catch(e){accountOK=false;rate12=null;out('status','Hesabı yönet');el('status').classList.remove('linked');accountError16='Bakiye yenilenemedi · '+problem16(e);if(running||pilot?.live)halt(accountError16);throw e}
 if((running||pilot?.live)&&!accountOK)halt('Hesap işlemlere kapalı. Yeni alımlar durdu.');
 if(running&&(fast()||ftMode())&&rate12===null)halt('Komisyon doğrulanamadı. Yeni alımlar durdu.');
}
async function readAccount16(){
 const a=await tr('account/spot');
 assert(Array.isArray(a.accountAssets),'Hesap yanıtı eksik.');
 const tl=a.accountAssets.find(x=>x.asset==='TRY');
 cashAt=Date.now();locked=tl?.locked!=null?units(String(tl.locked).replace(/^(\d+\.\d{8})\d+$/,'$1')):null;
 rate12=fees12(a);
 assets=Object.fromEntries(a.accountAssets.filter(x=>allowed.includes(x.asset)||x.asset==='TRY').map(x=>[x.asset,String(x.free).replace(/^(\d+\.\d{8})\d+$/,'$1')]));
 el('status').classList.add('linked');accountOK=a.canTrade===1||a.canTrade===true||a.canTrade==='1'||a.canTrade==='true';
 out('status','Hesabı yönet');
 out('balance','Kullanılabilir bakiye · '+['TRY',...allowed].map(k=>Number(free(k)).toLocaleString('tr-TR',{maximumFractionDigits:8})+' '+k).join('  /  '));
}
function wipe(){
 el('checkDetail18').hidden=true;el('live17').checked=false;managed.clear();rate12=null;accountError16='';lastBlock16='';out('last16','');out('test16','');
 halt('Otomatik mod kapalı.');
 el('status').classList.remove('linked');session=null;assets={};accountOK=false;cashAt=0;locked=null;
 el('key').value=el('secret').value='';
 el('connected').hidden=true;el('keys').hidden=false;
 clearFills();out('balance','');out('status','Hesabı bağla');discard();
}
async function task(fn,exclusive=false){
 if(busy)return;
 busy=true;status();
 try{
 if(exclusive){
  assert(navigator.locks,'Güvenli sekme kilidi kullanılamıyor.');
  await navigator.locks.request('yedi8-live',{ifAvailable:true},async lock=>{
   assert(lock,'Başka bir sekmede işlem devam ediyor.');await fn()
  });
 }else await fn();
 }catch(e){msg((last()?.pending?'Son emir belirsiz. Tekrar göndermeyin. ':'')+(e instanceof SyntaxError||e instanceof TypeError?'API yanıtı okunamadı. Bağlantıyı kontrol edin.':e.message))}
 finally{busy=false;status();if(el('account').open)out('accountInfo',el('msg').textContent)}
}
async function rules(){
 const data=await tr('common/symbols');
 const m=data.list.find(x=>x.symbol===symbol());
 assert(m&&m.type===1&&m.spotTradingEnable===1&&m.orderTypes.includes('LIMIT'),'Bu parite için limit emri kullanılamıyor.');
 const f=Object.fromEntries(m.filters.map(x=>[x.filterType,x]));
 const p=f.PRICE_FILTER,l=f.LOT_SIZE,n=f.NOTIONAL||f.MIN_NOTIONAL;
 assert(p&&l&&n?.minNotional,'Borsa sınırları eksik.');
 rules13=Object.fromEntries(data.list.filter(t=>allowed.includes(t.symbol.split('_')[0])&&t.symbol.endsWith('_TRY')).map(t=>{
  const f=Object.fromEntries(t.filters.map(x=>[x.filterType,x]));
  return [t.symbol.split('_')[0],{step:+f.LOT_SIZE?.stepSize,lo:+f.LOT_SIZE?.minQty,min:+(f.NOTIONAL||f.MIN_NOTIONAL)?.minNotional}];
 }));
 market={symbol:m.symbol,p,l,n};
 out('filters','Minimum '+decimal(units(n.minNotional))+' TL · Miktar adımı '+decimal(units(l.stepSize))+' · Fiyat adımı '+decimal(units(p.tickSize))+' TL');
}
async function quote(){
 const k=coin(),id=++readId;
 const res=await public10('https://api.binance.me/api/v3/ticker/24hr?symbol='+k+'TRY',{cache:'no-store',redirect:'error',credentials:'same-origin',signal:AbortSignal.timeout(4500)});
 const q=await res.json();
 assert(id===readId&&k===coin(),'Parite değişti.');
 assert(res.ok&&q.symbol===k+'TRY'&&Number.isSafeInteger(q.closeTime)&&Date.now()-q.closeTime<=10000&&Date.now()-q.closeTime>=-2000,'Fiyat güncel değil. Bilgisayar saatini kontrol edin.');
 const bid=units(q.bidPrice),ask=units(q.askPrice);
 assert(bid>0n&&ask>=bid,'Kotasyon geçersiz.');
 book={k,bid,ask,ts:q.closeTime};
 out('quote','En iyi alış '+decimal(bid)+' TL · En iyi satış '+decimal(ask)+' TL · '+new Date(q.closeTime).toLocaleTimeString('tr-TR'));
}
function check(){
 assert(!running&&!blocked(),'Otomatik işlem etkin veya sonuç bekleniyor.');
 const k=coin(),side=el('side').value;
 assert(allowed.includes(k)&&['0','1'].includes(side)&&market?.symbol===symbol()&&book?.k===k,'Parite veya fiyat bilgisi eksik.');
 assert(accountOK&&session,'Hesap işlem izni doğrulanamadı.');
 assert(!last()?.pending,'Önce belirsiz emri kontrol edin.');
 const p=units(el('limitPrice').value),n=units(el('qty').value),cost=p*n;
 const f=market;
 function verify(x,min,max,step,label){
  const [a,b,c]=[min,max,step].map(units);
  assert(x>0n&&x>=a&&(!b||x<=b)&&(!c||(x-a)%c===0n),label+' borsa sınırına veya adımına uymuyor.');
 }
 verify(p,f.p.minPrice,f.p.maxPrice,f.p.tickSize,'Fiyat');
 verify(n,f.l.minQty,f.l.maxQty,f.l.stepSize,'Miktar');
 assert(cost>=units(f.n.minNotional)*scale,'Emir minimum tutarın altında.');
 if(f.n.maxNotional&&units(f.n.maxNotional))assert(cost<=units(f.n.maxNotional)*scale,'Emir maksimum tutarı aşıyor.');
 assert(side==='0'?cost<=units(free('TRY'))*scale:n<=units(free(k)),'Kullanılabilir bakiye yetersiz.');
 assert(Date.now()-book.ts<=10000&&Date.now()-book.ts>=-2000,'Fiyat eski.');
 assert(book.ask*1000n<=book.bid*1002n,'Makas %0,20 üzerinde.');
 const near=side==='0'?book.ask:book.bid;
 assert(p*1000n>=near*995n&&p*1000n<=near*1005n,'Limit karşı fiyattan %0,50 uzak. Fiyatı yenileyin.');
 assert(side==='0'?p>=book.ask:p<=book.bid,'FOK için karşı fiyat limitin dışında.');
 return {symbol:symbol(),side,price:decimal(p),qty:decimal(n),total:decimal(cost,16)};
}
async function detail(){
 const x=last();assert(x,'Emir yok.');
 const z=await tr('orders/detail',{clientId:x.id});
 assert(z.clientId===x.id&&z.symbol===x.symbol&&String(z.side)===x.side&&+z.type===1&&String(z.status) in statuses,'Emir bilgileri eşleşmedi.');
 const final=[2,3,5,6].includes(+z.status);
 store({...x,order:String(z.orderId),pending:!final,state:statuses[z.status]+' · Gerçekleşen '+z.executedQty+' '+x.symbol.split('_')[0]+' · '+z.executedQuoteQty+' TL'});
 msg(final?'Borsadan son durum alındı.':'Emir henüz kesinleşmedi. Durumu yeniden sorgulayın.');
}
el('connect').onclick=()=>task(async()=>{
 const key=el('key').value.trim();let secret=el('secret').value.trim();
 el('key').value=el('secret').value='';
 assert(key.length>=10&&secret.length>=10&&key!==secret,'Yeni API Key ve farklı Secret Key gerekli.');
 const signer=await crypto.subtle.importKey('raw',encoder.encode(secret),{name:'HMAC',hash:'SHA-256'},false,['sign']);
 session={key,signer};
 msg('Yetkiler ve bakiyeler kontrol ediliyor…');
 try{await balances()}catch(e){wipe();throw e}
 el('connected').hidden=false;el('keys').hidden=true;
 try{await remember(key,secret);msg('');el('account').close()}catch{msg('Bağlantı açık. Oturum yenileme desteklenmiyor.')}finally{secret=''}
 await rules();msg('')
});
el('disconnect').onclick=()=>task(forget);
el('refresh').onclick=()=>task(async()=>{discard();await balances();msg('Bakiye yenilendi.')});
el('coin').onchange=()=>{
 book=market=null;el('qty').value=el('limitPrice').value='';out('quote','Fiyat bekleniyor');out('filters','');change();
 task(async()=>{await quote();if(session)await rules()})
};
el('side').onchange=()=>{el('limitPrice').value='';change()};
el('qty').oninput=el('limitPrice').oninput=change;
el('copy').onclick=()=>task(async()=>{await quote();el('limitPrice').value=decimal(el('side').value==='0'?book.ask:book.bid);change()});
el('preview').onclick=()=>task(async()=>{
 discard();await Promise.all([rules(),balances()]);await quote();
 const x=check();
 preview={x,until:Date.now()+30000};
 out('summary',x.symbol+' · '+(x.side==='0'?'ALIŞ':'SATIŞ')+'\n'+x.qty+' × '+x.price+' TL\nLimitte '+x.total+' TL · Komisyon hariç\nFOK · 30 saniye geçerlidir. Otomatik çıkış yoktur.');
 el('review').hidden=false;msg('Emri kontrol edin. Henüz gönderilmedi.');
});
el('cancel').onclick=()=>{discard();msg('Önizleme kapatıldı.')};
el('submit').onclick=()=>task(async()=>{
 const approved=preview;discard();
 assert(approved&&approved.until>Date.now(),'Önizlemeyi yenileyin.');
 await clockCheck();await balances();await quote();
 const x=check();
 assert(JSON.stringify(x)===JSON.stringify(approved.x)&&approved.until>Date.now(),'Emir veya süre değişti. Yeniden inceleyin.');
 const id='y8'+crypto.randomUUID().replaceAll('-','').slice(0,28);
 store({...x,id,state:'Gönderim doğrulanmadı',pending:true});
 msg('Borsadan yanıt bekleniyor…');
 let z;try{z=await tr('orders',{symbol:x.symbol,side:x.side,type:'1',quantity:x.qty,price:x.price,timeInForce:'3',clientId:id})}catch{await detail();await balances();return}
 assert(/^\d+$/.test(String(z.orderId)),'Emir numarası doğrulanamadı.');
 store({...last(),order:String(z.orderId),state:'Borsaya iletildi. Durum bekleniyor.'});
 await detail();await balances();
},true);
el('query').onclick=()=>task(async()=>{discard();await detail();await balances()},true);
el('reconcile').onclick=()=>task(async()=>{
 const x=last();assert(x?.pending,'Belirsiz emir yok.');
 if(prompt('Binance TR emir ve işlem geçmişinden sonucu kesin olarak doğruladıysanız '+x.id+' yazın. Bu işlem borsadaki emri iptal etmez.')===x.id){
 store({...x,pending:false,state:'Kullanıcı borsada kontrol etti. Otomatik doğrulanmadı.'});msg('Yerel kilit kaldırıldı.');
 }
},true);
window.addEventListener('pagehide',wipe);window.addEventListener('pageshow',e=>{if(e.persisted)restore()});
function update(){if(!busy)quote().catch(()=>{book=null;out('quote','Fiyat alınamadı. Emir öncesinde yeniden kontrol edilir.')})}
setInterval(()=>{if(preview&&Date.now()>preview.until){discard();msg('Önizleme süresi doldu.')}},1000);
const vaultID='yedi-memory9';
async function vault(op,id,blob=''){
 const r=await fetch('/memory',{method:'POST',headers:{'Content-Type':'application/json','X-Yedi':'8'},body:JSON.stringify({op,id,blob}),cache:'no-store',credentials:'same-origin',redirect:'error'});
 if(!r.ok)throw Error('Yerel oturum bulunamadı.');
 return r.text();
}
async function remember(key,secret){
 const id=crypto.randomUUID(),iv=crypto.getRandomValues(new Uint8Array(12));
 const aes=await crypto.subtle.generateKey({name:'AES-GCM',length:256},true,['encrypt','decrypt']);
 const data=await crypto.subtle.encrypt({name:'AES-GCM',iv},aes,encoder.encode(JSON.stringify([key,secret])));
 const raw=await crypto.subtle.exportKey('raw',aes);
 await vault('save',id,btoa(String.fromCharCode(...new Uint8Array(data))));
 sessionStorage.setItem(vaultID,JSON.stringify({id,iv:[...iv],raw:[...new Uint8Array(raw)]}));
}
async function restore(){
 const saved=sessionStorage.getItem(vaultID);
 if(!saved)return;
 await task(async()=>{
  try{
   const {id,iv,raw}=JSON.parse(saved);
   const aes=await crypto.subtle.importKey('raw',new Uint8Array(raw),'AES-GCM',false,['decrypt']);
   const data=Uint8Array.from(atob(await vault('read',id)),c=>c.charCodeAt(0));
   const plain=await crypto.subtle.decrypt({name:'AES-GCM',iv:new Uint8Array(iv)},aes,data);
   const [key,secret]=JSON.parse(new TextDecoder().decode(plain));
   session={key,signer:await crypto.subtle.importKey('raw',encoder.encode(secret),{name:'HMAC',hash:'SHA-256'},false,['sign'])};
  }catch{
   sessionStorage.removeItem(vaultID);msg('Önceki uygulama oturumu bitti. Yeniden bağlanın.');return;
  }
  el('connected').hidden=false;el('keys').hidden=true;
  msg('API oturumu geri yüklendi. Otomatik işlem kapalı.');
  await balances();await rules();
 });
}
async function forget(){
 const saved=sessionStorage.getItem(vaultID);
 sessionStorage.removeItem(vaultID);wipe();
 if(saved)await vault('delete',JSON.parse(saved).id);
 msg('Bağlantı kesildi. Borsa emirleri iptal edilmedi.');
}

const autoKey='Yedi9-spot-state';
let running=false,epoch=0,cycleBusy=false,scanAt=0;
const DAY=86400000;
let rate12=null,inspectAt=0;
const fast=()=>el('ml').value==='scalp';
const cache12=()=>JSON.parse(localStorage.getItem(autoKey)||'{}');
const samples12=k=>Scalp.decide(FastBook.history(k),FastBook.latest(k),Date.now());
const trials12=()=> (cache12().tries||[]).filter(t=>t>Date.now()-3600000);
const cooled12=new Map();
// JS spot integration of Freqtrade's SampleStrategy and protection manager.
const ftMode=()=>['sample','oco'].includes(el('ml').value);
const ftLocal=()=>el('ml').value==='sample';
const managed=new Set();
const locks14=()=>FTProtect.locks((cache12().closed12||[]).filter(r=>r.pair&&Number.isFinite(r.ratio)),Date.now());
const lock14=pair=>locks14().find(l=>l.pair==='*'||l.pair===pair);
const max14=()=>Number(el('slots14').value);
const recent14=k=>FTEngine.latest(k);
const canSignal14=k=>{
 const s=recent14(k);
 return !!s&&(pilot?permitted17()&&Pilot17.signal(pilot.id,s.rows,s.signals,s.rows.length-1):s.entry&&!s.exit)&&s.time!==ledger()[k+'_TRY']?.ftCandle;
};
const localOpen=()=>active().filter(x=>x.local);
const labels14={roi:'Kâr eşiği',exit_signal:'Çıkış sinyali',stop_loss:'Stop',stop_limit:'Stop limit',force_exit:'Dönem sonu',target:'Hedef'};
function watch14(){
 const local=localOpen();
 el('localNote').hidden=!ftLocal()&&!local.length;
 el('resume14').hidden=!session||busy||!local.some(x=>x.phase==='local14'&&!managed.has(x.id));
 const locks=locks14();
 out('locks14',locks.map(v=>(v.pair==='*'?'Tüm pariteler':v.pair)+' · '+v.reason+' · '+clock(v.until)+' itibarıyla açılır').join('\n'));
 if(ftMode()||el('ftPanel').open||local.length){
  const keys=new Set([selected,...local.map(x=>x.symbol.split('_')[0]),...(ftMode()?markets13():[])]);
  for(const k of keys)FTEngine.load(k).catch(()=>{});
 }
 const s=recent14(selected);
 if(!el('ftPanel').open)return;
 out('ftTime',s?selected+'/TRY · '+clock(s.time+300000)+' TSİ':'5 dk verisi bekleniyor');
 out('ftRsi',s?fmt(s.rsi):'—');out('ftTema',s?px(s.tema):'—');out('ftMid',s?px(s.mid):'—');
 out('ftSide',s?s.entry?'Alış':s.exit?'Satış':'Bekle':'—');
}
el('resume14').onclick=()=>task(async()=>{
 if(!confirm('Açık SampleStrategy işlemlerinin bilgisayardan otomatik satış yönetimini başlat? Borsada bekleyen stop yoktur.'))return;
 for(const x of localOpen().filter(x=>x.phase==='local14')){
  const b=await getOrder(x,'','0');
  assert(+b.status===2&&String(b.orderId)===x.buyOrder&&unitAmount(b.executedQty)===units(x.qty),'Hesap ve alış doğrulanamadı.');
  managed.add(x.id);
 }
 inspectAt=0;msg('Yerel çıkış takibi açık.');
},true);
async function inspectLocal(x){
 if(x.phase==='pending14'){
  const order=await getOrder(x,x.suffix,'1');
  assert(+order.type===1&&unitAmount(order.origQty)===units(x.sellQty)&&unitAmount(order.price)===units(x.offer),'Satış uyuşmazlığı');
  if([3,5,6].includes(+order.status)&&unitAmount(order.executedQty)===0n){
   writeAuto({...x,phase:'local14',retryAt:Date.now()+4000,note:'Satış dolmadı. Sonraki kontrol bekleniyor.'});return;
  }
  assert(+order.status===2&&unitAmount(order.executedQty)===units(x.sellQty),'Yerel satış belirsiz. Binance TR’yi inceleyin.');
  x.wasSold=true;x.stopped=x.reason14==='stop_loss';
  x.realized=await realized12(x,order,{executedQty:0});
  x.next=FTEngine.boundary()+300000;
  managed.delete(x.id);
  return finished(x,labels14[x.reason14]+' · satış tamamlandı.');
 }
 if(!managed.has(x.id)||Date.now()<x.retryAt)return;
 const k=x.symbol.split('_')[0],book=FastBook.latest(k),signal=recent14(k);
 if(!book){out('autoInfo',k+' · Güncel fiyat yok. Yerel satış bekliyor.');return}
 const decide=price=>FTEngine.reason({age:Math.max(0,(Date.now()-x.started)/60000),entry:+x.buyValue/+x.qty,price,fee:x.fee,exit:signal?.exit,enter:signal?.entry});
 if(!decide(book.bid))return;
 await balances();
 assert(accountOK&&units(free(k))>=units(x.sellQty),'Yerel satış için bakiye doğrulanamadı.');
 await clockCheck();
 const fresh=FastBook.latest(k);if(!fresh)return;
 let rest=+x.sellQty,limit=0;
 for(const [p,n] of fresh.bids){rest-=n;limit=p;if(rest<=1e-12)break}
 if(rest>1e-12){out('autoInfo',k+' · İlk 5 kademede satış için yeterli miktar yok.');return}
 const reason=decide(limit);if(!reason)return;
 const suffix='x'+crypto.randomUUID().replaceAll('-','').slice(0,8);
 const offer=decimal(fix(unitAmount(limit),units(x.tick)));
 assert(units(offer)>0n&&managed.has(x.id),'Satış limiti doğrulanamadı.');
 const pending={...x,phase:'pending14',offer,suffix,reason14:reason,note:labels14[reason]+' · satış teyidi bekleniyor.'};
 writeAuto(pending);
 try{await tr('orders',{symbol:x.symbol,side:'1',type:'1',quantity:x.sellQty,price:offer,timeInForce:'3',clientId:x.id+suffix})}
 catch{msg('Satış yanıtı kayıp. Tekrar göndermeden kontrol ediliyor.')}
 await inspectLocal(pending);
}
el('ftPanel').ontoggle=watch14;
el('ftTest').onclick=async()=>{
 const k=selected,profile=el('ftProfile').value,fee=rate12??.0015;
 el('ftTest').disabled=true;out('ftResults','1.000 kapalı mum doğrulanıyor…');
 try{
  const {rows,signals}=await FTEngine.load(k);
  const {trades,open}=FTBacktest.run(rows,signals,{fee,profile});
  const result=trades.reduce((v,t)=>v*(1+t.pnl),1)-1;
  const date=t=>new Date(t).toLocaleString('tr-TR',{timeZone:'Europe/Istanbul',dateStyle:'short',timeStyle:'short'});
  const lines=[k+'/TRY · '+(profile==='oco'?'OCO':'SampleStrategy')+' · '+date(rows[200][0])+' – '+date(rows.at(-1)[0]+300000)+' TSİ',
   'Tek yön ücret %'+fmt(100*fee,3)+(rate12===null?' (varsayım)':' (hesap)')+' · '+trades.length+' kapanış · '+trades.filter(t=>t.pnl>0).length+' kârlı'+(open?' · 1 açık':''),
   'Kapanan işlemlerin bileşik getirisi '+(trades.length?pct(result*100):'—'),
   ...trades.slice(-5).reverse().map(t=>date(t.end)+' · '+labels14[t.reason]+' · '+pct(t.pnl*100))];
  out('ftResults',lines.join('\n'));
 }catch(e){out('ftResults','Test yapılamadı. '+e.message)}
 finally{el('ftTest').disabled=false}
};
setInterval(watch14,1500);

function fees12(a){
 const parse=v=>/^\d+(\.\d+)?$/.test(String(v))?Number(v):NaN;
 const n=Math.max(parse(a.fiatMakerCommission),parse(a.fiatTakerCommission));
 return Number.isFinite(n)&&n>=0&&n<=.003?n:null;
}
function money12(x){return Number.isFinite(x)?(x>0?'+':'')+x.toLocaleString('tr-TR',{minimumFractionDigits:3,maximumFractionDigits:3})+' ₺':'—'}
const riskKey='Yedi-RiskDay-19';
function risk19(){
 const marks=active().map(x=>{
  const mark=Scalp.mark(x,FastBook.latest(x.symbol.split('_')[0]));
  const floor=+(x.floor||x.stop);
  if(!mark||!(floor>0))return null;
  return {net:mark.net,floorNet:floor*(+x.sellQty)*(1-x.fee)-mark.cost};
 });
 const saved=localStorage.getItem(riskKey),now=Date.now();
 const r=Risk19.measure({now,budget:Number(pilot?.plan.total??proposal().total)/1e8,history:cache12().closed12||[],marks,lockedDay:saved===null?null:Number(saved)});
 if(r.hit&&!r.locked&&pilot?.live){
  localStorage.setItem(riskKey,String(Risk19.day(now)));
  r.locked=true;
 }
 return r;
}
function paintRisk19(){
 const r=risk19();
 out('limit19',money12(r.limit));out('loss19',money12(r.loss));out('left19',r.locked?'0 ₺':money12(r.remaining));
 out('reason19',r.reason||'Sınır cihazdaki otomatik işlemlere uygulanır. Açık pozisyonların tahmini stop riski ayrılır.');
 if(pilot?.live&&(r.locked||r.hit))halt(r.reason);
}

function render12(){
 const positions=active(),completed=cache12().closed12||[];
 let net=0,cost=0,known=0;
 const rows=[];
 for(const x of positions){
  const k=x.symbol.split('_')[0],v=Scalp.mark(x,FastBook.latest(k));
  if(v){known++;net+=v.net;cost+=v.cost}
  const item=document.createElement('span');
  item.textContent=k+'  '+(v?money12(v.net):'Teyit bekliyor')+(x.started?'  ·  '+Math.max(0,Math.floor((Date.now()-x.started)/1000))+' sn':'');
  item.className=v?v.net>=0?'up':'down':'';
  rows.push(item);
 }
 const value=(id,v)=>{out(id,money12(v));el(id).className=!Number.isFinite(v)?'':v>=0?'up':'down'};
 value('open12',known&&known===positions.length?net:null);
 out('return12',!positions.length?'Açık işlem yok':known!==positions.length?'Eksik fiyat veya işlem verisi':'%'+fmt(100*net/cost,3)+' · satış miktarı');
 const today=completed.filter(r=>Math.floor((r.at+10800000)/DAY)===Math.floor((Date.now()+10800000)/DAY));
 const complete=today.length&&today.every(r=>Number.isFinite(r.net));
 value('closed12',complete?today.reduce((v,r)=>v+r.net,0):null);
 out('count12',today.length?(complete?today.length+' kapanış · TSİ':'Eksik işlem veya ücret'):'Bugün kapanış yok');
 el('legs12').replaceChildren(...rows);
 const b=FastBook.latest(selected);
 out('bid12',b?px(b.bid)+' ₺':'—');
 out('source12',selected+' · '+(b?FastBook.source(selected)+' · '+fmt(Math.max(0,Date.now()-b.ts)/1000,1)+' sn':'Veri bekleniyor'));
}
async function realized12(x,hi,lo){
 const sales=[hi,lo].filter(o=>unitAmount(o.executedQty)>0n);
 if(sales.length!==1||!x.buyOrder||!sales[0].orderId)return null;
 x.sellOrder=String(sales[0].orderId);
 try{
  const get=async orderId=>(await tr('orders/trades',{symbol:x.symbol,orderId,limit:'100'})).list;
  const [a,b]=await Promise.all([get(x.buyOrder),get(x.sellOrder)]);
  const net=Scalp.settled(x,a,b);
  if(Number.isFinite(net)){
   const flow=(rows,sign)=>rows.reduce((v,r)=>v+sign*unitAmount(r.quoteQty)-(r.commissionAsset==='TRY'?unitAmount(r.commission):0n),0n);
   x.ratioBase=Number(flow(b,1n))/1e8-net;
   x.delta13=String(flow(b,1n)+flow(a,-1n));
  }
  const at=Math.max(...b.map(r=>+r.time));
  if(Number.isFinite(net)&&at>0&&at<=Date.now()+5000){x.closedAt=at;return net}
 }catch{}
 return null;
}

function ledger(){
 const raw=localStorage.getItem(autoKey);
 if(!raw)return {};
 const old=JSON.parse(raw);
 const rows=old.version===11?old.positions:old.phase==='idle'?{}:{[old.symbol]:old};
 assert(rows&&typeof rows==='object'&&!Array.isArray(rows),'Portföy kaydı geçersiz.');
 for(const [key,x] of Object.entries(rows)){
  assert(allowed.some(k=>key===k+'_TRY')&&x.symbol===key&&x.id&&['buy','filled','protecting','protected','closed','review','local14','pending14'].includes(x.phase)&&Number.isFinite(x.next)&&units(x.qty)>0n&&units(x.price)>0n,'Otomatik kayıt geçersiz.');
 }
 return rows;
}
const active=()=>Object.values(ledger()).filter(x=>x.phase!=='closed');
const blocked=()=>active().length>0;
const uncertain=()=>active().some(x=>x.phase!=='protected'&&(x.phase!=='local14'||!managed.has(x.id)));
const eligible=pair=>{
 const x=ledger()[pair];
 return !lock14(pair)&&(!x||x.phase==='closed'&&Date.now()>=x.next);
};
function exposure(){
 return active().reduce((t,x)=>t+(units(x.qty)*units(x.price)+scale-1n)/scale,0n);
}
const cent=1000000n, prefKey='Yedi13-plan';
let plan=null,cashAt=0,locked=null,lastEvents='',lastPaint='',rules13={};
const trMoney=n=>Number(decimal(n)).toLocaleString('tr-TR',{maximumFractionDigits:2})+' ₺';
const priceCost=x=>(units(x.qty)*units(x.price)+scale-1n)/scale;
const markets13=()=>allowed.filter(k=>el('pick'+k).checked);
const inputs13=()=>[el('budget13'),el('selectAll13'),...allowed.map(k=>el('pick'+k))];
let scans16=0,lastScan16=0,lastBlock16='',accountError16='';
const states16={};
function problem16(e){
 if(!navigator.onLine)return 'İnternet bağlantısı yok. Ağı kontrol edin.';
 if(e?.message?.includes('429')||e?.message?.includes('bekleme süresi'))return 'Borsa istek sınırına ulaşıldı.';
 return e instanceof TypeError||e instanceof SyntaxError?'Bağlantı veya API yanıtı kontrol edilemedi.':e?.name==='TimeoutError'?'Bağlantı zaman aşımı.':e.message;
}
function note16(s){lastBlock16=clock(Date.now())+' · '+s;out('last16',lastBlock16)}
function gate16(){
 if(!session)return 'Analiz için hesap gerekmez. Gerçek işlem için üstteki Hesap düğmesini kullanın.';
 if(accountError16)return accountError16;
 if(!accountOK)return 'Hesap işlem izni doğrulanamadı. Binance TR hesap durumunu ve spot işlem iznini kontrol edin.';
 if(last()?.pending)return 'Son manuel emir belirsiz. Önce emri sorgulayın.';
 if(uncertain())return 'Açık emri kontrol edin. Yerel satış takibi kapalıysa yeniden başlatın.';
 if((fast()||ftMode())&&rate12===null)return 'TRY komisyonu doğrulanamadı veya %0,30 üzerinde. Hesabı yeniden kontrol edin.';
 return proposal().error;
}
function min16(k){
 const r=rules13[k],ask=FastBook.latest(k)?.ask;
 if(!r||!ask||!(r.step>0&&r.min>0&&r.lo>0))return null;
 const lot=r.step*ask;
 const lots=Math.max(11,Math.ceil(r.min/(lot*(ftLocal()?.90:.95)))+1,Math.ceil(r.lo/r.step));
 return Math.ceil(lots*lot*(1+(rate12??.003))*100)/100;
}
function report16(){
 const p=running?plan:proposal(),gate=running?'':gate16();
 out('state16',pilot&&!permitted17()?'Otomatik analiz · Yeni alımlar kapalı':running?'Tarama açık · '+scans16+' tur'+(lastScan16?' · Son tarama '+clock(lastScan16):''):gate||(busy?'Hesap kontrol ediliyor…':'İşlem kapalı · Başlatmak için gerçek işlem onayı gerekir.'));
 el('state16').className=gate&&session?'warn16':running?'up':'';
 el('check16').disabled=!!pilot||busy||cycleBusy||running||!session||!p.keys.length;
 out('fees16',session?'TRY tek yön üst oranı '+(rate12===null?'doğrulanamadı':'%'+fmt(rate12*100,3))+' · '+(cashAt?'Bakiye '+clock(cashAt):'Bakiye bekleniyor'):'');
 const list=[];
 for(const k of p.keys){
  const need=min16(k),cap=Number(running?plan.limits[k]:p.part)/1e8;
  const x=ledger()[k+'_TRY'];
  const s=document.createElement('div'),name=document.createElement('b'),info=document.createElement('span');
  name.textContent=k+' / TRY';
  const low=need!==null&&cap<need;
  const why=states16[k]||'Veri bekleniyor';
  info.textContent=x&&x.phase!=='closed'||x?.next>Date.now()?why:
    low?'Pay düşük · Tahmini en az '+fmt(need,2)+' TL':why;
  if(low)info.className='warn16';
  s.append(name,info);list.push(s)
 }
 el('pairs16').replaceChildren(...list);
}
el('check16').onclick=()=>task(async()=>{
 if(running||cycleBusy||!session)return;
 el('checkDetail18').hidden=false;el('checkDetail18').open=true;
 const rows=['Emirsiz kontrol · '+clock(Date.now())],show=()=>out('test16',rows.join('\n'));
 out('test16','Hesap, saat ve piyasalar denetleniyor…');
 try{
  await balances();
  rows.push('Bakiye okundu · '+(accountOK?'Hesap işlemlere açık':'Hesap işlem yetkisi yok veya bilinmiyor'));
  await clockCheck();rows.push('Borsa saati uygun');
  await rules();show();
  for(const k of markets13()){
   const [o,p]=await Promise.allSettled([tr('open',{symbol:k+'_TRY',type:'1'}),Pulse.sample(k)]);
   const a=o.status==='rejected'?problem16(o.reason):!Array.isArray(o.value.list)?'Emir listesi eksik':o.value.list.length?'Borsada açık emir var':'Açık emir yok';
   const b=p.status==='rejected'?problem16(p.reason):!p.value.verified?p.value.reason:p.value.ms>2500?'Fiyat gecikmesi yüksek':'Çift kaynak doğrulandı';
   rows.push(k+' · '+a+' · '+b);show()
  }
 }catch(e){rows.push(problem16(e))}
 finally{rows.push('Kontrol tamamlandı · Emir gönderilmedi. API anahtarının emir yetkisi okuma ile kesinleşmez.');show();report16()}
});

let pilot=null;
function render17(title,why,percent=0){
 out('title17',title);out('why17',why);
 el('bar17').style.width=percent+'%';
 el('pilot17').classList.toggle('on17',!!pilot);
 el('explain20').hidden=!pilot;
 if(!pilot){el('reason20').hidden=true;el('explain20').setAttribute('aria-expanded','false')}
 out('start17',pilot?'Durdur':'Başlat');
}
function plan17(){
 const p=proposal();
 out('summary17',trMoney(p.total)+'  ·  '+p.keys.length+' piyasa  ·  '+(el('live17').checked?'Gerçek para':'Yalnız analiz'));
}
function cancel17(reason){
 const a=pilot;if(!a)return;
 pilot=null;epoch++;running=false;Archive18.pause(true);backgroundError='';
 a.abort.abort();clearTimeout(a.timer);a.worker?.terminate();
 el('live17').checked=false;el('ml').value=a.previous;el('slots14').value=a.previousSlots;
 el('ml').onchange();render17('Durduruldu',reason);status();plan17();
}
function result17(r){
 const box=el('results17');box.replaceChildren();
 out('verdict19',r.reason||(r.pass?'Kontroller geçti. İşlem için canlı fiyat ve risk doğrulaması gerekir.':'Test koşulları sağlanmadı.'));

 for(const v of r.rows){
  const card=document.createElement('section'),name=document.createElement('b'),money=document.createElement('strong'),detail=document.createElement('small');
  name.textContent=Pilot17.names[v.id]+(['channel','wave','flow'].includes(v.id)?' · Araştırma':'')+(r.pick===v.id?' · Aday':'');
  const pct=x=>(x.returnPct<0?'−':'')+'%'+fmt(Math.abs(x.returnPct),2);
  money.textContent=pct(v.test);money.className=v.test.net<0?'down':v.test.net>0?'up':'';
  detail.textContent='Son 10 gün · '+v.test.closed+' kapanış\nİlk 20 gün '+pct(v.train)+'\nYüksek maliyet '+pct(v.stress)+' · Gecikme '+pct(v.lag);
  card.append(name,money,detail);
  if(v.zero){
   const more=document.createElement('small');
   more.textContent='Ücret ve kayma yokken '+pct(v.zero)+'\nÖdenen ücret '+fmt(v.test.fees,2)+' ₺\n5 günlük bölümler '+v.halves.map(pct).join(' / ')+'\n'+(v.reason||'İlk aşama geçti');
   card.append(more);
  }
  box.append(card);
 }
 out('date17','30 günlük test · '+new Date(r.end).toLocaleString('tr-TR',{timeZone:'Europe/Istanbul'})+' TSİ itibarıyla');
}
async function evaluate17(a){
 const signal=a.abort.signal;
 if(a!==pilot)return;
 a.next=0;out('job18','Hazırlanıyor…');
 // Expire authorisation for new entries during every recheck. Exit management remains active.
 a.ready=false;epoch++;
 const later=(ms)=>{if(a===pilot){a.next=Date.now()+ms;a.timer=setTimeout(()=>evaluate17(a),ms)}};
 try{
  if(busy||cycleBusy){later(3000);return}
  render17('Çalışıyor','Piyasalar kontrol ediliyor. Bu işlem birkaç dakika sürebilir.',3);
  const list=(await tr('common/symbols')).list;
  signal.throwIfAborted();
  a.list=list;
  const r=await Archive18.compute(a,(n,t)=>{
   out('job18','Otomatik test · '+n+' / '+t+' sayfa');
   el('bar17').style.width=(5+95*n/t)+'%';
  });
  signal.throwIfAborted();
  a.failure='';Archive18.log(a,r);out('job18','Otomatik test tamamlandı');
  result17(r);
  a.id=r.pick;a.expire=r.end+Archive18.interval;
  const why=!r.pass?'Şu an uygun işlem yok. Sistem kendiliğinden tekrar kontrol edecek.':'Uygun koşullar bulundu.';
  if(r.pass===true&&a.live){
   assert(r.pick===Pilot17.choose(r.rows)&&!Pilot17.decision(r.rows.find(v=>v.id===r.pick)),'Strateji doğrulaması başarısız.');
   if(busy||cycleBusy){render17('Hesap meşgul','Bir dakika sonra yeniden kontrol edilecek.');later(60000);return}
   let checked=false;
   await task(async()=>{
    await balances();signal.throwIfAborted();await clockCheck();signal.throwIfAborted();
    assert((!gate16()||running&&accountOK&&!uncertain()&&!last()?.pending)&&rate12===a.fee,'Plan veya komisyon değişti.');
    checked=true;
   },true);
   signal.throwIfAborted();
   if(!checked){cancel17(el('msg').textContent||'Hesap veya komisyon doğrulanamadı. Hesabı kontrol edip yeniden başlatın.');return}
   if(!running){plan=a.plan;running=true;scanAt=0;cooled12.clear();scans16=lastScan16=0;discard()}
   a.ready=true;status();cycle();
  }
  render17(!r.pass?'Yeni alım beklemede':a.live?'Sinyal aranıyor':'Analiz tamamlandı',why+(a.live?'':' Gerçek emir kapalı.'),100);
  later(Math.max(60000,a.expire-Date.now()));
 }catch(e){
  if(a!==pilot)return;
  a.ready=false;a.failure=problem16(e);Archive18.log(a,null,a.failure);out('job18',a.failure);render17('Bağlantı bekleniyor','Yeni alımlar kapalı. 5 dakika sonra tekrar denenecek.');
  later(300000);
 }
}
function permitted17(){
 return !Safety18.failed()&&!!(pilot?.live&&pilot.ready&&Date.now()>=pilot.expire-Archive18.interval&&Date.now()<pilot.expire&&rate12===pilot.fee);
}
el('start17').onclick=async()=>{
 if(pilot){cancel17('Yeni alımlar kapalı. Açık satışların takibi sürer.');return}
 if(Safety18.failed()||busy||running||cycleBusy)return;
 if(!el('cancel15').hidden){render17('Manuel test sürüyor','Test geçmişi sayfasında testi iptal edin veya bitmesini bekleyin.');return}
 if(preview)discard();
 const p=proposal(),live=el('live17').checked;
 if(!p.keys.length||p.part<10n*scale||live&&p.error){render17('Planı kontrol edin',p.error||'Piyasa başına en az 10 TL gerekiyor.');return}
 if(live&&(!session||blocked()||gate16()||rate12===null)){
  render17('Hesabı kontrol edin',!session?'Gerçek işlem için hesabınızı bağlayın.':blocked()?'Önce açık işlemleri kontrol edin.':gate16()||'Komisyon doğrulanamadı.');return
 }
 const slots=Math.min(2,p.keys.length,+el('slots14').value),fee=live?rate12:Math.max(.0015,rate12??0);
 if(live&&!risk19().ok){render17('Risk kontrolü',risk19().reason);return}
 if(live&&!confirm('GERÇEK PARA · '+trMoney(p.total)+' · '+p.keys.join(', ')+'\nGünlük otomatik alım durdurma eşiği bütçenin %2’si. Kayıp bu tutarı aşabilir. Testler geçerse şimdi veya sonraki saatlerde otomatik alım ve bağlı satış yapılabilir. En fazla '+slots+' pozisyon. Hedef yaklaşık %0,12 veya %0,85. Stop %0,35 veya %0,45. Satış garantisi yoktur. Durdur yalnız yeni alımları keser. Başlatılsın mı?'))return;
 Archive18.pause(false);backgroundError='';lastBlock16='';const a=pilot={keys:p.keys,live,fee,previous:el('ml').value,previousSlots:el('slots14').value,abort:new AbortController(),config:{budget:Number(p.total)/1e8,slots,fee,slip:.0005},
  plan:{...p,reserve:units(free('TRY'))-p.needed,limits:Object.fromEntries(p.keys.map(k=>[k,p.part]))}};
 el('ml').value='oco';el('slots14').value=String(slots);el('ml').onchange();
 el('results17').replaceChildren();out('verdict19','');out('date17','');out('last16','');out('autoInfo','');msg('');
 status();evaluate17(a);
};
el('live17').onchange=()=>{plan17();render17('Başlamaya hazır',el('live17').checked?'Başlatınca gerçek işlemler için onay istenir.':'Hesabınızdan emir gönderilmez.');update18()};
let backgroundError='';
function update18(){
 paintRisk19();
 const live=el('live17').checked;
 el('accountState').hidden=!session;
 el('check16').hidden=!session;
 el('allCash13').hidden=!session||!cashAt||!!accountError16;
 out('linked18',!session?'Bağlı değil':accountError16?'Kontrol gerekli':accountOK?'Bağlı':'Salt okuma');
 out('hint18',live?'Her başlatmada onay gerekir. Satış ve kâr garanti değildir.':'Kapalıyken hesabınızdan emir gönderilmez.');
 out('assist18',!session?'Analiz için hesap gerekmez.':accountError16?'Kontrol et ile bağlantıyı yeniden sınayın.':'Kontrol et, hesabı ve piyasaları emir göndermeden sınar.');
 const p=proposal();
 let issue=uncertain()?'Açık emrin sonucu doğrulanmadı. İşlemler sayfasını ve Binance TR’deki emirlerinizi kontrol edin.':
 last()?.pending?'Manuel emir sonucu belirsiz. İşlemler sayfasından sorgulayın. Aynı emri tekrar göndermeyin.':
 accountError16||(!navigator.onLine?'İnternet bağlantısı kesildi. Ağınızı kontrol edin.':'')||
 pilot?.failure||backgroundError&&backgroundError+' Test 5 dakika sonra tekrarlanacak.'||
 (!pilot&&live&&(!session?'Gerçek işlemler için önce Hesabı bağla düğmesini kullanın.':gate16()||blocked()&&'Önce İşlemler sayfasında açık emirleri kontrol edin.'))||'';
 if(!issue){const risk=risk19();if(risk.locked||live&&!risk.ok)issue=risk.reason}
 if(!issue&&pilot?.live&&permitted17()&&lastBlock16)issue='Son işlem uyarısı · '+lastBlock16;
 if(!issue&&pilot?.live&&permitted17()&&pilot.keys.every(k=>!recent14(k)))issue='Güncel fiyat mumları bekleniyor. Piyasa bağlantısı doğrulanmadan alım yapılmaz.';
 if(!issue&&live&&session&&rate12===null)issue='Komisyon eksik veya %0,30 sınırını aşıyor. Kontrol et düğmesiyle hesabı tekrar sınayın.';
 if(!issue&&live&&!pilot&&session&&p.keys.length&&p.keys.every(k=>min16(k)>Number(p.part)/1e8))issue='Seçili piyasaların tamamında pay yetersiz. Daha az piyasa seçin.';
 if(!issue&&pilot?.live&&permitted17()&&pilot.keys.every(k=>min16(k)>Number(pilot.plan.limits[k])/1e8))issue='Piyasa başına kalan pay hiçbir alıma yetmiyor. Durdurup planı gözden geçirin.';
 
 out('alert18',issue);el('alert18').hidden=!issue;
 if(!pilot&&!live&&p.keys.length&&p.part>=10n*scale)out('planNotice','');
}
window.addEventListener('freeze18',()=>{if(pilot)cancel17('Uygulama hatası. Açık emirleri borsada kontrol edin.');Archive18.pause(true)});
window.addEventListener('offline',()=>{if(pilot?.live)cancel17('Ağ bağlantısı kesildi. Açık emirleri kontrol ettikten sonra yeniden başlatın.');update18()});
window.addEventListener('online',()=>{if(!pilot)Archive18.reset();update18()});

setInterval(()=>{
 plan17();
 const a=pilot;
 if(a)Archive18.setNext(a.next);
 el('start17').disabled=Safety18.failed()||!a&&(busy||running||cycleBusy);
 out('portfolio17',[blocked()?el('portfolio').textContent:'',a&&running&&permitted17()?el('autoInfo').textContent:''].filter(Boolean).join(' · '));
 update18();if(a?.live&&a.fee!==rate12)cancel17('Komisyon değişti. Yeni alımlar kapatıldı.');
},1000);

function proposal(){
 const keys=markets13(),str=el('budget13').value.trim();
 const total=/^\d{1,11}([.,]\d{1,2})?$/.test(str)?units(str):0n;
 const part=keys.length?total/cent/BigInt(keys.length)*cent:0n;
 const left=total-part*BigInt(keys.length);
 let error=!keys.length?'En az bir piyasa seçin.':!total?'Pozitif bir TL tutarı girin.':part<10n*scale?'Her piyasa için en az 10 TL ayırın.':'';
 let needed=total-left;
 for(const x of active()){
  const cost=priceCost(x);
  if(!keys.includes(x.symbol.split('_')[0])||cost>part)error='Açık işlemlerin tamamını kapsayan bir plan seçin.';
  needed-=cost;
 }
 if(!error&&cashAt&&needed+left>units(free('TRY')))error='Serbest TL bakiyesi yetersiz.';
 return {keys,total,part,left,error,needed};
}
function configure(){
 let prefs;
 try{prefs=JSON.parse(localStorage.getItem(prefKey))}catch{}
 if(typeof prefs?.budget==='string')el('budget13').value=prefs.budget;
 const keys=Array.isArray(prefs?.keys)?prefs.keys:allowed.slice(1);
 for(const k of allowed){
  const label=document.createElement('label'),box=document.createElement('input');
  box.type='checkbox';box.id='pick'+k;box.checked=keys.includes(k);label.append(box,k);el('checks13').append(label);
 }
 function change13(){
  out('test16','');
  if(running||pilot)return;
  Archive18.reset();backgroundError='';out('date17','');el('results17').replaceChildren();out('verdict19','');render17('Başlamaya hazır','Planınız kaydedildi. Başlat’a basabilirsiniz.');
  localStorage.setItem(prefKey,JSON.stringify({keys:markets13(),budget:el('budget13').value}));
  autoStatus();paint13();
 }
 el('budget13').oninput=change13;
 el('checks13').onchange=change13;
 el('selectAll13').onclick=()=>{const on=markets13().length!==allowed.length;for(const k of allowed)el('pick'+k).checked=on;change13()};
 el('allCash13').onclick=()=>{el('budget13').value=decimal(units(free('TRY'))/cent*cent);change13()};
}
function paint13(){
 const p=running?plan:proposal();
 if(!p)return;
 out('cash13',cashAt&&!accountError16?trMoney(units(free('TRY'))/cent*cent):'—');
 out('locked13',accountError16?'Güncel bakiye alınamadı':cashAt?(locked!=null?'Kilitli '+trMoney(locked)+' · ':'')+clock(cashAt):'Hesap bağlı değil');
 out('timer13',clock(Date.now()));
 out('selectAll13',p.keys.length===6?'Seçimi kaldır':'Tümünü seç');
 out('share13',p.part?trMoney(p.part)+' / piyasa':'Dağıtım bekleniyor');
 out('division13',p.left?'Artan '+trMoney(p.left):'');
 out('planNotice',running||!el('live17').checked&&p.keys.length&&p.part>=10n*scale?'':p.error);
 const items=allowed.map(k=>{
  const on=p.keys.includes(k),x=ledger()[k+'_TRY'],open=x&&x.phase!=='closed';
  let state=el('signal'+k).textContent;
  const cap=running?plan.limits[k]:p.part;
  const ask=FastBook.latest(k)?.ask,r=rules13[k];
  if(open)state=x.phase==='local14'&&managed.has(x.id)?'Yerel':x.phase==='protected'?'Açık':'Kontrol';
  else if(on&&ask&&r&&Number(cap)/1e8<Math.max(r.min,r.step*11*ask))state='Pay düşük';
  return {k,on,state,open,amount:on?trMoney(cap):'—',value:open?trMoney(priceCost(x)):on?trMoney(cap):'—'};
 });
 drawWheel13(items,selected,choose);
 const paint=JSON.stringify([selected,items]);
 if(paint!==lastPaint){
  lastPaint=paint;
  const list=el('positions13');list.replaceChildren();
  for(const row of items.filter(x=>x.on||x.open)){
   const button=document.createElement('button');
   const name=document.createElement('b'),state=document.createElement('small'),size=document.createElement('span');
   name.textContent=row.k;state.textContent=row.state;size.textContent=row.value;
   if(row.k===selected)button.className='focus13';
   if(row.state==='Açık')state.className='up';
   if(['Kontrol','Pay düşük'].includes(row.state))state.className='down';
   button.append(name,state,size);button.onclick=()=>choose(row.k);list.append(button);
  }
 }
 const today13=(cache12().closed12||[]).filter(e=>Math.floor((e.at+10800000)/DAY)===Math.floor((Date.now()+10800000)/DAY));
 const verified=today13.filter(e=>Number.isFinite(e.net));
 out('done13',today13.length?String(today13.length):'—');
 out('wins13',verified.length&&verified.length===today13.length?'%'+fmt(verified.filter(e=>e.net>0).length*100/verified.length,1):'—');
 out('best13',verified.length&&verified.length===today13.length?money12(Math.max(...verified.map(e=>e.net))):'—');
 const events=cache12().events13||[],stamp=JSON.stringify(events);
 if(lastEvents!==stamp){
  lastEvents=stamp;const log=el('journal13');log.replaceChildren();
  if(!events.length)log.innerHTML='<div class="noEvents"><b>Henüz işlem yok</b>Botun alışları, bağlı satışları ve kapanışları burada görünecek.</div>';
  for(const e of events){
   const row=document.createElement('p'),t=document.createElement('time'),name=document.createElement('b'),desc=document.createElement('span');
   t.textContent=clock(e.at);name.textContent=e.k;desc.textContent=e.text;row.append(t,name,desc);log.append(row);
  }
 }
}
function capacity(k){
 assert(plan&&running&&plan.keys.includes(k),'Piyasa bu planda yok.');
 const available=units(free('TRY'))-plan.reserve;
 const limit=[plan.limits[k],available,plan.total-exposure()].reduce((a,b)=>a<b?a:b);
 return limit<=0n?0n:limit*scale/(scale+BigInt(Math.ceil((rate12??.003)*1e8)));
}
function journal13(x){
 const entries=cache12().events13||[];
 const text={local14:'Yerel çıkış takibi',pending14:'Satış teyidi bekleniyor',buy:'Alış iletiliyor · '+trMoney(priceCost(x)),filled:'Alındı · '+x.qty+' × '+x.price,protecting:'Satışlar iletiliyor',protected:'Hedef '+x.target+' · Stop '+x.stop,closed:x.note+(Number.isFinite(x.realized)?' '+money12(x.realized):''),review:'Borsa kontrolü gerekli'}[x.phase];
 return [{at:Date.now(),k:x.symbol.split('_')[0],text},...entries].slice(0,100);
}
function writeAuto(x){
 const positions=ledger();
 if(x.phase==='buy')assert(eligible(x.symbol)&&!uncertain(),'Parite kilitli.');
 else assert(positions[x.symbol]?.id===x.id,'Emir kaydı değişti.');
 positions[x.symbol]=x;
 const tries=trials12();
 if(x.phase==='buy'&&x.fast){assert(tries.length<6,'Saatlik limit doldu.');tries.push(x.started)}
 const closed12=(cache12().closed12||[]).filter(r=>r.at>Date.now()-2*DAY);
 if(x.phase==='closed'&&x.wasSold&&!closed12.some(r=>r.id===x.id))closed12.push({id:x.id,at:x.closedAt||Date.now(),pair:x.symbol,stopped:!!x.stopped,ratio:Number.isFinite(x.realized)&&+x.buyValue>0?x.realized/(x.ratioBase||+x.buyValue):null,net:x.realized});
 const raw=JSON.stringify({version:11,positions,tries,closed12,events13:journal13(x)});
 localStorage.setItem(autoKey,raw);
 assert(localStorage.getItem(autoKey)===raw,'Otomatik kayıt saklanamadı.');
 autoStatus();
}
function autoStatus(){
 const open=active(),all=Object.values(ledger());
 for(const c of inputs13())c.disabled=running||busy||!!pilot;
 el('live17').disabled=!!pilot||busy||running;
 el('start17').disabled=Safety18.failed()||!pilot&&(busy||running||cycleBusy);
 el('run15').disabled=!!pilot;
 plan17();
 el('allCash13').disabled=!!pilot||running||busy||!cashAt;
 paint13();
 el('arm').disabled=running||busy||!!gate16();report16();
 el('arm').hidden=running||!session;el('halt').hidden=!running;
 el('startConnect').hidden=!!session;
 el('ml').disabled=el('slots14').disabled=busy||running||!!pilot;
 out('mode',running?'Otomatik açık':open.length?'Yeni alımlar kapalı':'İzleme');
 el('mode').classList.toggle('active',running);
 out('portfolio',open.length+' açık pozisyon · '+Number(decimal(exposure())).toLocaleString('tr-TR',{maximumFractionDigits:2})+' ₺ ayrıldı');
 el('verifyAuto').hidden=!session||!open.length||busy;
 el('clearAuto').hidden=!session||!open.length||running||busy;
 el('history').hidden=!all.length;
 if(uncertain()&&!busy)el('history').open=true;
 const stage={local14:'Yerel satış yönetimi',pending14:'Satış emri belirsiz',buy:'Alım belirsiz',filled:'Koruma bekleniyor',protecting:'Satışlar doğrulanamadı',protected:'Bağlı satışlar borsada',closed:'Kapandı',review:'Borsayı kontrol edin'};
 out('autoRecord',all.sort((a,b)=>Number(a.phase==='closed')-Number(b.phase==='closed')).map(x=>[
  x.symbol+' · '+stage[x.phase],x.note,x.strategy,x.qty+' × '+x.price+' TL',
  x.local&&x.sellQty?'Satış '+x.sellQty+' · Yerel stop '+x.stop:x.sellQty?'Satış '+x.sellQty+' · Hedef '+x.target+' · Tetik '+x.stop+' · Limit '+x.floor+(+x.dust>0?' · Kalan '+x.dust+' '+x.symbol.split('_')[0]:''):'',
  'Referans '+x.id,x.next>Date.now()?'En erken yeni alım '+new Date(x.next).toLocaleString('tr-TR'):''
 ].filter(Boolean).join('\n')).join('\n\n'));
}
function halt(reason){
 if(pilot)cancel17(reason);
 epoch++;running=false;msg(reason);
 out('autoInfo',reason);
 autoStatus();
}
function ensure(j){
 assert(permitted17(),'Strateji onayı güncel değil.');
 assert(j===epoch&&running&&session,'Yeni alımlar kapalı.');
}
function makeId(){return 'y9'+crypto.randomUUID().replaceAll('-','').slice(0,24)}
function fix(n,step){assert(step>0n,'Geçersiz fiyat veya miktar adımı');return n/step*step}
function unitAmount(v){return units(typeof v==='number'?v.toFixed(8):v)}
async function daily(k){
 const t=Math.floor(Date.now()/DAY)*DAY;
 const r=await public10('https://api.binance.me/api/v1/klines?symbol='+k+'TRY&interval=1d&limit=500',{credentials:'same-origin',cache:'no-store',redirect:'error',signal:AbortSignal.timeout(6000)});
 assert(r.ok,'Günlük veri alınamadı');
 const a=(await r.json()).filter(x=>x[0]<t).slice(-499);
 assert(a.length===499,'Eksik seri');
 const rows=a.map((x,i)=>{
 const o=+x[1],h=+x[2],l=+x[3],c=+x[4];
 assert(x[0]===t-(499-i)*DAY&&x[6]===x[0]+DAY-1&&l>0&&l<=Math.min(o,c)&&Math.max(o,c)<=h&&Number.isFinite(h),'Hatalı mum');
 return [x[0],o,h,l,c,+x[7]];
 });
 const m=Trend7.latest(rows),prev=Trend7.latest(rows.slice(0,-1));
 assert(m&&rows.every(r=>Number.isFinite(r[5])&&r[5]>=0),'Hacim eksik.');
 if(!isAI()&&(m.event!==1||prev?.side!==-1||!(rows.at(-1)[5]>0)))return {up:m.side===1};
 const ai=isAI()?model11(rows):null;
 if(ai&&!ai.allow)return null;
 return {k,day:t,close:m.close,ai,up:m.side===1};
}
async function getOrder(x,suffix,side){
 const clientId=x.id+suffix;
 const d=await tr('orders/detail',{clientId});
 assert(d.clientId===clientId&&d.symbol===x.symbol&&String(d.side)===side&&Object.hasOwn(statuses,String(d.status)),'Borsa emri eşleşmedi');
 return d;
}
function finished(x,note){
 writeAuto({...x,phase:'closed',note});
 if(x.wasSold&&running&&plan){
  const k=x.symbol.split('_')[0];
  if(x.delta13==null){halt('Satış tutarı doğrulanamadı. Yeni alımlar durdu.');throw Error('Kapanışın ücretlerini kontrol edin.')}
  const next=plan.limits[k]+BigInt(x.delta13);
  plan.limits[k]=next<0n?0n:next>plan.part?plan.part:next;
 }
 if(!x.wasSold)note16(x.symbol+' · '+note);
 out('autoInfo',note);
}
async function inspectAuto(x){
 if(['local14','pending14'].includes(x.phase))return inspectLocal(x);
 if(x.phase==='buy'||x.phase==='filled'){
  const b=await getOrder(x,'','0');
  if([3,5,6].includes(+b.status)&&unitAmount(b.executedQty)===0n)return finished(x,'Alım gerçekleşmedi.');
  throw Error('Alım gerçekleşmiş olabilir. Binance TR’de bakiyeyi ve korumayı elle kontrol edin.');
 }
 const [hi,lo]=await Promise.all([getOrder(x,'h','1'),getOrder(x,'s','1')]);
 if(lo.stopPrice==null||Number(lo.stopPrice)===0){
  const orders=await tr('open',{symbol:x.symbol,type:'-1',limit:'100'});
  const detail=orders.list.find(r=>r.clientId===lo.clientId&&r.symbol===x.symbol&&+r.side===1&&r.orderId!=null&&String(r.orderId)===String(lo.orderId));
  lo.stopPrice=detail?.stopPrice;
 }
 assert([1,6,7].includes(+hi.type)&&+lo.type===4&&unitAmount(hi.origQty)===units(x.sellQty)&&unitAmount(lo.origQty)===units(x.sellQty)&&unitAmount(hi.price)===units(x.target)&&unitAmount(lo.price)===units(x.floor)&&unitAmount(lo.stopPrice)===units(x.stop),'Bağlı satış parametreleri doğrulanamadı.');
 assert(hi.orderListId!=null&&String(hi.orderListId)===String(lo.orderListId)&&/^\d+$/.test(String(hi.orderListId)),'Bağlı emir kimliği doğrulanamadı.');
 const sold=unitAmount(hi.executedQty)+unitAmount(lo.executedQty);
 if(sold===units(x.sellQty)&&[hi,lo].every(o=>[2,3,6].includes(+o.status))){
   x.wasSold=true;x.realized=await realized12(x,hi,lo);
   const stopped=unitAmount(lo.executedQty)>0n;x.stopped=stopped;
   if(x.fast)x.next=Date.now()+(stopped?900000:60000);
   else if(stopped)x.next=Math.max(x.next,Date.now()+3*DAY);
   return finished(x,unitAmount(lo.executedQty)>0n?'Stop satışı tamamlandı.':'Satış tamamlandı.');
 }
 if(+hi.status===0&&+lo.status===0&&sold===0n){
  if(x.phase!=='protected')writeAuto({...x,phase:'protected',note:'İki satış emri doğrulandı.'});
  if(x.phase!=='protected'){msg('Borsada iki satış emri doğrulandı.');if(lastBlock16.includes(x.symbol+' · ')){lastBlock16='';out('last16','')}}
  out('autoInfo','Satışlar kontrol edildi · '+new Date().toLocaleTimeString('tr-TR'));
  return;
 }
 writeAuto({...x,phase:'review',note:'Satış kısmi, tetiklenmiş veya iptal edilmiş olabilir.'});
 throw Error('Borsadaki satışları hemen kontrol edin.');
}
function depthQuote16(q){
 assert(q.verified,q.reason||'Çift kaynak doğrulaması başarısız.');
 const ask=q.asks?.[0]?.[0],bid=q.bids?.[0]?.[0];
 assert(Number.isFinite(ask)&&Number.isFinite(bid)&&bid>0&&ask>bid,'Defter fiyatı eksik veya geçersiz.');
 for(const [v,ticker,peer] of [[ask,q.ask,q.peerAsk],[bid,q.bid,q.peerBid]]){
  assert(ticker>0&&peer>0&&Math.abs(v/ticker-1)<=.001&&Math.max(v,peer)/Math.min(v,peer)-1<=.003,'Defter fiyatı iki kaynakla uyuşmuyor.');
 }
 return {...q,ask,bid};
}
async function attempt(candidate,j){
 const snapshotAt=Date.now();
 const startRisk=risk19();assert(startRisk.ok,startRisk.reason);
 const {k,day,close}=candidate;
 const pair=k+'_TRY';
 const [info,open]=await Promise.all([tr('common/symbols'),tr('open',{symbol:pair,type:'1'})]);
 assert(Array.isArray(open.list)&&!open.list.length,'Bu paritede mevcut açık emir var.');
 const m=info.list.find(x=>x.symbol===pair);
 assert(m?.spotTradingEnable===1&&m.ocoEnable===1&&m.type===1&&['LIMIT','STOP_LOSS_LIMIT'].every(t=>m.orderTypes.includes(t)),'Parite bağlı satışa uygun değil.');
 const f=Object.fromEntries(m.filters.map(x=>[x.filterType,x]));
 const step=units(f.LOT_SIZE.stepSize),tick=units(f.PRICE_FILTER.tickSize);
 const min=units((f.NOTIONAL||f.MIN_NOTIONAL).minNotional);
 await balances();
 assert(accountOK,'Hesap işlemlere kapalı.');
 if(candidate.fast||candidate.ft)assert(rate12!==null,'TRY komisyon oranları eksik veya yüksek.');
 const fee=rate12;
 await clockCheck();const before=units(free(k));
 const first=depthQuote16(await Pulse.sample(k));
 assert(first.verified&&first.ms<=2500,'İlk fiyat doğrulanamadı.');
 await new Promise(resolve=>setTimeout(resolve,800));
 ensure(j);
 const q=depthQuote16(await Pulse.sample(k));
 assert(q.bookId>first.bookId&&Math.abs(q.ask/first.ask-1)<=.001,'Defter yenilenmedi veya fiyat hızla değişti.');
 assert(q.verified&&q.ms<=2500&&Date.now()-q.ts<=10000&&q.last>0&&Math.abs(q.ask/close-1)<=.005,'Güncel çift kaynak fiyatı veya giriş sapması uygun değil.');
 const price=fix(unitAmount(q.ask)+tick-1n,tick);
 assert(price===unitAmount(q.ask),'Defter fiyatı borsa adımına uymuyor.');
 assert(FTProtect.spread(q.bid,q.ask,candidate.fast?.0006:.001),'Makas filtresi geçilemedi.');
 if(candidate.fast){
  const current=FastBook.latest(k);
  assert(current&&(candidate.ft?canSignal14(k):samples12(k).allow)&&Math.abs(current.ask/q.ask-1)<.0006&&q.ask/q.bid<=1.0006,'Anlık sinyal değişti.');
  const levels=pilot?Pilot17.levels(pilot.id,price,tick,fee):Scalp.levels(price,tick,fee);
  assert(levels.floor<levels.stop&&levels.stop<price&&levels.target>price,'Fiyat adımı uygun değil.');
  assert(+decimal(levels.stop)<q.last&&q.last<+decimal(levels.target)&&levels.floor>=units(f.PRICE_FILTER.minPrice)&&levels.target<=units(f.PRICE_FILTER.maxPrice),'Hedef ve stop fiyat aralığı uygun değil.');
 }
 const cap=capacity(k);
 assert(cap>=min,'Kalan portföy limiti yetersiz.');
 const qty=fix(cap*scale/price,step);
 assert(qty>=11n*step,'Miktar 11 adımdan küçük. Satış dışında fazla bakiye kalabilir.');
 assert(qty>=units(f.LOT_SIZE.minQty)&&qty<=units(f.LOT_SIZE.maxQty)&&qty>=step*2n&&(qty-step)*price*(candidate.local?90n:95n)>=min*scale*100n,'Bakiye güvenli giriş ve çıkış için yetersiz.');
 assert(q.asks?.[0]?.[1]>=Number(qty)/1e8&&q.bids?.[0]?.[1]>=Number(qty)/1e8,'Çift yönlü derinlik yetersiz.');
 ensure(j);
 assert(Math.floor(Date.now()/DAY)*DAY===day&&!last()?.pending&&!uncertain()&&eligible(pair)&&qty*price<=capacity(k)*scale,'Giriş kilitli.');
 assert(active().length<max14(),'Açık pozisyon sınırı dolu.');
 if(candidate.ft){
  const r=risk19();assert(r.ok,r.reason);
  assert(Risk19.fresh(snapshotAt,Date.now(),q.ts,candidate.ft),'Kontrol süresi doldu. Defter ve sinyal yeniden alınacak.');
  const bounds=Pilot17.levels(pilot.id,price,tick,fee);
  Risk19.exitCheck({qty,price,step,min,minQty:units(f.LOT_SIZE.minQty),floor:bounds.floor,fee,remaining:r.remaining});
 }
 if(candidate.ft)assert(canSignal14(k)&&recent14(k).time===candidate.ft,'5 dakikalık giriş doğrulanamadı.');
 const x={phase:'buy',pilotId:pilot?.id,local:!!candidate.local,ftCandle:candidate.ft,fast:!!candidate.fast,started:Date.now(),fee,strategy:pilot?Pilot17.names[pilot.id]+' · OCO':candidate.local?'SampleStrategy · yerel':candidate.ft?'SampleStrategy · OCO':candidate.fast?'Scalping · net hedef %0,12':candidate.ai?'Ridge · '+candidate.ai.score.toFixed(2)+' puan · hedef %'+candidate.ai.target:broad()?'Piyasa teyitli · hedef %6':'Trend · hedef %6',id:makeId(),symbol:pair,qty:decimal(qty),price:decimal(price),next:candidate.local?FTEngine.boundary()+300000:Date.now()+(candidate.fast?60000:DAY)};
 writeAuto(x);
 try{await tr('orders',{symbol:pair,side:'0',type:'1',quantity:x.qty,price:x.price,timeInForce:'3',clientId:x.id})}catch(e){note16(pair+' · Alış · '+problem16(e));msg('Alım yanıtı alınamadı. Tekrar göndermeden kontrol ediliyor.')}
 let b;
 for(let tries=0;tries<4;tries++){
  if(tries)await new Promise(resolve=>setTimeout(resolve,450*tries));
  try{b=await getOrder(x,'','0')}catch(e){if(tries===3)throw e;continue}
  if([2,3,5,6].includes(+b.status))break;
 }
 if([3,5,6].includes(+b.status)&&unitAmount(b.executedQty)===0n)return finished(x,'Limitte tam dolum olmadı. Emir tekrarlanmayacak.');
 assert(+b.status===2&&+b.type===1&&unitAmount(b.executedQty)===qty,'Alım teyit edilemedi.');
 x.phase='filled';x.buyOrder=b.orderId==null?null:String(b.orderId);x.buyValue=decimal(unitAmount(b.executedQuoteQty));writeAuto(x);
 const entry=unitAmount(b.executedQuoteQty)*scale/qty;
 assert(entry>0n&&entry<=price+tick,'Gerçekleşen fiyat doğrulanamadı.');
 let gained=0n;
 for(let tries=0;tries<3;tries++){
  if(tries)await new Promise(resolve=>setTimeout(resolve,500*tries));
  await balances();gained=units(free(k))-before;
  if(gained>=qty*98n/100n)break;
 }
 const sellQty=fix(gained<qty?gained:qty,step);
 assert(gained>=qty*98n/100n,'Beklenen alım bakiyesi doğrulanamadı.');
 if(x.local){
  assert(sellQty>=units(f.LOT_SIZE.minQty)&&sellQty*entry*9n>=min*scale*10n,'Satılabilir miktar düşük.');
  Object.assign(x,{phase:'local14',tick:decimal(tick),sellQty:decimal(sellQty),stop:decimal(fix(entry*9n/10n,tick)),note:'Yerel stop · Borsada bekleyen koruma yok.'});
  managed.add(x.id);writeAuto(x);inspectAt=0;return;
 }
 const {target,stop,floor}=x.pilotId?Pilot17.levels(x.pilotId,entry,tick,fee):candidate.fast?Scalp.levels(entry,tick,fee):{target:fix(entry*BigInt(100+(candidate.ai?.target||6))/100n,tick),stop:fix(entry*97n/100n,tick),floor:fix(entry*96n/100n,tick)};
 assert(sellQty>=units(f.LOT_SIZE.minQty)&&sellQty*floor>=min*scale&&target>entry&&entry>stop&&stop>floor,'Bağlı satış miktarı veya fiyatı uygun değil.');
 Object.assign(x,{phase:'protecting',dust:decimal((gained<qty?gained:qty)-sellQty),sellQty:decimal(sellQty),target:decimal(target),stop:decimal(stop),floor:decimal(floor)});
 writeAuto(x);
 try{await tr('orders/oco',{symbol:pair,side:'1',quantity:x.sellQty,price:x.target,stopPrice:x.stop,stopLimitPrice:x.floor,listClientId:x.id+'g',limitClientId:x.id+'h',stopClientId:x.id+'s'})}catch(e){note16(pair+' · OCO · '+problem16(e));msg('Satış yanıtı alınamadı. İki emir kontrol ediliyor.')}
 await inspectAuto(x);
}
async function reconcileAll(){
 const failed=[];
 for(const x of active()){
  try{await inspectAuto(x)}catch(e){failed.push(x.symbol+' · '+e.message)}
 }
 if(failed.length){
  halt('Yeni alımlar durdu. Binance TR’de kontrol edin. '+failed.join(' / '));
  throw Error(failed.join(' / '));
 }
}
async function cycle(){
 if(busy||cycleBusy||!session||(!running&&!blocked()))return;
 const j=epoch;
 cycleBusy=true;
 try{
  if(blocked()&&Date.now()>=inspectAt){
   await task(reconcileAll,true);
   inspectAt=Date.now()+(localOpen().length?2000:active().some(x=>x.fast)?5000:30000);
  }
  if(!running||j!==epoch||!permitted17()||Date.now()<scanAt)return;
  const risk=risk19();
  if(!risk.ok){out('autoInfo',risk.reason);if(risk.hit||risk.locked)halt(risk.reason);return}
  lastScan16=Date.now();scans16++;scanAt=Date.now()+(ftMode()?4000:fast()?1000:300000);
  if(!accountOK||accountError16){halt(accountError16||'Hesap işlem izni doğrulanamadı.');return}
  if(active().length>=max14()){out('autoInfo','Açık pozisyon sınırı dolu.');return}
  if(uncertain())return;
  let candidates=[];
  if(ftMode()){
   if(!ftLocal()&&trials12().length>=6){out('autoInfo','Saatlik 6 deneme doldu.');return}
   let ready=0;
   for(const k of plan.keys){
    const r=recent14(k);
    if(!r){FTEngine.load(k).catch(e=>note16(k+' · '+problem16(e)));continue}
    ready++;
    if(!eligible(k+'_TRY')||!canSignal14(k)||Date.now()<cooled12.get(k))continue;
    candidates.push({k,ft:r.time,local:ftLocal(),fast:!ftLocal(),day:Math.floor(Date.now()/DAY)*DAY,close:r.close});
    cooled12.set(k,Date.now()+15000);
   }
   if(!candidates.length){out('autoInfo',ready+'/'+plan.keys.length+' seri güncel · 5 dk giriş bekleniyor.');return}
  }else if(fast()){
   if(trials12().length>=6){out('autoInfo','Saatlik 6 scalping denemesi doldu.');return}
   for(const k of plan.keys){
    if(!eligible(k+'_TRY')||Date.now()<cooled12.get(k)||!samples12(k).allow)continue;
    const q=FastBook.latest(k);
    if(q)candidates.push({k,fast:true,day:Math.floor(Date.now()/DAY)*DAY,close:q.ask});
   }
   if(!candidates.length){out('autoInfo','Scalping açık · Yeni sinyal bekleniyor');return}
  }else{
  const universe=broad()?allowed:plan.keys.filter(k=>eligible(k+'_TRY'));
  if(!universe.length){out('autoInfo','Pariteler açık veya beklemede.');return}
  const results=await Promise.allSettled(universe.map(daily));
  if(!running||j!==epoch)return;
  const good=results.filter(v=>v.status==='fulfilled');candidates=good.map(v=>v.value).filter(x=>x?.k&&plan.keys.includes(x.k)&&eligible(x.k+'_TRY'));
  if(broad()&&(good.length!==6||good.filter(v=>v.value?.up).length<3)){out('autoInfo','Piyasa teyidi bekleniyor.');return}
  if(good.length!==universe.length)note16(results.map((r,i)=>r.status==='rejected'?universe[i]+' · '+problem16(r.reason):'').filter(Boolean).join(' / '));
  if(!candidates.length){out('autoInfo',good.length+'/'+universe.length+' parite tarandı · Uygun sinyal yok');return}
  }
  await task(async()=>{
   ensure(j);
   if(blocked())await reconcileAll();
   const reasons=[];
   for(const candidate of candidates){
    if(!running||j!==epoch)break;
    if(active().length>=max14())break;
    if(!plan.keys.includes(candidate.k))continue;
    const pair=candidate.k+'_TRY';
    if(!eligible(pair)||uncertain())continue;
    if(candidate.fast){
     if(trials12().length>=6)break;
     if(!candidate.ft&&!samples12(candidate.k).allow)continue;
     cooled12.set(candidate.k,Date.now()+15000);
    }
    try{await attempt(candidate,j)}
    catch(e){
     if(uncertain()){halt('DURDU · '+pair+' korumasız olabilir. Binance TR’yi kontrol edin.');throw e}
     if(!accountOK){halt('Hesap doğrulanamadı.');throw e}
     reasons.push(candidate.k+' · '+e.message);
    }
   }
   if(reasons.length&&running){note16(reasons.join(' / '));out('autoInfo',reasons.join(' / '))}
  },true);
 }catch(e){halt('Otomatik izleme durdu. '+e.message)}
 finally{cycleBusy=false}
}
el('arm').onclick=()=>el('start17').click();
el('halt').onclick=()=>{halt('Yeni alımlar kapatıldı. Açık pozisyonların satış yönetimi sürer.');status()};
el('verifyAuto').onclick=()=>task(reconcileAll,true);
el('clearAuto').onclick=()=>task(async()=>{
 if(running||!blocked())return;
 const code=prompt('Binance TR’de kapanmış olduğunu kontrol ettiğiniz tek işlemin referansını yazın. Borsa emirleri iptal edilmez.');
 const x=active().find(x=>x.id===code);
 if(x){x.next=Math.max(x.next,Date.now()+3*DAY);finished(x,'Kullanıcı borsada sonuçlandırdı. Otomatik teyit yok.')}
},true);
window.addEventListener('beforeunload',e=>{if(running||localOpen().length||busy&&blocked()){e.preventDefault();e.returnValue=true}});
window.addEventListener('storage',e=>{if([autoKey,recordKey].includes(e.key))status()});
setInterval(cycle,1000);
function clearFills(){
 el('fillRows').replaceChildren();
 out('fees',session?'Seçilen parite için geçmişi getirin.':'Hesap bağlantısı gerekli.');
}
for(const k of allowed)el('pair10').add(new Option(k+'/TRY',k+'_TRY'));
el('pair10').onchange=clearFills;
el('fills').onclick=()=>task(async()=>{
 clearFills();
 const pair=el('pair10').value;
 const {list}=await tr('orders/trades',{symbol:pair,limit:'50'});
 assert(Array.isArray(list)&&list.length<=50,'Geçmiş doğrulanamadı.');
 const fees=new Map(),rows=document.createDocumentFragment();
 for(const t of list.sort((a,b)=>b.time-a.time)){
  const a=t.commissionAsset;
  assert(t.symbol===pair&&/^[A-Z0-9]{1,16}$/.test(a)&&[0,1].includes(+t.isBuyer)&&[0,1].includes(+t.isMaker)&&Number.isFinite(+t.time),'İşlem bilgileri doğrulanamadı.');
  fees.set(a,(fees.get(a)||0n)+units(t.commission));
  const row=document.createElement('tr');
  for(const v of [new Date(+t.time).toLocaleString('tr-TR'),+t.isBuyer?'Alış':'Satış',t.qty,t.price,t.quoteQty,t.commission+' '+a,+t.isMaker?'Maker':'Taker']){
   const cell=document.createElement('td');cell.textContent=v;row.append(cell);
  }
  rows.append(row);
 }
 el('fillRows').append(rows);
 out('fees',list.length?pair+' · '+list.length+' gerçekleşme · Komisyon '+Array.from(fees,([k,v])=>decimal(v)+' '+k).join(' / '):'Bu paritede işlem bulunamadı.');
});
const isAI=()=>el('ml').value==='ridge';
const broad=()=>el('ml').value==='breadth';
el('startConnect').onclick=el('status').onclick=()=>{out('accountInfo','');el('account').showModal()};
el('closeAccount').onclick=()=>el('account').close();
function insights(){
 const up=allowed.filter(k=>dayValid(data[k])&&data[k].trend?.side===1).length;
 const complete=allowed.every(k=>dayValid(data[k]));
 for(const k of allowed){
  const s=data[k],open=ledger()[k+'_TRY'];
  let state='Veri yok',why='Güncel kapanışlar bekleniyor.';
  if(ftMode()){
   const r=recent14(k);
   if(r){state=canSignal14(k)?'Aday':r.exit?'Çıkış':'Bekle';why='5 dk · RSI '+fmt(r.rsi)+' · TEMA '+px(r.tema)}
   else why='Kapalı 5 dk mumları bekleniyor';
  }else if(fast()){
   const signal=samples12(k);state=signal.allow?'Aday':'Bekle';why=signal.reason;
  }else if(dayValid(s)){
   if(s.aiBars!==s.daily){s.aiBars=s.daily;s.estimate=model11(s.daily);s.flip=s.trend.event===1&&Trend7.latest(s.daily.slice(0,-1))?.side===-1&&s.daily.at(-1)[5]>0}
   const m=s.estimate;
   const signal=isAI()?m.allow:s.flip&&(!broad()||complete&&up>=3);
   state=signal?'Aday':'Bekle';
   why=isAI()?m.reason+' · '+fmt(m.score,2)+' puan':(broad()?(complete?up+'/6 yükselişte':'Eksik piyasa verisi')+' · ':'')+(s.flip?'Yeni yükseliş':'Yeni yükseliş yok');
   if(signal&&(!valid(s)||!s.q.verified||s.q.ms>2500||Math.abs(s.q.ask/s.daily.at(-1)[4]-1)>.005)){
    state='Bekle';why+=' · Fiyat teyidi yok';
   }
  }
  const lk=lock14(k+'_TRY');if(lk){state='Mola';why=lk.reason+' · '+clock(lk.until)}
  if(!el('pick'+k).checked){state='Kapalı';why='Plan dışında'}
  if(open&&open.phase!=='closed'){state=open.phase==='local14'&&managed.has(open.id)?'Yerel':open.phase==='protected'?'Açık':'Kontrol';why=open.note||'Borsa emrini kontrol edin.'}
  else if(open?.next>Date.now()){state='Mola';why='Yeni alım en erken '+new Date(open.next).toLocaleString('tr-TR')}
  states16[k]=state+' · '+why;out('signal'+k,state);
  el('signal'+k).className=state==='Aday'||state==='Açık'?'up':state==='Kontrol'?'down':'';
  if(selected===k)out('insight',state+' · '+why);
 }
}
el('ml').onchange=()=>{watch14();out('stop12',ftLocal()?'−%10':(fast()||ftMode())?'−%0,35':'−%3');out('goal',ftLocal()?'%4 → %2 → %1':(fast()||ftMode())?'≈ net %0,12':isAI()?'+%4':'+%6');el('warning').hidden=!isAI();insights()};
window.addEventListener('pair11',insights);
Lab15.init(()=>({keys:markets13(),budget:Number(proposal().total)/1e8,slots:Math.min(max14(),markets13().length),busy:running||blocked(),filters:async()=>(await tr("common/symbols")).list}));
el('live17').checked=false;configure();setInterval(paint13,500);setInterval(report16,1000);
setInterval(()=>{if(session&&!busy&&!cycleBusy&&Date.now()-cashAt>14000)task(balances)},15000);
el('ml').onchange();setInterval(insights,1000);render12();setInterval(render12,500);
status();restore();update();setInterval(update,8000);
update18();
Archive18.connect(()=>{
 const p=proposal();
 return {active:!!pilot,busy:busy||cycleBusy||running||!el('cancel15').hidden,keys:p.keys,config:{budget:Number(p.total)/1e8,slots:Math.min(2,p.keys.length,max14()),fee:Math.max(.0015,rate12??0),slip:.0005},
 rules:async()=>(await tr('common/symbols')).list,display:result17,problem:problem16,warning:v=>{backgroundError=v;update18()}};
});
})();
