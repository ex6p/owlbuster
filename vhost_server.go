package main

import (
	"fmt"
	"net/http"
	"strings"
)

func main() {
	http.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		host := r.Host
		if host == "" {
			host = "default"
		}
		
		// Check for specific vhosts
		if strings.Contains(host, "admin") {
			w.WriteHeader(200)
			fmt.Fprintf(w, "Admin panel: %s", host)
			return
		}
		if strings.Contains(host, "api") {
			w.WriteHeader(200)
			fmt.Fprintf(w, "API endpoint: %s", host)
			return
		}
		if strings.Contains(host, "dev") {
			w.WriteHeader(200)
			fmt.Fprintf(w, "Dev environment: %s", host)
			return
		}
		if strings.Contains(host, "test") {
			w.WriteHeader(200)
			fmt.Fprintf(w, "Test environment: %s", host)
			return
		}
		
		w.WriteHeader(404)
		fmt.Fprintf(w, "Not found: %s", host)
	})
	
	fmt.Println("VHost test server starting on :8081")
	if err := http.ListenAndServe(":8081", nil); err != nil {
		fmt.Printf("Server error: %v\n", err)
	}
}