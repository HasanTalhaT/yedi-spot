/*
 * SPDX-License-Identifier: GPL-3.0-only
 * JavaScript adaptation for Yedi of Freqtrade contributors' protection logic.
 * Distributed without warranty under GNU GPL version 3 (see COPYING).
 * https://github.com/freqtrade/freqtrade/tree/5defb92b6064de80c19c197f7d7668015118f4ba/freqtrade/plugins/protections
 * https://github.com/freqtrade/freqtrade/blob/5defb92b6064de80c19c197f7d7668015118f4ba/freqtrade/data/metrics.py
 * https://github.com/freqtrade/freqtrade/blob/5defb92b6064de80c19c197f7d7668015118f4ba/freqtrade/plugins/pairlist/SpreadFilter.py
 */
'use strict';
const FTProtect = (() => {
  const minute = 60000;
  const hour = 60 * minute;

  // Freqtrade's spread uses ask as denominator. Fail closed on invalid books.
  function spread(bid, ask, maxRatio = 0.005) {
    return [bid, ask, maxRatio].every(Number.isFinite) &&
      bid > 0 && ask >= bid && maxRatio >= 0 && maxRatio <= 1 &&
      (maxRatio === 0 || ask - bid <= ask * maxRatio + Number.EPSILON * ask);
  }

  // Reconstruct the locks at each relevant close, not at the polling time.
  // Keep 25 hours of history so a 24h trigger survives the next 60 minutes.
  function locks(history, now = Date.now(), config = {}) {
    const {cooldown = 1, stopCount = 3, drawdown = 0.03} = config;
    if (!Array.isArray(history) || !Number.isSafeInteger(now) ||
        !Number.isFinite(cooldown) || cooldown < 0 ||
        !Number.isSafeInteger(stopCount) || stopCount < 1 ||
        !Number.isFinite(drawdown) || drawdown < 0) {
      throw new RangeError('Koruma ayarları geçersiz.');
    }
    const recent = history.filter(t => {
      if (!t || !Number.isSafeInteger(t.at) || !Number.isFinite(t.ratio) ||
          typeof t.pair !== 'string' || !/^[A-Z0-9]+_TRY$/.test(t.pair) ||
          typeof t.stopped !== 'boolean') {
        throw new TypeError('Kapanış kaydı doğrulanamadı.');
      }
      return t.at <= now && t.at > now - Math.max(25 * hour, cooldown * minute);
    }).sort((a,b) => a.at - b.at);
    const active = new Map();
    function lock(rule, pair, until, reason) {
      if (until > now) active.set(rule + pair, {pair, until, reason});
    }
    const stops = [];
    const pairs = new Map();
    let start = 0;
    for (let i = 0; i < recent.length; i++) {
      const {pair, at, stopped, ratio} = recent[i];
      lock('cool', pair, at + cooldown * minute, 'Son işlemden sonra ' + cooldown + ' dakika bekleme');

      if (stopped && ratio < 0) {
        stops.push(at);
        if (stops.length >= stopCount && stops[stops.length - stopCount] > at - hour) {
          lock('stop', '*', at + 30 * minute, '60 dakikada ' + stopCount + ' zarar eden stop');
        }
      }

      if (!pairs.has(pair)) pairs.set(pair, {rows: [], start: 0, sum: 0});
      const p = pairs.get(pair);
      p.rows.push(recent[i]);
      p.sum += ratio;
      while (p.rows[p.start].at <= at - 6 * hour) p.sum -= p.rows[p.start++].ratio;
      if (p.rows.length - p.start >= 3 && p.sum < -1e-12) {
        lock('profit', pair, at + 30 * minute, 'Son 6 saatte parite getirileri toplamı negatif');
      }

      if (at <= now - hour) continue;
      while (recent[start].at <= at - 24 * hour) start++;
      if (i - start + 1 < 4) continue;
      // Add trade returns, not TRY amounts or compounded portfolio returns.
      let total = 0, peak = 0, worst = 0;
      for (let j = start; j <= i; j++) {
        total += recent[j].ratio;
        peak = Math.max(peak, total);
        worst = Math.max(worst, peak - total);
      }
      if (worst > drawdown + 1e-12) {
        lock('drawdown', '*', at + hour, '24 saatlik birikimli işlem getirisi düşüşü %' +
          (100 * worst).toLocaleString('tr-TR', {maximumFractionDigits: 3}));
      }
    }
    return Array.from(active.values()).sort((a,b) => b.until - a.until);
  }

  return Object.freeze({locks, spread});
})();
if (typeof module !== 'undefined' && module.exports) module.exports = FTProtect;
