import urllib.request as u,hashlib,concurrent.futures as cf,sys,pathlib,time
pathlib.Path("archive31").mkdir(exist_ok=True)
def fetch(key):
 p=pathlib.Path("archive31/"+key+".zip")
 if p.exists():return
 c=key.split('-')[0]
 url=f"https://data.binance.vision/data/spot/monthly/klines/{c}/1m/{key}.zip"
 for i in range(3):
  try:
   h=u.urlopen(url+'.CHECKSUM',timeout=18).read().split()[0].decode()
   b=u.urlopen(url,timeout=24).read()
   assert hashlib.sha256(b).hexdigest()==h
   p.write_bytes(b);return
  except Exception as e:
   if i==2:print(key,str(e),flush=True)
   time.sleep(1)
with cf.ThreadPoolExecutor(5) as pool:list(pool.map(fetch,[f'{c}TRY-1m-{y}-{m:02}' for y in sys.argv[1:] for m in range(1,5 if y=='2026' else 13) for c in 'BTC ETH SOL XRP BNB DOGE'.split()]))
