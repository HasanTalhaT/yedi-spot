"""Build the long-only reference fixture from Freqtrade's original SampleStrategy."""
import json
import math
import random
import runpy
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import freqtrade
import pandas as pd
import requests

ROOT = Path(__file__).resolve().parent
SAMPLE = ROOT.parent / 'freq14/freqtrade/templates/sample_strategy.py'
INTERVAL = 300_000
N = 1000
COINS = ('BTC','ETH','SOL','XRP','BNB','DOGE')


def download(k, end):
    r = requests.get('https://api.binance.me/api/v1/klines',
                     params=dict(symbol=k+'TRY', interval='5m', limit=N, endTime=end),
                     timeout=15)
    r.raise_for_status()
    data = r.json()
    if not isinstance(data, list) or len(data) != N:
        raise ValueError(f'{k}: expected {N} candles')
    rows = []
    for i, row in enumerate(data):
        t = end + 1 - (N-i)*INTERVAL
        if row[0] != t or row[6] != t + INTERVAL - 1:
            raise ValueError(f'{k}: missing or misaligned candle at {t}')
        o,h,l,c,v = map(float,row[1:6])
        if not (all(map(math.isfinite,(o,h,l,c,v))) and v >= 0 and
                0 < l <= min(o,c) <= max(o,c) <= h):
            raise ValueError(f'{k}: invalid OHLCV at {t}')
        rows.append([t,o,h,l,c,v])
    return k, rows


def synthetic(seed):
    rng = random.Random(seed)
    rows = []
    close = 100.
    for i in range(N):
        o = close
        close *= math.exp(rng.gauss(0,.01))
        rows.append([1_704_067_200_000 + INTERVAL*i, o, max(o,close)+.1,
                     min(o,close)-.1, close, 1.])
    return rows


def evaluate(strategy, k, rows):
    df = pd.DataFrame(rows,columns=['date','open','high','low','close','volume'])
    df['date'] = pd.to_datetime(df.date,unit='ms',utc=True)
    metadata = {'pair': k+'/TRY'}
    df = strategy.populate_indicators(df,metadata)
    df = strategy.populate_entry_trend(df,metadata)
    df = strategy.populate_exit_trend(df,metadata)
    fields = ['rsi','tema','bb_middleband','enter_long','exit_long']
    ref = [[*[None if pd.isna(x) else float(x) for x in (r,t,m)],bool(e==1),bool(z==1)]
           for r,t,m,e,z in df[fields].itertuples(index=False,name=None)]
    if len(ref) != len(rows):
        raise ValueError('Length mismatch')
    return dict(k=k,rows=rows,ref=ref)


def counts(f):
    return [sum(r[i] for r in f['ref']) for i in (3,4)]


def main():
    if freqtrade.__version__ != '2026.11':
        raise RuntimeError('Install freqtrade==2026.11')
    strategy = runpy.run_path(str(SAMPLE))['SampleStrategy']({})
    if strategy.timeframe != '5m':
        raise ValueError('Unexpected timeframe')
    end = int(time.time()//300)*INTERVAL - 1
    print('Closed through UTC',pd.to_datetime(end,unit='ms',utc=True))
    with ThreadPoolExecutor(3) as pool:
        fixtures = [evaluate(strategy,k,rows)
                    for k,rows in pool.map(lambda coin: download(coin,end),COINS)]
    if not all(any(counts(f)[i] for f in fixtures) for i in (0,1)):
        for seed in range(100):
            extra = evaluate(strategy,'SYNTH',synthetic(seed))
            if all(counts(extra)):
                print('Synthetic seed',seed)
                fixtures.append(extra)
                break
        else:
            raise ValueError('No synthetic crossover')
    for f in fixtures:
        print(f['k'],len(f['rows']),*counts(f))
    (ROOT/'reference14.json').write_text(json.dumps(fixtures,separators=(',',':'),allow_nan=False),
                                         encoding='utf-8')


if __name__ == '__main__':
    sys.dont_write_bytecode = True
    main()
