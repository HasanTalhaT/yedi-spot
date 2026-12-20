from playwright.sync_api import sync_playwright
import time,subprocess
proc=subprocess.Popen(['./test20-local'])
time.sleep(.4)
try:
 with sync_playwright() as p:
  b=p.chromium.launch(executable_path='/usr/bin/chromium',args=['--no-sandbox'])
  a=b.new_page(viewport={'width':1260,'height':830});a.set_default_timeout(16000)
  errors=[]
  a.on('pageerror',lambda e:errors.append(str(e)))
  a.goto('http://127.0.0.1:18749/')
  a.wait_for_timeout(4300)
  print(a.inner_text('body')[:800],errors,flush=True)
  a.screenshot(path='../home20.png')
  assert not a.locator('#motion20,.brand18').count()
  assert 'Binance TR' not in a.inner_text('body')
  for key in ['explain20','allCash13','check16','accountState']:assert not a.is_visible('#'+key)
  a.click('#status');a.wait_for_selector('#account:visible');a.click('#closeAccount')
  a.click('a[href="#tests"]')
  a.wait_for_selector('#runs18 details, #alert18:visible',timeout=180000)
  print(a.inner_text('body')[:650],errors,flush=True)
  a.screenshot(path='../tests20.png')
  a.select_option('#period20','data20')
  a.click('[data-case="stress"]')
  a.locator('#ranking20 button').filter(has_text='Akış').click()
  assert '42 kapanış' in a.inner_text('#focus20')
  assert not errors and a.locator('#runs18 details').count()
  a.reload();a.wait_for_selector('#runs18 details')
  a.click('#prior18 summary >> nth=0');a.wait_for_selector('#previous18 details')
  with a.expect_download() as dl:a.click('#export18')
  dl.value.save_as('../saved20.json')
  for section in ['markets','orders','plan']:
   a.click('a[href="#'+section+'"]');a.wait_for_selector('#'+section+':visible')
   a.screenshot(path='../'+section+'20.png')
  assert not errors
  print('PASS',flush=True)
finally:proc.terminate();proc.wait()
