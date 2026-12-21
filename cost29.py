import csv
rows=list(csv.DictReader(open('final29.csv')))
assert len(rows)==480
with open('cost29.csv','w') as f:
 w=csv.writer(f)
 w.writerow('period,mode,minutes,observations,gross_pct,zero_fee_5bp_slip,fee_5bp_5bp_slip,fee_10bp_5bp_slip,fee_15bp_5bp_slip,fee_30bp_15bp_slip'.split(','))
 for period in ['early','late']:
  for m in range(10):
   for t in [1,5,15,60]:
    r=[x for x in rows if x['period']==period and int(x['mode'])==m and int(x['minutes'])==t]
    n=sum(int(x['n']) for x in r)
    avg=lambda k:sum(int(x['n'])*float(x[k] or 0) for x in r)/n
    g=avg('gross_pct')
    vs=[(100+g)*(1-slip)/(1+slip)*(1-fee)**2-100 for fee,slip in [(0,.0005),(.0005,.0005),(.001,.0005),(.0015,.0005),(.003,.0015)]]
    assert abs(vs[-2]-avg('mean_pct'))<1e-7 and abs(vs[-1]-avg('stress_pct'))<1e-7
    w.writerow([period,m,t,n,round(g,6)]+[round(v,6)for v in vs])
a=list(csv.reader(open('cost29.csv')))[1:]
for k in range(4,10):print(k,sum(float(x[k])>0 for x in a),max(float(x[k]) for x in a))
