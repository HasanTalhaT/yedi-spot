// SPDX-License-Identifier: GPL-3.0-only
// Modified JavaScript port for Yedi14 of spot long logic by Freqtrade contributors.
// https://github.com/freqtrade/freqtrade/blob/2026.11/freqtrade/optimize/backtesting.py
// https://github.com/freqtrade/freqtrade/blob/2026.11/freqtrade/strategy/interface.py
// https://github.com/freqtrade/freqtrade/blob/2026.11/freqtrade/persistence/trade_model.py
// https://github.com/freqtrade/freqtrade/blob/2026.11/freqtrade/templates/sample_strategy.py
// See COPYING. Single-pair simulation only. The OCO model is a Yedi extension.
const FTBacktest = (() => {
  'use strict';
  const step = 300000, startup = 200;
  const common = 'İlk 200 mum ısınma içindir. Sinyal bir sonraki 5 dakikalık mum açılışında işlenir. Son mumda yeni alım yok. Tek spot pozisyon. Fiyat adımı, derinlik, gecikme ve kısmi dolum modellenmez. ';
  const assumptions = Object.freeze({
    sample: common + 'Öncelik çıkış sinyali, %10 stop ve net getiri eşiği sırasındadır. Eşik 0, 30 ve 60. dakikalarda sırasıyla %4, %2 ve %1. Alış maliyetine komisyon eklenir, satıştan düşülür. Kalan pozisyon son açılışta kapatılır.',
    oco: common + 'Giriş SampleStrategy sinyaliyle yapılır. Satış sinyali kullanılmaz. Her iki işlemden komisyon düşülür. Net hedef %0,12. Stop −%0,35, limit −%0,65. Aynı mumda iki seviyeye de dokunulursa önce stop varsayılır. Limit altına düşüşte geri dönüş doğrulanana kadar satış bekler. Açık pozisyon sonuçtan hariçtir.'
  });

  // Backtesting._get_close_rate_for_roi, _get_close_rate_for_stoploss
  // and IStrategy.should_exit, reduced to the unmodified long SampleStrategy.
  function sampleExit(p, t, o, h, l, s, factor) {
    if (s.exit && !s.entry) return [o, 'exit_signal'];
    const stop = p.entry * .9;
    if (l <= stop) return [stop > h ? o : stop, 'stop_loss'];
    const minutes = (t - p.start) / 60000;
    const [threshold, roi] = minutes >= 60 ? [60, .01] : minutes >= 30 ? [30, .02] : [0, .04];
    if (round8(h / p.entry * factor - 1) <= roi) return;
    const target = p.entry * (1 + roi) / factor;
    if (minutes > 0 && minutes === threshold && o > target) return [o, 'roi'];
    return [Math.min(h, Math.max(l, target)), 'roi'];
  }

  function ocoExit(p, o, h, l, c, volume, factor) {
    if (!volume) return;
    const floor = p.entry * .9935;
    // Once triggered the target is cancelled. Never book a sale below limit.
    if (p.triggered) return h >= floor ? [floor, 'stop_limit'] : undefined;
    const stop = p.entry * .9965;
    const target = p.entry * 1.0012 / factor;
    if (o >= target) return [target, 'target'];
    if (l <= stop) {
      p.triggered = true;
      // A high earlier in the same bar need not indicate a recovery.
      if (l < floor) {
        if (c >= floor || (o < floor && h >= floor)) return [floor, 'stop_limit'];
        return;
      }
      return [Math.min(stop, o), 'stop_limit'];
    }
    if (h >= target) return [target, 'target'];
  }

  function round8(n) {
    return Number(n.toFixed(8));
  }

  function run(rows, signals, {profile = 'sample', fee = .0015} = {}) {
    if (!Array.isArray(rows) || !Array.isArray(signals) || signals.length !== rows.length)
      throw new TypeError('Mum ve sinyal sayısı eşleşmeli.');
    if (!['sample','oco'].includes(profile) || !Number.isFinite(fee) || fee < 0 || fee >= 1)
      throw new RangeError('Geçersiz profil veya ücret.');
    const sample = profile === 'sample';
    const factor = sample ? (1 - fee) / (1 + fee) : (1 - fee) ** 2;
    const trades = [];
    let p = null;
    for (let i = 0; i < rows.length; i++) {
      const [t,o,h,l,c,v] = rows[i];
      if (!Number.isSafeInteger(t) || t < 0 || t % step || (i && t !== rows[i-1][0] + step)
          || ![o,h,l,c,v].every(Number.isFinite) || v < 0
          || !(l > 0 && l <= Math.min(o,c) && Math.max(o,c) <= h))
        throw new RangeError('Geçersiz veya eksik 5 dakikalık mum ' + i);
      const signal = signals[i];
      if (!signal || ![signal.entry,signal.exit].every(x => typeof x === 'boolean' || x === 0 || x === 1))
        throw new TypeError('Sinyal biçimi geçersiz ' + i);
      if (i <= startup) continue;
      const s = signals[i-1], last = i === rows.length - 1;
      if (!p && !last && s.entry && !s.exit && (sample || v > 0))
        p = {start:t, entry:o, triggered:false};
      if (!p) continue;
      let fill = sample ? sampleExit(p,t,o,h,l,s,factor) : ocoExit(p,o,h,l,c,v,factor);
      if (sample && !fill && last) fill = [o,'force_exit'];
      if (!fill) continue;
      const [exit,reason] = fill;
      trades.push({start:p.start, end:t, entry:p.entry, exit, reason,
                   pnl:round8(exit / p.entry * factor - 1)});
      p = null;
    }
    return {trades, open:!!p};
  }
  return Object.freeze({run,assumptions});
})();
if (typeof module !== 'undefined' && module.exports) module.exports = FTBacktest;
