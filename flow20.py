from playwright.sync_api import sync_playwright
from urllib.parse import parse_qs
import time,subprocess,json,hmac,hashlib
proc=subprocess.Popen(['./test20-local'])
time.sleep(.3)
try:
 with sync_playwright() as p:
  b=p.chromium.launch(executable_path='/usr/bin/chromium',args=['--no-sandbox'])
  a=b.new_page(viewport={'width':1260,'height':870});a.set_default_timeout(6000)
  errors=[];orders=[];fault=False
  a.on('pageerror',lambda e:errors.append(str(e)))
  a.on('console',lambda m: print('error',m.text[:160]) if m.type=='error' else None)
  a.on('dialog',lambda d:d.accept())
  data=json.load(open('symbols15.json'))['data']
  coins='BTC ETH SOL XRP BNB DOGE'.split()
  template=next(t for t in data['list'] if t['symbol']=='BTC_TRY')
  data['list']=[dict(template,symbol=k+'_TRY') for k in coins]
  sold=False
  def mock(route):
   x=route.request.post_data_json
   op=x['Path']
   if op=='common/time':return route.fulfill(json={'code':0,'timestamp':int(time.time()*1000)})
   if op!='common/symbols':
    q,s=x['Params'].split('&signature=')
    assert hmac.new(b'dummy-secret-0123456789',q.encode(),hashlib.sha256).hexdigest()==s
    args={k:v[0] for k,v in parse_qs(q).items()}
   if op=='account/spot':d={'accountAssets':[{'asset':'TRY','free':str(round(500-98.4*sum(1 for o in orders if o['side']=='0')+(95.52 if sold else 0),6)),'locked':'10.00'}]+[{'asset':k,'free':'0.0004093850000000' if any(o['symbol']==k+'_TRY' for o in orders) else '0'} for k in coins],'canTrade':1,'fiatMakerCommission':'0.0015','fiatTakerCommission':'0.0015'}
   elif op=='common/symbols':d=data
   elif op=='open':d={'list':[]}
   elif op=='orders/trades' and 'orderId' in args:
    buy=args['orderId'].endswith('78')
    d={'list':[dict(symbol=args['symbol'],tradeId='15',orderId=args['orderId'],commissionAsset='ETH' if buy else 'TRY',commission='0.000000615' if buy else '0.143496',qty='0.00041' if buy else '0.0004',quoteQty='98.4' if buy else '95.664',isBuyer=int(buy),time=int(time.time()*1000))]}
   elif op=='orders/trades':d={'list':[dict(symbol=args['symbol'],commissionAsset='TRY',commission='0.11',price='2',qty='55',quoteQty='110',isBuyer=1,isMaker=0,time='1572920872276')]}
   elif op=='orders':
    assert args['symbol'] in [k+'_TRY' for k in coins] and args['type']=='1' and args['timeInForce']=='3' and args['quantity']=='0.00041' and args['price']=='240000'
    orders.append(args)
    return route.abort()
   elif op=='orders/oco':
    assert args['quantity']=='0.0004' and args['side']=='1' and args['price']=='241011' and args['stopPrice']=='239160' and args['stopLimitPrice']=='238440'
    orders.append(args)
    if fault:return route.abort()
    d={'orderId':'123456789012345679'}
   elif op=='orders/detail':
    cid=args['clientId']
    pair=next(o['symbol'] for o in orders if cid.startswith(o.get('clientId','~')))
    if len(cid)==26:
     d={'orderId':'123456789012345678','clientId':cid,'symbol':pair,'side':0,'type':1,'status':2,'executedQty':'0.00041','executedQuoteQty':'98.4'}
    else:
     if fault:return route.abort()
     hi=cid.endswith('h')
     d={'orderId':'123456789012345679','clientId':cid,'symbol':pair,'side':1,'type':1 if hi else 4,'status':0,'executedQty':'0','origQty':'0.0004','price':241011 if hi else 238440,'stopPrice':239160,'orderListId':543}
     if sold and pair=='ETH_TRY':d.update(status=3 if hi else 2,executedQty='0' if hi else '0.0004')
   else:raise AssertionError(op)
   route.fulfill(json={'code':0,'data':d})
  a.route('**/tr',mock)
  a.route('**/bars15.js',lambda route:route.fulfill(content_type='text/javascript',body='const Bars15={load:async()=>({})}'))
  a.goto('http://127.0.0.1:18749/')
  a.click('#status');a.fill('#key','dummy-key-123456');a.fill('#secret','dummy-secret-0123456789');a.click('#connect')
  a.wait_for_selector('#account',state='hidden')
  a.check('#live17')
  a.evaluate("""()=>{
   Bars15.load=async()=>({});
   const m={net:10,ddPct:1,returnPct:2,closed:25,open:0,wins:20,grossProfit:13,grossLoss:3};
   const row={id:'base',train:m,test:m,stress:m,lag:m,halves:[m,m]};
   window.Worker=class{postMessage(){setTimeout(()=>this.onmessage({data:{end:Date.now()-2000,pass:window.allow17===true,pick:'base',rows:[row]}}),50)}terminate(){}};
   FTEngine.latest=()=>({time:Date.now()-Date.now()%300000-300000,close:240000,entry:true,exit:false,rows:[[]],signals:[{entry:true,exit:false}]});
   window.FastBook={source:()=>'test',latest:()=>({ts:Date.now(),bid:239999,ask:240000,bids:[[239999,1]],imbalance:.34}),history:()=>[]};
   window.Pulse={...window.Pulse,sample:async()=>({verified:true,source:'Binance TR + OKX TR',change:1,volume:10000000,imbalance:0,peerAsk:240000,peerBid:239999,ms:10,ts:Date.now(),last:240000,bid:239989,ask:239990,bookId:Date.now(),bids:[[239999,1]],asks:[[240000,1]]})};
  }""")
  a.click('#start17');a.wait_for_timeout(2300)
  a.click('#explain20');a.wait_for_selector('#reason20:visible');a.click('#explain20')
  print('fail gate',a.inner_text('#pilot17'),len(orders),errors,flush=True)
  assert not orders and 'beklemede' in a.inner_text('#title17')
  a.click('#start17');a.check('#live17');a.evaluate('window.allow17=true');a.click('#start17')
  a.wait_for_timeout(12500)
  print('pass gate',a.inner_text('#pilot17'),a.inner_text('#last16'),a.inner_text('#portfolio'),a.inner_text('#autoInfo'),a.inner_text('#msg'),len(orders),errors,flush=True)
  assert len(orders)==4 and not errors
  a.click('#start17');a.wait_for_timeout(1600)
  assert len(orders)==4 and not a.is_checked('#live17') and a.inner_text('#start17')=='Başlat'
  print('PASS')
finally:proc.terminate();proc.wait()
