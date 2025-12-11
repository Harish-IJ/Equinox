package main

import (
    "fmt"
    "net/http"
    "os"
)

func main() {
    // 1. Define a simple handler
    http.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
        fmt.Fprintf(w, "Hello from Equinox Core (Go)!")
    })

    http.HandleFunc("/ping", func(w http.ResponseWriter, r *http.Request) {
        fmt.Fprintf(w, "pong")
    })

    // 2. We will hardcode port 3000 for this TEST ONLY.
    // Later we will make this dynamic.
    port := "3000"
    fmt.Printf("Equinox Core running on port %s\n", port)

    // 3. Start the server
    err := http.ListenAndServe(":"+port, nil)
    if err != nil {
        fmt.Printf("Error starting server: %s\n", err)
        os.Exit(1)
    }
}
