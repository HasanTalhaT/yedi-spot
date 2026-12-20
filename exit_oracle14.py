"""Generate fixed, local Freqtrade spot-long exit fixtures. No exchange access."""
import json
import sys
from collections import Counter
from datetime import datetime, timedelta, timezone
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent / "freq14"
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT))
import freqtrade
from freqtrade.persistence import Trade
from freqtrade.resolvers import StrategyResolver
from freqtrade.strategy import IStrategy
from freqtrade.templates.sample_strategy import SampleStrategy

assert Path(freqtrade.__file__).resolve().is_relative_to(ROOT)
assert freqtrade.__version__ == "2026.11"
strategy = StrategyResolver._normalize_attributes(SampleStrategy(config={"dry_run": True}))
assert strategy.minimal_roi == {0: .04, 30: .02, 60: .01}
assert strategy.stoploss == -.10
FEE = .0015
OPENED = datetime(2025, 1, 1, tzinfo=timezone.utc)


def trade(entry):
    position = Trade(pair="BTC/TRY", stake_amount=entry, amount=1.0,
                     open_date=OPENED, fee_open=FEE, fee_close=FEE, exchange="binance",
                     open_rate=entry, is_short=False, leverage=1.0,
                     price_precision=8, precision_mode=2, precision_mode_price=2)
    position.adjust_min_max_rates(entry, entry)
    return position


def check(age, entry, price, exit_signal, enter):
    exits = IStrategy.should_exit(strategy, trade(entry), price,
                                OPENED + timedelta(minutes=age),
                                enter=enter, exit_=exit_signal)
    reason = exits[0].exit_type.value if exits else None
    return dict(age=age, entry=entry, price=price, exit=exit_signal,
                enter=enter, fee=FEE, reason=reason)


def generate():
    for entry in (100., 3.75, 2_500_000.):
        position = trade(entry)
        # Include equal thresholds, plus prices just below and above each one.
        prices = {entry, entry * 1.015, entry * 1.03, entry * 1.06}
        for offset in (-1e-7, 0, 1e-7):
            prices.add(round(entry*(.90+offset), 8))
            for roi in strategy.minimal_roi.values():
                prices.add(round(position.calc_close_rate_for_roi(roi+offset), 8))
        for age, price, exit_signal, enter in product(
                (0, 29, 30, 31, 59, 60, 61, 1440), sorted(prices),
                (False, True), (False, True)):
            yield check(age, entry, price, exit_signal, enter)


if __name__ == "__main__":
    cases = list(generate())
    totals = Counter(c["reason"] for c in cases)
    assert set(totals) == {None, "exit_signal", "roi", "stop_loss"}
    (HERE / "exit_cases14.json").write_text(
        "[\n" + ",\n".join(json.dumps(c, allow_nan=False) for c in cases) + "\n]\n",
        encoding="utf-8")
    print(freqtrade.__version__, len(cases), totals)
