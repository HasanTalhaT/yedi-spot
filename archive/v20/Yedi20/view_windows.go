package main

import (
	"crypto/rand"
	"encoding/hex"
	wv "github.com/jchv/go-webview2"
	"golang.org/x/sys/windows"
	"net/http"
	"os"
	"path/filepath"
	"runtime"
)

func init() { runtime.LockOSThread() }
func showFailure(text string) {
	t, _ := windows.UTF16PtrFromString(text)
	c, _ := windows.UTF16PtrFromString("Yedi")
	windows.MessageBox(0, t, c, windows.MB_ICONERROR)
}

var launch string

func desktopHandler() http.Handler {
	var secret [32]byte
	if _, e := rand.Read(secret[:]); e != nil {
		panic(e)
	}
	token := hex.EncodeToString(secret[:])
	launch = "/start-" + token
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Host == host && r.URL.Path == launch && r.Method == "GET" {
			http.SetCookie(w, &http.Cookie{Name: "YediWindow", Value: token, Path: "/", HttpOnly: true, SameSite: http.SameSiteStrictMode})
			w.Header().Set("Referrer-Policy", "no-referrer")
			w.Header().Set("Cache-Control", "no-store")
			http.Redirect(w, r, "/", 303)
			return
		}
		c, e := r.Cookie("YediWindow")
		if e != nil || c.Value != token {
			http.Error(w, "Yedi masaustu uygulamasini kullanin.", 403)
			return
		}
		handle(w, r)
	})
}
func showWindow() {
	d, e := os.UserCacheDir()
	if e != nil {
		showFailure("Yerel uygulama dizini kullanılamıyor.")
		return
	}
	w := wv.NewWithOptions(wv.WebViewOptions{AutoFocus: true, DataPath: filepath.Join(d, "YediSpot", "Profile"), WindowOptions: wv.WindowOptions{Title: "Yedi", Width: 1240, Height: 840, Center: true}})
	if w == nil {
		showFailure("Pencere açılamadı. Microsoft Edge WebView2 Runtime kurulumunu kontrol edin.")
		return
	}
	defer w.Destroy()
	w.Navigate(root + launch)
	w.Run()
}
