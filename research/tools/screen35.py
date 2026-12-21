"""Development only. Conditional forward returns, independent per symbol."""
import zipfile,csv,statistics,sys
from collections import defaultdict
from pathlib import Path
from itertools import product
out=defaultdict(list)
for sym in 'BTC ETH SOL XRP BNB DOGE'.split():
 for year in [2024,2025]:
  c=[];o=[];v=[];t=[]
  for m in range(1,13):
   p=Path(f'archive31/{sym}TRY-1m-{year}-{m:02}.zip')
   with zipfile.ZipFile(p) as z:
    for line in z.open(z.namelist()[0]):
     x=line.split(b',')
     o.append(float(x[1]));c.append(float(x[4]));v.append(float(x[5]));t.append(int(x[0])//(1000 if year>=2025 else 1))
  assert all(y-x==60000 for x,y in zip(t,t[1:]))
  for w in (1,5,15):
   last={}
   for i in range(119,len(c)-62):
    r=c[i]/c[i-w]-1
    if abs(r)<.01999999 or min(v[i],v[i+1])<=0:continue
    if sum(x>0 for x in v[i-20:i])<15:continue
    for threshold in (2,3,4,5):
     if abs(r)*100<threshold:continue
     k=(w,threshold,'rise' if r>0 else 'fall')
     if i-last.get(k,-100)<60:continue
     last[k]=i
     for h in [5,15,60]:
      j=i+h+1
      while j<len(c) and v[j]<=0:j+=1
      if j>=len(c): continue
      out[k+(h,year)].append((sym,100*(o[j]/o[i+1]*(.9985**2)*.9995/1.0005-1)))
a=csv.writer(sys.stdout,lineterminator="\n");a.writerow(['lookback','pct','move','hold','year','events','avg_pct','median_pct','positive_assets','avg_ex_best'])
for k,x in sorted(out.items()):
 vals=[y for s,y in x]
 a.writerow([*k,len(vals),round(statistics.mean(vals),4),round(statistics.median(vals),4),sum(sum(y for s,y in x if s==sym)>0 for sym in set(s for s,y in x)),round((sum(vals)-max(vals))/max(len(vals)-1,1),4)])
