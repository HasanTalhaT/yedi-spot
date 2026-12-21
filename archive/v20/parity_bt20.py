"""Offline replay comparison for Freqtrade 2026.11 and the Yedi20 sample profile."""
import json
from pathlib import Path
import socket
import subprocess
import sys
from unittest.mock import MagicMock, patch

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent / "freq14"
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT))
import pandas as pd
import freqtrade
from freqtrade.enums import RunMode, TradingMode, MarginMode, CandleType
from freqtrade.optimize.backtesting import Backtesting
from freqtrade.exchange import Exchange

assert Path(freqtrade.__file__).resolve().is_relative_to(ROOT)
assert freqtrade.__version__ == "2026.11"
FEE = .0015


def replay(sample):
    coin = sample["k"]
    pair = coin + "/TRY"
    config = json.loads((ROOT / "config_examples/config_binance.example.json").read_text())
    config.update(exchange=dict(name="binance",pair_whitelist=[pair],pair_blacklist=[]),
                  strategy="SampleStrategy", strategy_path=str(ROOT/"freqtrade/templates"),
                  user_data_dir=HERE, datadir=HERE, runmode=RunMode.BACKTEST,
                  dry_run=True, dry_run_wallet=100000., stake_currency="TRY", stake_amount=1000.,
                  max_open_trades=1, fee=FEE, trading_mode=TradingMode.SPOT,
                  margin_mode=MarginMode.NONE, candle_type_def=CandleType.SPOT)
    exchange = MagicMock(spec=Exchange)
    exchange.name = "Binance"
    exchange.get_liquidation_price.return_value = None
    exchange.margin_mode = MarginMode.NONE
    exchange.trading_mode = TradingMode.SPOT
    exchange.id = "binance"
    exchange.markets = {pair:dict(symbol=pair,base=coin,quote='TRY',spot=True,active=True)}
    exchange.get_markets.return_value = exchange.markets
    exchange.market_is_tradable.return_value = True
    exchange.get_pair_base_currency.return_value = coin
    exchange.get_pair_quote_currency.return_value = 'TRY'
    exchange.precisionMode = exchange.precision_mode_price = 2
    exchange.get_precision_price.return_value = 10
    exchange.get_precision_amount.return_value = 12
    exchange.get_contract_size.return_value = 1.
    exchange.get_min_pair_stake_amount.return_value = 0.
    exchange.get_max_pair_stake_amount.return_value = 100000.
    exchange.get_max_leverage.return_value = 1.
    exchange.get_fee.return_value = FEE
    exchange.get_option.return_value = False
    bt = Backtesting(config, exchange)
    bt._set_strategy(bt.strategylist[0])
    assert bt.required_startup == 200
    bars = pd.DataFrame(sample["rows"],columns=["date","open","high","low","close","volume"])
    bars["date"] = pd.to_datetime(bars.date,unit="ms",utc=True)
    assert len(bars)==1000
    data = bt.strategy.advise_all_indicators({pair:bars})
    result = bt.backtest(data, bars.date.iloc[200].to_pydatetime(), bars.date.iloc[-1].to_pydatetime())
    return [dict(start=int(r.open_date.timestamp()*1000),end=int(r.close_date.timestamp()*1000),
                 entry=r.open_rate,exit=r.close_rate,reason=r.exit_reason,pnl=r.profit_ratio)
            for r in result["results"].itertuples()]


if __name__ == "__main__":
    refs = json.loads((HERE/"reference14.json").read_text())
    js = subprocess.check_output(["node","-e","""
      const bt = require('./Yedi20/backtest.js'), e = require('./Yedi20/engine.js');
      console.log(JSON.stringify(require('./reference14.json').map(({rows})=>
        bt.run(rows,e.series(rows),{profile:'sample',fee:.0015}).trades)));
    """],cwd=HERE)
    from collections import Counter
    reasons = Counter()
    maxprice = maxratio = 0.
    with patch.object(socket.socket,"connect",side_effect=AssertionError("offline only")):
        for sample,actual in zip(refs,json.loads(js),strict=True):
            expected = replay(sample)
            print(sample["k"],len(expected),len(actual))
            for a,b in zip(expected,actual,strict=True):
                for key in ("start", "end", "reason"):
                    assert a[key] == b[key], (sample["k"],key,a,b)
                reasons[a["reason"]] += 1
                maxprice = max(maxprice, abs(a["entry"]-b["entry"]), abs(a["exit"]-b["exit"]))
                maxratio = max(maxratio, abs(a["pnl"]-b["pnl"]))
    print("reasons", reasons, "max absolute error, price and pnl ratio", maxprice, maxratio)
    assert sum(reasons.values()) > 0 and maxprice < 1e-8 and maxratio < 1e-8
