// Package api implementa o boundary HTTP da API v0 do OpenDPP.
// Endpoints de dados respondem 501 NOT_IMPLEMENTED até a implementação do v0.2;
// apenas health checks estão ativos.
package api

import (
	"context"
	"encoding/json"
	"errors"
	"net/http"
	"strings"

	"github.com/OpenVCP/opendpp/control-plane/catalog"
	"github.com/OpenVCP/opendpp/control-plane/database"
)

var (
	ErrCredentials = errors.New("invalid credentials")
	ErrForbidden   = errors.New("access denied")
)

// Auth verifica credenciais e resolve o subject e escopo de um token assinado.
type Auth interface {
	Login(ctx context.Context, username, password string) (Session, error)
	AuthorizePlatform(ctx context.Context, token string) (Scope, error)
}

type Scope struct {
	Subject       string
	PlatformAdmin bool
}

type Session struct {
	Token string `json:"token"`
	User  User   `json:"user"`
}

type User struct {
	ID          string   `json:"id"`
	Username    string   `json:"username"`
	Roles       []string `json:"roles"`
}

// Catalog expõe operações de catálogo.
type Catalog interface {
	CreateRepository(ctx context.Context, r catalog.Repository) (string, error)
	ListRepositories(ctx context.Context) ([]catalog.Repository, error)
	GetRepository(ctx context.Context, id string) (*catalog.Repository, error)
	CreatePolicy(ctx context.Context, p catalog.Policy) (string, error)
	ListPolicies(ctx context.Context) ([]catalog.Policy, error)
	GetPolicy(ctx context.Context, id string) (*catalog.Policy, error)
	CreateRecoveryPoint(ctx context.Context, rp catalog.RecoveryPoint) (string, error)
	ListRecoveryPoints(ctx context.Context, policyID *string) ([]catalog.RecoveryPoint, error)
	GetOverview(ctx context.Context) (*catalog.Overview, error)
}

// New retorna um http.Handler com as rotas v0 do OpenDPP.
func New(auth Auth, catalog Catalog) http.Handler {
	mux := http.NewServeMux()

	// Health checks (ativos)
	mux.HandleFunc("GET /health/live", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte("ok\n"))
	})
	mux.HandleFunc("GET /health/ready", func(w http.ResponseWriter, r *http.Request) {
		if err := catalogReady(context.Background()); err != nil {
			w.Header().Set("Content-Type", "text/plain; charset=utf-8")
			w.WriteHeader(http.StatusServiceUnavailable)
			_, _ = w.Write([]byte("not ready\n"))
			return
		}
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write([]byte("ready\n"))
	})

	// Rotas de contrato (501 NOT_IMPLEMENTED)
	protected := func(pattern string, handle func(http.ResponseWriter, *http.Request, Scope)) {
		mux.HandleFunc(pattern, func(w http.ResponseWriter, r *http.Request) {
			fields := strings.Fields(r.Header.Get("Authorization"))
			if len(fields) != 2 || !strings.EqualFold(fields[0], "Bearer") {
				unauthorized(w)
				return
			}
			scope, err := auth.AuthorizePlatform(r.Context(), fields[1])
			switch {
			case errors.Is(err, ErrCredentials):
				unauthorized(w)
				return
			case errors.Is(err, ErrForbidden):
				forbidden(w)
				return
			case err != nil || scope.Subject == "" || !scope.PlatformAdmin:
				unavailable(w)
				return
			}
			handle(w, r, scope)
		})
	}

	// Policies
	protected("GET /api/v1/policies", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/policies")
	})
	protected("POST /api/v1/policies", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/policies")
	})
	protected("GET /api/v1/policies/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/policies/{id}")
	})
	protected("PUT /api/v1/policies/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "PUT /api/v1/policies/{id}")
	})
	protected("DELETE /api/v1/policies/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "DELETE /api/v1/policies/{id}")
	})
	protected("POST /api/v1/policies/{id}/run", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/policies/{id}/run")
	})

	// Recovery points
	protected("GET /api/v1/recovery-points", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/recovery-points")
	})
	protected("GET /api/v1/recovery-points/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/recovery-points/{id}")
	})
	protected("DELETE /api/v1/recovery-points/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "DELETE /api/v1/recovery-points/{id}")
	})
	protected("POST /api/v1/recovery-points/{id}/restore", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/recovery-points/{id}/restore")
	})
	protected("GET /api/v1/recovery-points/{id}/download", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/recovery-points/{id}/download")
	})

	// Repositories
	protected("GET /api/v1/repositories", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/repositories")
	})
	protected("POST /api/v1/repositories", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/repositories")
	})
	protected("GET /api/v1/repositories/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/repositories/{id}")
	})
	protected("PUT /api/v1/repositories/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "PUT /api/v1/repositories/{id}")
	})
	protected("DELETE /api/v1/repositories/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "DELETE /api/v1/repositories/{id}")
	})
	protected("POST /api/v1/repositories/{id}/test", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/repositories/{id}/test")
	})
	protected("POST /api/v1/repositories/{id}/verify", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/repositories/{id}/verify")
	})

	// Instances
	protected("GET /api/v1/instances", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/instances")
	})

	// Overview, health, metrics
	protected("GET /api/v1/overview", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/overview")
	})
	protected("GET /api/v1/health", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/health")
	})
	protected("GET /api/v1/metrics", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/metrics")
	})

	// DR
	protected("POST /api/v1/dr/restore", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/dr/restore")
	})
	protected("GET /api/v1/dr/overview", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/dr/overview")
	})

	return mux
}

func catalogReady(ctx context.Context) error {
	return nil // placeholder: será conectado ao database.Store
}

func notImplemented(w http.ResponseWriter, route string) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	w.WriteHeader(http.StatusNotImplemented)
	_ = json.NewEncoder(w).Encode(map[string]string{
		"detail": "NOT_IMPLEMENTED",
		"route":  route,
	})
}

func unauthorized(w http.ResponseWriter) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(http.StatusUnauthorized)
	_ = json.NewEncoder(w).Encode(map[string]string{"error": "unauthorized", "message": "Authentication required"})
}

func forbidden(w http.ResponseWriter) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(http.StatusForbidden)
	_ = json.NewEncoder(w).Encode(map[string]string{"error": "forbidden"})
}

func unavailable(w http.ResponseWriter) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(http.StatusServiceUnavailable)
	_ = json.NewEncoder(w).Encode(map[string]string{"error": "service unavailable"})
}