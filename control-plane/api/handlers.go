// Package api implementa o boundary HTTP da API v0 do OpenDPP.
// Endpoints de dados são implementados com suporte do catalog.Queries.
// Apenas health checks estão ativos sem autenticação; os demais exigem JWT.
package api

import (
	"context"
	"encoding/json"
	"errors"
	"net/http"
	"strconv"
	"strings"

	"github.com/OpenVCP/opendpp/control-plane/catalog"
	"github.com/OpenVCP/opendpp/control-plane/engine_runner"
	"github.com/google/uuid"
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
	CreateRepository(ctx context.Context, r catalog.Repository) (uuid.UUID, error)
	ListRepositories(ctx context.Context) ([]catalog.Repository, error)
	GetRepository(ctx context.Context, id uuid.UUID) (*catalog.Repository, error)
	UpdateRepository(ctx context.Context, id uuid.UUID, r catalog.Repository) error
	DeleteRepository(ctx context.Context, id uuid.UUID) error
	TestRepository(ctx context.Context, id uuid.UUID) error
	CreatePolicy(ctx context.Context, p catalog.Policy) (uuid.UUID, error)
	ListPolicies(ctx context.Context) ([]catalog.Policy, error)
	GetPolicy(ctx context.Context, id uuid.UUID) (*catalog.Policy, error)
	UpdatePolicy(ctx context.Context, id uuid.UUID, p catalog.Policy) error
	DeletePolicy(ctx context.Context, id uuid.UUID) error
	CreateRecoveryPoint(ctx context.Context, rp catalog.RecoveryPoint) (uuid.UUID, error)
	ListRecoveryPoints(ctx context.Context, policyID *uuid.UUID) ([]catalog.RecoveryPoint, error)
	GetOverview(ctx context.Context) (*catalog.Overview, error)
	CreateJob(ctx context.Context, j catalog.Job) (uuid.UUID, error)
	ListJobs(ctx context.Context) ([]catalog.Job, error)
	CreateRun(ctx context.Context, run catalog.Run) (uuid.UUID, error)
	ListRuns(ctx context.Context, jobID *uuid.UUID) ([]catalog.Run, error)
	CreateRestoreJob(ctx context.Context, rj catalog.RestoreJob) (uuid.UUID, error)
	CreateAudit(ctx context.Context, a catalog.AuditEvent) error
	ListAudit(ctx context.Context, limit int) ([]catalog.AuditEvent, error)
}

// New retorna um http.Handler com as rotas v0 do OpenDPP.
func New(auth Auth, cat Catalog) http.Handler {
	mux := http.NewServeMux()

	// Health checks (ativos, sem autenticação)
	mux.HandleFunc("GET /health/live", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte("ok\n"))
	})
	mux.HandleFunc("GET /health/ready", func(w http.ResponseWriter, r *http.Request) {
		if cat == nil {
			w.Header().Set("Content-Type", "text/plain; charset=utf-8")
			w.WriteHeader(http.StatusServiceUnavailable)
			_, _ = w.Write([]byte("not ready\n"))
			return
		}
		if err := catalogReady(context.Background(), cat); err != nil {
			w.Header().Set("Content-Type", "text/plain; charset=utf-8")
			w.WriteHeader(http.StatusServiceUnavailable)
			_, _ = w.Write([]byte("not ready\n"))
			return
		}
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write([]byte("ready\n"))
	})
	mux.HandleFunc("GET /api/v1/version", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json; charset=utf-8")
		_, _ = w.Write([]byte(`{"api":"opendpp","version":"0.2.0-dev"}` + "\n"))
	})

	// Middleware de autenticação para rotas protegidas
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

	// ===== Policies =====
	protected("GET /api/v1/policies", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		policies, err := cat.ListPolicies(r.Context())
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusOK, map[string]any{"data": policies})
	})
	protected("POST /api/v1/policies", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		var p catalog.Policy
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<20)).Decode(&p); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		id, err := cat.CreatePolicy(r.Context(), p)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusCreated, map[string]any{"message": "Backup policy created", "id": id})
	})
	protected("GET /api/v1/policies/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		id, err := uuid.Parse(r.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid policy id")
			return
		}
		p, err := cat.GetPolicy(r.Context(), id)
		if err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		reply(w, http.StatusOK, p)
	})
	protected("PUT /api/v1/policies/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		id, err := uuid.Parse(r.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid policy id")
			return
		}
		var p catalog.Policy
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<20)).Decode(&p); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		if err := cat.UpdatePolicy(r.Context(), id, p); err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		reply(w, http.StatusOK, map[string]any{"message": "Backup policy updated"})
	})
	protected("DELETE /api/v1/policies/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		id, err := uuid.Parse(r.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid policy id")
			return
		}
		if err := cat.DeletePolicy(r.Context(), id); err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		reply(w, http.StatusOK, map[string]any{"message": "Backup policy deleted"})
	})
	protected("POST /api/v1/policies/{id}/run", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		id, err := uuid.Parse(r.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid policy id")
			return
		}
		p, err := cat.GetPolicy(r.Context(), id)
		if err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		if p.Status == "running" {
			conflict(w, "policy is already running")
			return
		}
		// Cria um run associado à policy
		runID, err := cat.CreateRun(r.Context(), catalog.Run{
			JobID:             uuid.Nil,
			RepositoryID:      uuid.Nil,
			Status:            "queued",
			VerificationStatus: "none",
		})
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusAccepted, map[string]any{"message": "Backup started", "run_id": runID, "policy_id": id})
	})

	// ===== Backup via Engine Rust =====
	protected("POST /api/v1/backup/run-engine", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		var req struct {
			InputFile  string `json:"input_file"`
			OutputDir  string `json:"output_dir"`
		}
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<20)).Decode(&req); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		result, err := engine_runner.ProcessBackup(req.InputFile, req.OutputDir)
		if err != nil {
			unavailable(w)
			return
		}
		if !result.Success {
			reply(w, http.StatusInternalServerError, map[string]any{
				"detail": result.Stderr,
				"exit_code": result.ExitCode,
			})
			return
		}
		reply(w, http.StatusOK, map[string]any{
			"message": "Backup processado pelo Engine Rust",
			"stdout":  result.Stdout,
			"exit_code": result.ExitCode,
		})
	})

	// ===== Recovery points =====
	protected("GET /api/v1/recovery-points", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		var policyID *uuid.UUID
		if pid := r.URL.Query().Get("policyId"); pid != "" {
			parsed, err := uuid.Parse(pid)
			if err != nil {
				badRequest(w, "invalid policyId")
				return
			}
			policyID = &parsed
		}
		points, err := cat.ListRecoveryPoints(r.Context(), policyID)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusOK, map[string]any{"data": points})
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

	// ===== Jobs =====
	protected("GET /api/v1/jobs", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		jobs, err := cat.ListJobs(r.Context())
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusOK, map[string]any{"data": jobs})
	})
	protected("POST /api/v1/jobs", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		var j catalog.Job
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<20)).Decode(&j); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		id, err := cat.CreateJob(r.Context(), j)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusCreated, map[string]any{"message": "Job created", "id": id})
	})
	protected("GET /api/v1/jobs/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/jobs/{id}")
	})

	// ===== Runs =====
	protected("GET /api/v1/runs", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		var jobID *uuid.UUID
		if jid := r.URL.Query().Get("jobId"); jid != "" {
			parsed, err := uuid.Parse(jid)
			if err != nil {
				badRequest(w, "invalid jobId")
				return
			}
			jobID = &parsed
		}
		runs, err := cat.ListRuns(r.Context(), jobID)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusOK, map[string]any{"data": runs})
	})
	protected("POST /api/v1/runs", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		var run catalog.Run
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<20)).Decode(&run); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		id, err := cat.CreateRun(r.Context(), run)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusCreated, map[string]any{"message": "Run created", "id": id})
	})

	// ===== Restores =====
	protected("GET /api/v1/restores", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/restores")
	})
	protected("POST /api/v1/restores", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		var rj catalog.RestoreJob
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<20)).Decode(&rj); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		id, err := cat.CreateRestoreJob(r.Context(), rj)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusCreated, map[string]any{"message": "Restore created", "id": id})
	})

	// ===== Audit =====
	protected("GET /api/v1/audit", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		limit := 100
		if l := r.URL.Query().Get("limit"); l != "" {
			if parsed, err := strconv.Atoi(l); err == nil && parsed > 0 {
				limit = parsed
			}
		}
		audits, err := cat.ListAudit(r.Context(), limit)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusOK, map[string]any{"data": audits})
	})

	// ===== Repositories =====
	protected("GET /api/v1/repositories", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		repos, err := cat.ListRepositories(r.Context())
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusOK, map[string]any{"data": repos})
	})
	protected("POST /api/v1/repositories", func(w http.ResponseWriter, req *http.Request, _ Scope) {
		var repo catalog.Repository
		if err := json.NewDecoder(http.MaxBytesReader(w, req.Body, 1<<20)).Decode(&repo); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		id, err := cat.CreateRepository(req.Context(), repo)
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusCreated, map[string]any{"message": "Repository created", "id": id})
	})
	protected("GET /api/v1/repositories/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		id, err := uuid.Parse(r.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid repository id")
			return
		}
		repo, err := cat.GetRepository(r.Context(), id)
		if err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		reply(w, http.StatusOK, repo)
	})
	protected("PUT /api/v1/repositories/{id}", func(w http.ResponseWriter, req *http.Request, _ Scope) {
		id, err := uuid.Parse(req.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid repository id")
			return
		}
		var repo catalog.Repository
		if err := json.NewDecoder(http.MaxBytesReader(w, req.Body, 1<<20)).Decode(&repo); err != nil {
			badRequest(w, "invalid request body")
			return
		}
		if err := cat.UpdateRepository(req.Context(), id, repo); err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		reply(w, http.StatusOK, map[string]any{"message": "Repository updated"})
	})
	protected("DELETE /api/v1/repositories/{id}", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		id, err := uuid.Parse(r.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid repository id")
			return
		}
		if err := cat.DeleteRepository(r.Context(), id); err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		reply(w, http.StatusOK, map[string]any{"message": "Repository deleted"})
	})
	protected("POST /api/v1/repositories/{id}/test", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		id, err := uuid.Parse(r.PathValue("id"))
		if err != nil {
			badRequest(w, "invalid repository id")
			return
		}
		if err := cat.TestRepository(r.Context(), id); err != nil {
			if errors.Is(err, catalog.ErrNotFound) {
				notFound(w)
			} else {
				unavailable(w)
			}
			return
		}
		reply(w, http.StatusOK, map[string]any{"message": "Repository accessible", "id": id})
	})
	protected("POST /api/v1/repositories/{id}/verify", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/repositories/{id}/verify")
	})

	// ===== Instances =====
	protected("GET /api/v1/instances", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/instances")
	})

	// ===== Overview, health, metrics =====
	protected("GET /api/v1/overview", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		overview, err := cat.GetOverview(r.Context())
		if err != nil {
			unavailable(w)
			return
		}
		reply(w, http.StatusOK, map[string]any{"data": overview})
	})
	protected("GET /api/v1/health", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/health")
	})
	protected("GET /api/v1/metrics", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/metrics")
	})

	// ===== DR =====
	protected("POST /api/v1/dr/restore", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "POST /api/v1/dr/restore")
	})
	protected("GET /api/v1/dr/overview", func(w http.ResponseWriter, r *http.Request, _ Scope) {
		notImplemented(w, "GET /api/v1/dr/overview")
	})

	return mux
}

func catalogReady(ctx context.Context, c Catalog) error {
	_, err := c.GetOverview(ctx)
	return err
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

func notFound(w http.ResponseWriter) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(http.StatusNotFound)
	_ = json.NewEncoder(w).Encode(map[string]string{"error": "not found"})
}

func badRequest(w http.ResponseWriter, detail string) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(http.StatusBadRequest)
	_ = json.NewEncoder(w).Encode(map[string]string{"detail": detail})
}

func conflict(w http.ResponseWriter, detail string) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(http.StatusConflict)
	_ = json.NewEncoder(w).Encode(map[string]string{"detail": detail})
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

func reply(w http.ResponseWriter, code int, body any) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.Header().Set("Cache-Control", "no-store")
	w.WriteHeader(code)
	_ = json.NewEncoder(w).Encode(body)
}