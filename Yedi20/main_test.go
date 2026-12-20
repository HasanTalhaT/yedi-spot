package main

import (
	"bytes"
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"
)

type spy func(*http.Request) (*http.Response, error)

func (f spy) RoundTrip(r *http.Request) (*http.Response, error) { return f(r) }
func TestProxy(t *testing.T) {
	old := client
	defer func() { client = old }()
	n := 0
	client = &http.Client{Transport: spy(func(r *http.Request) (*http.Response, error) {
		n++
		if r.URL.String() != "https://www.binance.tr/open/v1/orders" || r.Method != "POST" || r.Header.Get("X-MBX-APIKEY") != "dummy-key-123" {
			t.Fatal("unexpected request")
		}
		raw, _ := io.ReadAll(r.Body)
		if !strings.Contains(string(raw), "timeInForce=3") {
			t.Fatal("missing FOK")
		}
		return &http.Response{StatusCode: 200, Body: io.NopCloser(strings.NewReader("{}"))}, nil
	})}
	send := func(origin, path, params string) int {
		b, _ := json.Marshal(message{path, "dummy-key-123", params + "&signature=" + strings.Repeat("1", 64)})
		r := httptest.NewRequest("POST", root+"/tr", bytes.NewReader(b))
		r.Header.Set("Origin", origin)
		r.Header.Set("Content-Type", "application/json")
		r.Header.Set("X-Yedi", "8")
		w := httptest.NewRecorder()
		handle(w, r)
		return w.Code
	}
	q := "type=1&side=0&symbol=BTC_TRY&timeInForce=3"
	if send("https://example.org", "orders", q) != 403 || send(root, "transfer", q) != 403 || send(root, "orders", q+"&type=2") != 403 || send(root, "orders", "type=2") != 403 || send(root, "orders", q) != 200 || n != 1 {
		t.Fatal("unexpected routing")
	}
}
func TestNewPaths(t *testing.T) {
	old := client
	defer func() { client = old }()
	client = &http.Client{Transport: spy(func(r *http.Request) (*http.Response, error) {
		if r.Method == "POST" && r.URL.Path != "/open/v1/orders/oco" {
			t.Fatal("OCO route")
		}
		if r.Method == "GET" && r.URL.Path != "/open/v1/orders" {
			t.Fatal("open route")
		}
		return &http.Response{StatusCode: 200, Body: io.NopCloser(strings.NewReader("{}"))}, nil
	})}
	send := func(path, params string) int {
		b, _ := json.Marshal(message{path, "dummy-key-123", params + "&signature=" + strings.Repeat("1", 64)})
		r := httptest.NewRequest("POST", root+"/tr", bytes.NewReader(b))
		r.Header.Set("Origin", root)
		r.Header.Set("Content-Type", "application/json")
		r.Header.Set("X-Yedi", "8")
		w := httptest.NewRecorder()
		handle(w, r)
		return w.Code
	}
	q := "symbol=BTC_TRY&quantity=0.001&price=106&stopPrice=97&stopLimitPrice=96&side="
	if send("orders/oco", q+"1") != 200 || send("orders/oco", q+"0") != 403 || send("open", "symbol=BTC_TRY&type=1") != 200 {
		t.Fatal("unexpected order route")
	}
}

func TestTradeAndCooldown(t *testing.T) {
	old := client
	defer func() { client = old; cooldown.until = time.Time{} }()
	calls := 0
	status := 200
	client = &http.Client{Transport: spy(func(r *http.Request) (*http.Response, error) {
		calls++
		if r.Method != "GET" {
			t.Fatal("unexpected method")
		}
		switch r.URL.Path {
		case "/open/v1/common/time":
			if r.URL.RawQuery != "" || r.Header.Get("X-MBX-APIKEY") != "" {
				t.Fatal("not public")
			}
		case "/open/v1/orders/trades":
			if r.Header.Get("X-MBX-APIKEY") == "" || r.URL.Query().Get("orderId") != "124" {
				t.Fatal("missing credentials or order")
			}
		default:
			t.Fatal("unexpected route")
		}
		return &http.Response{StatusCode: status, Header: http.Header{"Retry-After": {"17"}, "X-Mbx-Used-Weight-1m": {"32"}}, Body: io.NopCloser(strings.NewReader("{}"))}, nil
	})}
	send := func(m message) *httptest.ResponseRecorder {
		b, _ := json.Marshal(m)
		r := httptest.NewRequest("POST", root+"/tr", bytes.NewReader(b))
		r.Header.Set("Origin", root)
		r.Header.Set("Content-Type", "application/json")
		r.Header.Set("X-Yedi", "8")
		w := httptest.NewRecorder()
		handle(w, r)
		return w
	}
	tm := message{Path: "common/time"}
	tr := message{"orders/trades", "dummy-key-123", "symbol=BTC_TRY&orderId=124&timestamp=1840000000000&signature=" + strings.Repeat("a", 64)}
	bad := tr
	bad.Params += "&limit=1001"
	if send(tm).Code != 200 || send(tr).Code != 200 || send(bad).Code != 403 || calls != 2 {
		t.Fatal("routing")
	}
	for _, code := range []int{418, 429} {
		status = code
		cooldown.until = time.Time{}
		first := send(tm)
		before := calls
		second := send(tr)
		if first.Code != code || first.Header().Get("X-MBX-USED-WEIGHT-1M") != "32" || first.Header().Get("Retry-After") != "17" || second.Code != code || second.Header().Get("Retry-After") != "17" || calls != before {
			t.Fatal("unexpected cooldown")
		}
	}
	now := time.Now().UTC().Truncate(time.Second)
	if retrySeconds(now.Add(time.Minute).Format(http.TimeFormat), 429, now) != 60 || retrySeconds("10000000000", 418, now) != 259200 || retrySeconds("-1", 429, now) != 60 {
		t.Fatal("bad retry duration")
	}
}
