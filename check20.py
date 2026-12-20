from playwright.sync_api import sync_playwright
import subprocess,time,json
proc=subprocess.Popen(['./test20-local'])
time.sleep(.45)
try:
 with sync_playwright() as p:
  b=p.chromium.launch(executable_path='/usr/bin/chromium',args=['--no-sandbox'])
  a=b.new_page(viewport={'width':1260,'height':1250});a.set_default_timeout(18000)
  errors=[];ops=[];mode='read'
  a.on('pageerror',lambda e:errors.append(str(e)))
  def mock(route):
   op=route.request.post_data_json['Path'];ops.append(op)
   if op=='common/time':return route.fulfill(json={'code':0,'timestamp':int(time.time()*1000)})
   if op=='common/symbols':return route.fulfill(json=json.load(open('symbols15.json')))
   if op=='account/spot':
    if mode=='fault':return route.fulfill(json={'code':-2015})
    d={'accountAssets':[{'asset':'TRY','free':'500','locked':'0'}],'canTrade':'0' if mode=='read' else '1','fiatMakerCommission':'0.0015','fiatTakerCommission':'0.004' if mode=='fee' else '0.0015'}
   elif op=='open':d={'list':[]}
   else: raise AssertionError(op)
   route.fulfill(json={'code':0,'data':d})
  a.route('**/tr',mock)
  a.goto('http://127.0.0.1:18749/')
  a.click('#status');a.fill('#key','test-key-123456');a.fill('#secret','test-secret-0123456789');a.click('#connect')
  a.wait_for_selector('#check16:enabled')
  a.check('#live17');a.wait_for_selector('#alert18:visible');assert 'izni' in a.inner_text('#alert18')
  assert a.is_disabled('#arm') and 'izni' in a.inner_text('#state16')
  for mode in ['fee','fault','normal']:
   a.click('#check16');a.wait_for_selector('#check16:enabled',timeout=40000)
   print(mode,a.inner_text('#state16'),a.inner_text('#test16')[:350],flush=True)
   assert a.is_enabled('#arm')==(mode=='normal')
   if mode=='fault':a.wait_for_timeout(1100);assert '2015' in a.inner_text('#alert18')
  a.fill('#budget13','500,01');assert a.is_disabled('#arm')
  a.click('#allCash13');assert a.is_enabled('#arm')
  a.uncheck('#live17');a.context.set_offline(True);a.wait_for_selector('#alert18:visible');assert 'İnternet' in a.inner_text('#alert18');a.context.set_offline(False);a.check('#live17')
  a.locator('#automation').screenshot(path='../panel18.png')
  a.on('dialog',lambda d:d.dismiss())
  a.click('#start17');a.wait_for_selector('#start17:enabled')
  assert a.is_hidden('#halt') and set(ops)<={'common/time','common/symbols','account/spot','open'} and not errors
  print('PASS',len(ops))
finally:proc.terminate();proc.wait()
