package main

import (
	"bytes"
	"embed"
	"encoding/hex"
	"encoding/json"
	"strconv"

	"io"
	"net"
	"net/http"
	"net/url"

	"strings"
	"sync"
	"time"
)

//go:embed aura20.js aura20.css eval20.json risk19.js safety18.js prior18.json home18.css archive18.js worker18.js simple17.css pilot17.js worker17.js lab15.css lab15.js bars15.js metrics15.js portfolio.js runner15.js engine.js protect.js backtest.js ft.css desk.css wheel.js wheel.css stream.js scalp.js model.js index.html panel.js spot.css spot.js
var assets embed.FS

const host = "127.0.0.1:18749"
const root = "http://" + host

var client = &http.Client{Timeout: 10 * time.Second, CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
var routes = map[string]string{"orders/trades": "GET", "common/time": "GET", "account/spot": "GET", "common/symbols": "GET", "orders": "POST", "orders/detail": "GET", "orders/oco": "POST", "open": "GET"}

type message struct{ Path, Key, Params string }

var locker sync.Mutex
var cooldown struct {
	sync.Mutex
	until time.Time
	code  int
}

func retrySeconds(raw string, status int, now time.Time) int64 {
	const maxWait int64 = 72 * 3600
	n, err := strconv.ParseInt(raw, 10, 64)
	if err != nil {
		if at, e := http.ParseTime(raw); e == nil {
			n = int64(at.Sub(now).Seconds() + 0.999999999)
		} else {
			n = 0
		}
	}
	if n < 1 {
		if status == 418 {
			return 600
		}
		return 60
	}
	return min(n, maxWait)
}

func checkLimit(h http.Header, status int, retry string) int {
	cooldown.Lock()
	defer cooldown.Unlock()
	now := time.Now()
	if status == 429 || status == 418 {
		end := now.Add(time.Duration(retrySeconds(retry, status, now)) * time.Second)
		if end.After(cooldown.until) {
			cooldown.until = end
			cooldown.code = status
		}
	}
	if !now.Before(cooldown.until) {
		return 0
	}
	seconds := (cooldown.until.Sub(now) + time.Second - 1) / time.Second
	h.Set("Retry-After", strconv.Itoa(int(seconds)))
	return cooldown.code
}

func validTrades(v url.Values) bool {
	if !symbols[v.Get("symbol")] || v.Get("timestamp") == "" || (v.Has("fromId") && !v.Has("direct")) {
		return false
	}
	for k := range v {
		val := v.Get(k)
		switch k {
		case "signature", "symbol":
			continue
		case "direct":
			if val != "prev" && val != "next" {
				return false
			}
			continue
		case "orderId", "timestamp", "startTime", "endTime", "fromId", "limit", "recvWindow":
			num, err := strconv.ParseUint(val, 10, 64)
			if err != nil || len(val) > 20 || (k == "limit" && (num < 1 || num > 1000)) || (k == "recvWindow" && (num < 1 || num > 60000)) {
				return false
			}
		default:
			return false
		}
	}
	return true
}

var symbols = map[string]bool{"BTC_TRY": true, "ETH_TRY": true, "SOL_TRY": true, "XRP_TRY": true, "BNB_TRY": true, "DOGE_TRY": true}
var memory = map[string]string{}

func handle(w http.ResponseWriter, r *http.Request) {
	h := w.Header()
	h.Set("Cache-Control", "no-store")
	h.Set("X-Frame-Options", "DENY")
	h.Set("Referrer-Policy", "no-referrer")
	h.Set("X-Content-Type-Options", "nosniff")
	h.Set("Cross-Origin-Resource-Policy", "same-origin")
	h.Set("Content-Security-Policy", "default-src 'self'; connect-src wss://stream-cloud.binance.tr 'self' https://api.binance.me https://tr.okx.com; script-src 'self'; style-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'")
	reject := func() { http.Error(w, "Denied", 403) }
	if r.Host != host || r.URL.RawQuery != "" {
		reject()
		return
	}
	if r.Method == "GET" {
		name := strings.TrimPrefix(r.URL.Path, "/")
		if name == "" {
			name = "index.html"
		}
		b, err := assets.ReadFile(name)
		if err != nil {
			http.NotFound(w, r)
			return
		}
		switch {
		case strings.HasSuffix(name, ".js"):
			h.Set("Content-Type", "text/javascript; charset=utf-8")
		case strings.HasSuffix(name, ".css"):
			h.Set("Content-Type", "text/css; charset=utf-8")
		default:
			h.Set("Content-Type", "text/html; charset=utf-8")
		}
		w.Write(b)
		return
	}
	if r.Method != "POST" || (r.URL.Path != "/tr" && r.URL.Path != "/memory") || r.Header.Get("Origin") != root || r.Header.Get("Content-Type") != "application/json" || r.Header.Get("X-Yedi") != "8" {
		reject()
		return
	}
	if r.URL.Path == "/memory" {
		var v struct{ Op, ID, Blob string }
		if json.NewDecoder(http.MaxBytesReader(w, r.Body, 8192)).Decode(&v) != nil || len(v.ID) != 36 {
			reject()
			return
		}
		locker.Lock()
		defer locker.Unlock()
		switch v.Op {
		case "save":
			if len(memory) >= 32 || len(v.Blob) == 0 {
				reject()
				return
			}
			memory[v.ID] = v.Blob
		case "read":
			if memory[v.ID] == "" {
				reject()
				return
			}
			w.Header().Set("Content-Type", "text/plain")
			io.WriteString(w, memory[v.ID])
		case "delete":
			delete(memory, v.ID)
		default:
			reject()
		}
		return
	}
	var m message
	if json.NewDecoder(http.MaxBytesReader(w, r.Body, 4096)).Decode(&m) != nil {
		reject()
		return
	}
	method, ok := routes[m.Path]
	if !ok {
		reject()
		return
	}
	dst := "https://www.binance.tr/open/v1/" + m.Path
	if m.Path == "open" {
		dst = "https://www.binance.tr/open/v1/orders"
	}
	values, err := url.ParseQuery(m.Params)
	if err != nil || strings.ContainsAny(m.Params, "#?\r\n") {
		reject()
		return
	}
	for _, items := range values {
		if len(items) != 1 {
			reject()
			return
		}
	}
	if m.Path == "common/symbols" || m.Path == "common/time" {
		if m.Key != "" || m.Params != "" {
			reject()
			return
		}
	} else if len(m.Key) < 10 || len(m.Key) > 256 || len(values.Get("signature")) != 64 {
		reject()
		return
	}
	if m.Key != "" {
		if _, err := hex.DecodeString(values.Get("signature")); err != nil || strings.ContainsAny(m.Key, "\r\n") {
			reject()
			return
		}
	}
	if m.Path == "orders/trades" && !validTrades(values) {
		reject()
		return
	}
	if code := checkLimit(h, 0, ""); code != 0 {
		h.Set("Content-Type", "application/json")
		w.WriteHeader(code)
		io.WriteString(w, `{"code":-1003,"msg":"İstek sınırı. Bekleyin."}`)
		return
	}
	var body []byte
	if method == "POST" {

		if m.Path == "orders/oco" {
			if !symbols[values.Get("symbol")] || values.Get("side") != "1" || values.Get("stopPrice") == "" || values.Get("stopLimitPrice") == "" || values.Get("price") == "" || values.Get("quantity") == "" {
				reject()
				return
			}
		} else if !symbols[values.Get("symbol")] || (values.Get("side") != "0" && values.Get("side") != "1") || values.Get("type") != "1" || values.Get("timeInForce") != "3" || !strings.HasSuffix(values.Get("symbol"), "_TRY") {
			reject()
			return
		}
		body = []byte(m.Params)
	} else if m.Params != "" {
		dst += "?" + m.Params
	}
	req, err := http.NewRequest(method, dst, bytes.NewReader(body))
	if err != nil {
		reject()
		return
	}
	if m.Key != "" {
		req.Header.Set("X-MBX-APIKEY", m.Key)
	}
	req.Header.Set("User-Agent", "Mozilla/5.0 YediTR/20")
	if method == "POST" {
		req.Header.Set("Content-Type", "application/x-www-form-urlencoded")
	}
	res, err := client.Do(req)
	if err != nil {
		http.Error(w, "Network error", 502)
		return
	}
	defer res.Body.Close()
	if res.StatusCode == 429 || res.StatusCode == 418 {
		checkLimit(h, res.StatusCode, res.Header.Get("Retry-After"))
	}
	for key := range res.Header {
		lower := strings.ToLower(key)
		if strings.HasPrefix(lower, "x-mbx-used-weight") || strings.HasPrefix(lower, "x-mbx-order-count") {
			if n, err := strconv.ParseUint(res.Header.Get(key), 10, 64); err == nil {
				h.Set(key, strconv.FormatUint(n, 10))
			}
		}
	}
	h.Set("Content-Type", "application/json")
	w.WriteHeader(res.StatusCode)
	io.Copy(w, io.LimitReader(res.Body, 10000000))
}
func main() {
	l, e := net.Listen("tcp4", host)
	if e != nil {
		showFailure("Yedi zaten açık veya 18749 bağlantı noktası kullanımda.")
		return
	}
	defer l.Close()
	srv := http.Server{Handler: desktopHandler(), ReadHeaderTimeout: 5 * time.Second, ReadTimeout: 10 * time.Second, WriteTimeout: 20 * time.Second, IdleTimeout: 30 * time.Second}
	go srv.Serve(l)
	showWindow()
	srv.Close()
}
