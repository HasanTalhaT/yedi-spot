package main

import (
	"log"
	"net/http"
)

func showFailure(text string)      { log.Fatal(text) }
func desktopHandler() http.Handler { return http.HandlerFunc(handle) }
func showWindow()                  { select {} }
