// Command opendpp-manager serves the staged v0 routes on loopback only.
package main

import (
	"context"
	"errors"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	api "github.com/OpenVCP/opendpp/control-plane/api"
	"github.com/OpenVCP/opendpp/control-plane/catalog"
	"github.com/OpenVCP/opendpp/control-plane/database"
)

func main() {
	ctx, cancel := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer cancel()
	if err := run(ctx); err != nil {
		slog.Error("manager failed", "reason", err)
		os.Exit(1)
	}
}

func run(ctx context.Context) error {
	dsn := os.Getenv("OPENDPP_DATABASE_URL")
	if dsn == "" {
		return errors.New("missing OPENDPP_DATABASE_URL")
	}

	store, err := database.New(dsn)
	if err != nil {
		return err
	}
	defer store.Close()

	queries := catalog.NewQueries(store.Pool)

	handler := http.NewServeMux()
	handler.Handle("/api/v1/", api.New(nil, queries))
	handler.HandleFunc("GET /health/live", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write([]byte("ok\n"))
	})
	handler.HandleFunc("GET /health/ready", func(w http.ResponseWriter, r *http.Request) {
		if err := store.Ready(r.Context()); err != nil {
			w.Header().Set("Content-Type", "text/plain; charset=utf-8")
			w.WriteHeader(http.StatusServiceUnavailable)
			_, _ = w.Write([]byte("not ready\n"))
			return
		}
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write([]byte("ready\n"))
	})

	server := &http.Server{
		Addr:              "127.0.0.1:8084",
		Handler:           http.TimeoutHandler(handler, 10*time.Second, "request timeout"),
		ReadHeaderTimeout: 3 * time.Second,
		ReadTimeout:       5 * time.Second,
		WriteTimeout:      15 * time.Second,
		IdleTimeout:       60 * time.Second,
		MaxHeaderBytes:    32768,
	}

	stopped := make(chan error, 1)
	go func() { stopped <- server.ListenAndServe() }()
	select {
	case err := <-stopped:
		if errors.Is(err, http.ErrServerClosed) {
			return nil
		}
		_ = server.Close()
		return err
	case <-ctx.Done():
		shutdown, cancel := context.WithTimeout(context.Background(), 12*time.Second)
		defer cancel()
		return server.Shutdown(shutdown)
	}
}