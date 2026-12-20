'use strict';
// Public TRY market data only. end marks the first candle excluded from a replay.
const Bars15 = (() => {
  const frame = 300000;
  const symbols = ['BTC', 'ETH', 'SOL', 'XRP', 'BNB', 'DOGE'];
  const boundary = () => Math.floor(Date.now() / frame) * frame;
  let busy = false, nextRequest = 0;

  function validate(rows) {
    if (!Array.isArray(rows) || !rows.length) throw Error('Mum dizisi boş.');
    let previous;
    for (const row of rows) {
      if (!Array.isArray(row) || row.length !== 6 || !row.every(Number.isFinite))
        throw Error('Mum verisi eksik veya sayısal değil.');
      const [at, o, h, l, c, volume] = row;
      if (!Number.isSafeInteger(at) || at < 0 || at % frame !== 0 ||
          (previous !== undefined && at !== previous + frame))
        throw Error('5 dakikalık mum dizisinde eksik, yinelenen veya yanlış zaman var.');
      if (!(l > 0 && l <= Math.min(o,c) && h >= Math.max(o,c) && volume >= 0))
        throw Error('Fiyat veya hacim geçersiz.');
      previous = at;
    }
    return rows;
  }

  function check(signal) {
    if (signal?.aborted) throw new DOMException('İndirme iptal edildi.', 'AbortError');
  }
  function wait(ms, signal) {
    check(signal);
    if (ms <= 0) return;
    return new Promise((resolve,reject) => {
      const timer = setTimeout(() => {
        signal?.removeEventListener('abort', cancel);
        resolve();
      }, ms);
      function cancel() {
        clearTimeout(timer);
        reject(new DOMException('İndirme iptal edildi.', 'AbortError'));
      }
      signal?.addEventListener('abort', cancel, {once:true});
    });
  }

  async function fetchPage(url, signal) {
    for (let attempt = 0; attempt < 3; attempt++) {
      await wait(Math.max(nextRequest-Date.now(), attempt ? 500 * 2 ** (attempt-1) : 0),signal);
      check(signal);
      nextRequest = Date.now() + 200;
      const controller = new AbortController();
      const cancel = () => controller.abort();
      signal?.addEventListener('abort',cancel,{once:true});
      const timer = setTimeout(cancel,10000);
      let response;
      try {
        response = await public10(url, {
          credentials:'omit', cache:'no-store', redirect:'error', signal:controller.signal
        });
        if (response.ok) return await response.json();
      } catch (err) {
        check(signal);
        if (err.message === 'API bekleme süresi') throw err;
      } finally {
        clearTimeout(timer);
        signal?.removeEventListener('abort',cancel);
      }
      // public10 enforces the exchange-wide Retry-After window across all feeds.
      if (response && response.status < 500 && !response.ok)
        throw Error('Binance TRY verisi alınamadı. HTTP ' + response.status);
    }
    throw Error('Binance TRY verisi üç denemede alınamadı.');
  }

  function unpack(raw, first, count) {
    if (!Array.isArray(raw) || raw.length !== count) throw Error('Eksik geçmiş veri.');
    return validate(raw.map((r,i) => {
      const at = first + i * frame;
      if (!Array.isArray(r) || r[0] !== at || r[6] !== at + frame - 1)
        throw Error('Mum kapanış zamanı yanlış veya veri eski.');
      const row = [at];
      for (let j=1; j<=5; j++) {
        const x = r[j];
        if (typeof x !== 'number' && !(typeof x === 'string' && /^\d+(?:\.\d+)?$/.test(x)))
          throw Error('Bozuk fiyat veya hacim.');
        row.push(Number(x));
      }
      return row;
    }));
  }

  async function load(keys, {days=7, end=boundary(), signal, progress, reuse}={}) {
    check(signal);
    if (!Array.isArray(keys) || !keys.length || keys.length > symbols.length ||
        new Set(keys).size !== keys.length || !keys.every(k => symbols.includes(k)))
      throw Error('Geçersiz veya tekrarlanan parite.');
    if (![7,30,90].includes(days)) throw Error('7, 30 veya 90 günlük dönem seçin.');
    const count = days*288+1000;
    if (!Number.isSafeInteger(end) || end % frame || end > boundary() || end < count*frame)
      throw Error('Bitiş zamanı kapalı mum sınırında olmalıdır.');
    if (busy) throw Error('Başka bir indirme sürüyor.');
    busy = true;
    try {
      const pairs = [...keys];
      const total = pairs.length * Math.ceil(count/1000);
      let done = 0;
      const result = {};
      progress?.(done,total);
      for (const k of pairs) {
        const old=reuse?.[k],delta=old?.length===count?(end-frame-old.at(-1)[0])/frame:Infinity;
        if(Number.isInteger(delta)&&delta>=0&&delta<999){
          validate(old);
          const fresh=delta+1,first=end-fresh*frame;
          const raw=await fetchPage('https://api.binance.me/api/v1/klines?symbol='+k+'TRY&interval=5m&limit='+fresh+'&endTime='+(end-1),signal);
          const recent=unpack(raw,first,fresh);
          if(recent[0].every((v,i)=>v===old.at(-1)[i])){
            result[k]=validate(old.slice(delta,-1).concat(recent));
            done+=Math.ceil(count/1000);progress?.(done,total);continue;
          }
        }
        const rows = new Array(count);
        for (let offset=0; offset<count; offset+=1000) {
          check(signal);
          const size = Math.min(count-offset,1000);
          const first = end - (count-offset)*frame;
          const url = 'https://api.binance.me/api/v1/klines?symbol='+k+'TRY&interval=5m&limit='+size+
            '&endTime='+(first+size*frame-1);
          const raw = await fetchPage(url,signal);
          check(signal);
          const page = unpack(raw,first,size);
          for (let i=0; i<size; i++) rows[offset+i]=page[i];
          progress?.(++done,total);
        }
        result[k] = validate(rows);
      }
      check(signal);
      return result;
    } finally { busy = false; }
  }
  return Object.freeze({load,validate});
})();
if (typeof module !== 'undefined' && module.exports) module.exports = Bars15;
