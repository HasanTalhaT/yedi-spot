import numpy as np,pandas as pd,glob,collections
a=collections.defaultdict(list)
for c in 'BTC ETH SOL XRP BNB DOGE'.split():
 paths=sorted(glob.glob('archive31/'+c+'TRY-1m-2025-0*.zip'))
 assert len(paths)==9
 d=pd.concat([pd.read_csv(p,header=None,usecols=range(6)) for p in paths],ignore_index=True)
 t,o,h,l,x,v=[d[k] for k in range(6)]
 print(c,len(t),t.diff().ne(60000000).sum(),flush=True)
 for w in [5,15,60]:
  r=x/x.shift(w)-1
  for side in [-1,1]:
   for limit in [0.015,0.025,0.04,0.06]:
    for rev in [0,1]:
     ok=(side*r>=limit)&(v>0)
     if rev:ok=ok.shift(1)&(x>h.shift(1))&(v>0)
     i=np.where(ok&(v.shift(-1)>0))[0]
     for life in [15,60,180]:
      s=-1;result=[]
      for j in i:
       if j<s or j+1+life>=len(t):continue
       result.append((o.iat[j+1+life]/o.iat[j+1]-1)*100-.4)
       s=j+life+1
      a[w,side,limit,rev,life]+=result
for key,rr in sorted(a.items(),key=lambda p:-sum(p[1])):
 if len(rr)>15 and sum(rr)>0:print(key,len(rr),round(sum(rr),1),round(np.median(rr),2),round(sum(rr)-sum(sorted(rr)[-3:]),1))
