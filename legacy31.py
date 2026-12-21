import subprocess,json,concurrent.futures,time,pathlib
pathlib.Path("data").mkdir(exist_ok=True)
pathlib.Path("data/end").write_text("1797798540000\n")
def get(z):
 c,i=z
 p=pathlib.Path(f'data/{c}-{i}.json')
 end=1797798540000-i*60000000
 for _ in range(4):
  try:
   a=subprocess.check_output(['curl','-fsSL','--max-time','15',f'https://api.binance.me/api/v1/klines?symbol={c}TRY&interval=1m&limit=1000&endTime={end-1}'])
   rows=json.loads(a)
   assert len(rows)==1000 and rows[-1][0]==end-60000
   p.write_bytes(a);return
  except Exception:time.sleep(2)
 print('failed',z,flush=True)
with concurrent.futures.ThreadPoolExecutor(4) as ex:list(ex.map(get,[(c,i)for i in range(315)for c in 'BTC ETH SOL BNB XRP DOGE'.split()]))
