// Package catalog fornece acesso aos dados de catálogo no PostgreSQL.
package catalog

import (
	"context"
	"errors"
	"fmt"
	"time"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

var ErrNotFound = errors.New("resource not found")

// Queries executa operações de leitura/escrita no catálogo.
type Queries struct {
	pool *pgxpool.Pool
}

// NewQueries cria um novo Queries a partir de um pool pgx.
func NewQueries(pool *pgxpool.Pool) *Queries {
	return &Queries{pool: pool}
}

// CreateRepository insere um novo repositório.
func (q *Queries) CreateRepository(ctx context.Context, r Repository) (uuid.UUID, error) {
	var id uuid.UUID
	err := q.pool.QueryRow(ctx, `
		INSERT INTO backup_repository (name, description, type, endpoint, path, capacity, free_space, encryption, compression, immutable, status)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
		RETURNING id`,
		r.Name, r.Description, r.Type, r.Endpoint, r.Path, r.Capacity, r.FreeSpace, r.Encryption, r.Compression, r.Immutable, r.Status,
	).Scan(&id)
	if err != nil {
		return uuid.Nil, fmt.Errorf("cannot create repository: %w", err)
	}
	return id, nil
}

// ListRepositories retorna todos os repositórios.
func (q *Queries) ListRepositories(ctx context.Context) ([]Repository, error) {
	rows, err := q.pool.Query(ctx, `
		SELECT id, name, description, type, endpoint, path, capacity, free_space, encryption, compression, immutable, status, created_at, updated_at
		FROM backup_repository ORDER BY name`)
	if err != nil {
		return nil, fmt.Errorf("cannot list repositories: %w", err)
	}
	defer rows.Close()
	var repos []Repository
	for rows.Next() {
		var r Repository
		if err := rows.Scan(&r.ID, &r.Name, &r.Description, &r.Type, &r.Endpoint, &r.Path, &r.Capacity, &r.FreeSpace, &r.Encryption, &r.Compression, &r.Immutable, &r.Status, &r.CreatedAt, &r.UpdatedAt); err != nil {
			return nil, err
		}
		repos = append(repos, r)
	}
	return repos, rows.Err()
}

// GetRepository retorna um repositório pelo ID.
func (q *Queries) GetRepository(ctx context.Context, id uuid.UUID) (*Repository, error) {
	var r Repository
	err := q.pool.QueryRow(ctx, `
		SELECT id, name, description, type, endpoint, path, capacity, free_space, encryption, compression, immutable, status, created_at, updated_at
		FROM backup_repository WHERE id = $1`, id).Scan(
		&r.ID, &r.Name, &r.Description, &r.Type, &r.Endpoint, &r.Path, &r.Capacity, &r.FreeSpace, &r.Encryption, &r.Compression, &r.Immutable, &r.Status, &r.CreatedAt, &r.UpdatedAt)
	if err != nil {
		if errors.Is(err, pgx.ErrNoRows) {
			return nil, ErrNotFound
		}
		return nil, fmt.Errorf("cannot get repository: %w", err)
	}
	return &r, nil
}

// UpdateRepository atualiza um repositório existente.
func (q *Queries) UpdateRepository(ctx context.Context, id uuid.UUID, r Repository) error {
	_, err := q.pool.Exec(ctx, `
		UPDATE backup_repository
		SET name = $1, description = $2, type = $3, endpoint = $4, path = $5,
		    capacity = $6, free_space = $7, encryption = $8, compression = $9,
		    immutable = $10, status = $11, updated_at = now()
		WHERE id = $12`,
		r.Name, r.Description, r.Type, r.Endpoint, r.Path, r.Capacity, r.FreeSpace,
		r.Encryption, r.Compression, r.Immutable, r.Status, id)
	if err != nil {
		if errors.Is(err, pgx.ErrNoRows) {
			return ErrNotFound
		}
		return fmt.Errorf("cannot update repository: %w", err)
	}
	return nil
}

// DeleteRepository remove um repositório pelo ID.
func (q *Queries) DeleteRepository(ctx context.Context, id uuid.UUID) error {
	result, err := q.pool.Exec(ctx, `DELETE FROM backup_repository WHERE id = $1`, id)
	if err != nil {
		return fmt.Errorf("cannot delete repository: %w", err)
	}
	if result.RowsAffected() == 0 {
		return ErrNotFound
	}
	return nil
}

// TestRepository testa a conectividade de um repositório.
func (q *Queries) TestRepository(ctx context.Context, id uuid.UUID) error {
	var exists bool
	err := q.pool.QueryRow(ctx, `SELECT EXISTS(SELECT 1 FROM backup_repository WHERE id = $1)`, id).Scan(&exists)
	if err != nil {
		return fmt.Errorf("cannot check repository: %w", err)
	}
	if !exists {
		return ErrNotFound
	}
	// Simplesmente verifica que o repositório está registrado; a validação real
	// de conectividade é feita pelo worker de backup.
	return nil
}

// CreatePolicy insere uma nova política.
func (q *Queries) CreatePolicy(ctx context.Context, p Policy) (uuid.UUID, error) {
	var id uuid.UUID
	err := q.pool.QueryRow(ctx, `
		INSERT INTO backup_policy (name, description, target_type, target, project, interval_minutes, cron, retention_count, enabled, status)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
		RETURNING id`,
		p.Name, p.Description, p.TargetType, p.Target, p.Project, p.IntervalMin, p.Cron, p.RetentionCnt, p.Enabled, p.Status).Scan(&id)
	if err != nil {
		return uuid.Nil, fmt.Errorf("cannot create policy: %w", err)
	}
	return id, nil
}

// ListPolicies retorna todas as políticas.
func (q *Queries) ListPolicies(ctx context.Context) ([]Policy, error) {
	rows, err := q.pool.Query(ctx, `
		SELECT id, name, description, target_type, target, project, interval_minutes, cron, retention_count, enabled, status, last_status, last_error, last_run_at, created_at, updated_at
		FROM backup_policy ORDER BY name`)
	if err != nil {
		return nil, fmt.Errorf("cannot list policies: %w", err)
	}
	defer rows.Close()
	var policies []Policy
	for rows.Next() {
		var p Policy
		if err := rows.Scan(&p.ID, &p.Name, &p.Description, &p.TargetType, &p.Target, &p.Project, &p.IntervalMin, &p.Cron, &p.RetentionCnt, &p.Enabled, &p.Status, &p.LastStatus, &p.LastError, &p.LastRunAt, &p.CreatedAt, &p.UpdatedAt); err != nil {
			return nil, err
		}
		policies = append(policies, p)
	}
	return policies, rows.Err()
}

// GetPolicy retorna uma política pelo ID.
func (q *Queries) GetPolicy(ctx context.Context, id uuid.UUID) (*Policy, error) {
	var p Policy
	err := q.pool.QueryRow(ctx, `
		SELECT id, name, description, target_type, target, project, interval_minutes, cron, retention_count, enabled, status, last_status, last_error, last_run_at, created_at, updated_at
		FROM backup_policy WHERE id = $1`, id).Scan(
		&p.ID, &p.Name, &p.Description, &p.TargetType, &p.Target, &p.Project, &p.IntervalMin, &p.Cron, &p.RetentionCnt, &p.Enabled, &p.Status, &p.LastStatus, &p.LastError, &p.LastRunAt, &p.CreatedAt, &p.UpdatedAt)
	if err != nil {
		if errors.Is(err, pgx.ErrNoRows) {
			return nil, ErrNotFound
		}
		return nil, fmt.Errorf("cannot get policy: %w", err)
	}
	return &p, nil
}

// UpdatePolicy atualiza uma política existente.
func (q *Queries) UpdatePolicy(ctx context.Context, id uuid.UUID, p Policy) error {
	_, err := q.pool.Exec(ctx, `
		UPDATE backup_policy
		SET name = $1, description = $2, target_type = $3, target = $4, project = $5,
		    interval_minutes = $6, cron = $7, retention_count = $8, enabled = $9,
		    status = $10, updated_at = now()
		WHERE id = $11`,
		p.Name, p.Description, p.TargetType, p.Target, p.Project, p.IntervalMin, p.Cron,
		p.RetentionCnt, p.Enabled, p.Status, id)
	if err != nil {
		if errors.Is(err, pgx.ErrNoRows) {
			return ErrNotFound
		}
		return fmt.Errorf("cannot update policy: %w", err)
	}
	return nil
}

// DeletePolicy remove uma política pelo ID.
func (q *Queries) DeletePolicy(ctx context.Context, id uuid.UUID) error {
	result, err := q.pool.Exec(ctx, `DELETE FROM backup_policy WHERE id = $1`, id)
	if err != nil {
		return fmt.Errorf("cannot delete policy: %w", err)
	}
	if result.RowsAffected() == 0 {
		return ErrNotFound
	}
	return nil
}

// CreateRecoveryPoint insere um novo recovery point.
func (q *Queries) CreateRecoveryPoint(ctx context.Context, rp RecoveryPoint) (uuid.UUID, error) {
	var id uuid.UUID
	err := q.pool.QueryRow(ctx, `
		INSERT INTO recovery_point (policy_id, instance_name, project, repository_id, archive_path, archive_size, status, error, snapshot_name, image_fingerprint)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
		RETURNING id`,
		rp.PolicyID, rp.InstanceName, rp.Project, rp.RepositoryID, rp.ArchivePath, rp.ArchiveSize, rp.Status, rp.Error, rp.SnapshotName, rp.ImageFingerprint).Scan(&id)
	if err != nil {
		return uuid.Nil, fmt.Errorf("cannot create recovery point: %w", err)
	}
	return id, nil
}

// DeleteRecoveryPoint remove um recovery point pelo ID.
func (q *Queries) DeleteRecoveryPoint(ctx context.Context, id uuid.UUID) error {
	result, err := q.pool.Exec(ctx, `DELETE FROM recovery_point WHERE id = $1`, id)
	if err != nil {
		return fmt.Errorf("cannot delete recovery point: %w", err)
	}
	if result.RowsAffected() == 0 {
		return ErrNotFound
	}
	return nil
}

// ListRecoveryPoints retorna recovery points, opcionalmente filtrados por policy.
func (q *Queries) ListRecoveryPoints(ctx context.Context, policyID *uuid.UUID) ([]RecoveryPoint, error) {
	var rows pgx.Rows
	var err error
	if policyID != nil {
		rows, err = q.pool.Query(ctx, `
			SELECT id, policy_id, instance_name, project, repository_id, archive_path, archive_size, status, error, snapshot_name, image_fingerprint, created_at, completed_at
			FROM recovery_point WHERE policy_id = $1 ORDER BY created_at DESC`, *policyID)
	} else {
		rows, err = q.pool.Query(ctx, `
			SELECT id, policy_id, instance_name, project, repository_id, archive_path, archive_size, status, error, snapshot_name, image_fingerprint, created_at, completed_at
			FROM recovery_point ORDER BY created_at DESC`)
	}
	if err != nil {
		return nil, fmt.Errorf("cannot list recovery points: %w", err)
	}
	defer rows.Close()
	var points []RecoveryPoint
	for rows.Next() {
		var rp RecoveryPoint
		if err := rows.Scan(&rp.ID, &rp.PolicyID, &rp.InstanceName, &rp.Project, &rp.RepositoryID, &rp.ArchivePath, &rp.ArchiveSize, &rp.Status, &rp.Error, &rp.SnapshotName, &rp.ImageFingerprint, &rp.CreatedAt, &rp.CompletedAt); err != nil {
			return nil, err
		}
		points = append(points, rp)
	}
	return points, rows.Err()
}

// GetOverview retorna métricas gerais de proteção de dados.
func (q *Queries) GetOverview(ctx context.Context) (*Overview, error) {
	var o Overview
	var lastRP *time.Time
	err := q.pool.QueryRow(ctx, `
		SELECT
			(SELECT COUNT(*) FROM backup_policy),
			(SELECT COUNT(*) FROM backup_policy WHERE enabled = TRUE),
			(SELECT COUNT(*) FROM recovery_point),
			(SELECT COUNT(*) FROM recovery_point WHERE status = 'running'),
			(SELECT COALESCE(SUM(archive_size), 0) FROM recovery_point),
			(SELECT created_at FROM recovery_point WHERE status = 'completed' ORDER BY created_at DESC LIMIT 1)
		`).Scan(&o.Policies, &o.PoliciesActive, &o.RecoveryPoints, &o.Running, &o.TotalBytes, &lastRP)
	if err != nil {
		return nil, fmt.Errorf("cannot get overview: %w", err)
	}
	if lastRP != nil {
		s := lastRP.Format(time.RFC3339)
		o.LastRecoveryPoint = &s
	}
	return &o, nil
}

// CreateJob insere um novo backup job.
func (q *Queries) CreateJob(ctx context.Context, j Job) (uuid.UUID, error) {
	var id uuid.UUID
	err := q.pool.QueryRow(ctx, `
		INSERT INTO backup_job (name, description, source_type, source_id, repository_id, policy_id, schedule_id, priority, concurrency, status)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
		RETURNING id`,
		j.Name, j.Description, j.SourceType, j.SourceID, j.RepositoryID, j.PolicyID, j.ScheduleID, j.Priority, j.Concurrency, j.Status).Scan(&id)
	if err != nil {
		return uuid.Nil, fmt.Errorf("cannot create job: %w", err)
	}
	return id, nil
}

// ListJobs retorna todos os jobs.
func (q *Queries) ListJobs(ctx context.Context) ([]Job, error) {
	rows, err := q.pool.Query(ctx, `
		SELECT id, name, description, source_type, source_id, repository_id, policy_id, schedule_id, priority, concurrency, status, created_at, updated_at
		FROM backup_job ORDER BY name`)
	if err != nil {
		return nil, fmt.Errorf("cannot list jobs: %w", err)
	}
	defer rows.Close()
	var jobs []Job
	for rows.Next() {
		var j Job
		if err := rows.Scan(&j.ID, &j.Name, &j.Description, &j.SourceType, &j.SourceID, &j.RepositoryID, &j.PolicyID, &j.ScheduleID, &j.Priority, &j.Concurrency, &j.Status, &j.CreatedAt, &j.UpdatedAt); err != nil {
			return nil, err
		}
		jobs = append(jobs, j)
	}
	return jobs, rows.Err()
}

// CreateRun insere um novo backup run.
func (q *Queries) CreateRun(ctx context.Context, run Run) (uuid.UUID, error) {
	var id uuid.UUID
	err := q.pool.QueryRow(ctx, `
		INSERT INTO backup_run (job_id, instance_id, repository_id, status, bytes_read, bytes_written, duration_seconds, snapshot_id, error, verification_status)
		VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
		RETURNING id`,
		run.JobID, run.InstanceID, run.RepositoryID, run.Status, run.BytesRead, run.BytesWritten, run.DurationSeconds, run.SnapshotID, run.Error, run.VerificationStatus).Scan(&id)
	if err != nil {
		return uuid.Nil, fmt.Errorf("cannot create run: %w", err)
	}
	return id, nil
}

// ListRuns retorna os backup runs.
func (q *Queries) ListRuns(ctx context.Context, jobID *uuid.UUID) ([]Run, error) {
	var rows pgx.Rows
	var err error
	if jobID != nil {
		rows, err = q.pool.Query(ctx, `
			SELECT id, job_id, instance_id, repository_id, started_at, finished_at, status, bytes_read, bytes_written, duration_seconds, snapshot_id, error, verification_status, created_at
			FROM backup_run WHERE job_id = $1 ORDER BY created_at DESC`, *jobID)
	} else {
		rows, err = q.pool.Query(ctx, `
			SELECT id, job_id, instance_id, repository_id, started_at, finished_at, status, bytes_read, bytes_written, duration_seconds, snapshot_id, error, verification_status, created_at
			FROM backup_run ORDER BY created_at DESC`)
	}
	if err != nil {
		return nil, fmt.Errorf("cannot list runs: %w", err)
	}
	defer rows.Close()
	var runs []Run
	for rows.Next() {
		var run Run
		if err := rows.Scan(&run.ID, &run.JobID, &run.InstanceID, &run.RepositoryID, &run.StartedAt, &run.FinishedAt, &run.Status, &run.BytesRead, &run.BytesWritten, &run.DurationSeconds, &run.SnapshotID, &run.Error, &run.VerificationStatus, &run.CreatedAt); err != nil {
			return nil, err
		}
		runs = append(runs, run)
	}
	return runs, rows.Err()
}

// CreateRestoreJob insere um novo restore job.
func (q *Queries) CreateRestoreJob(ctx context.Context, rj RestoreJob) (uuid.UUID, error) {
	var id uuid.UUID
	err := q.pool.QueryRow(ctx, `
		INSERT INTO restore_job (recovery_point_id, target_name, target_project, target_repository, overwrite, status)
		VALUES ($1, $2, $3, $4, $5, $6)
		RETURNING id`,
		rj.RecoveryPointID, rj.TargetName, rj.TargetProject, rj.TargetRepository, rj.Overwrite, rj.Status).Scan(&id)
	if err != nil {
		return uuid.Nil, fmt.Errorf("cannot create restore job: %w", err)
	}
	return id, nil
}

// CreateAudit registra uma entrada de auditoria.
func (q *Queries) CreateAudit(ctx context.Context, a AuditEvent) error {
	_, err := q.pool.Exec(ctx, `
		INSERT INTO audit_log (actor, action, resource, outcome, ip)
		VALUES ($1, $2, $3, $4, $5)`,
		a.Actor, a.Action, a.Resource, a.Outcome, a.IP)
	return err
}

// ListAudit retorna entradas de auditoria.
func (q *Queries) ListAudit(ctx context.Context, limit int) ([]AuditEvent, error) {
	rows, err := q.pool.Query(ctx, `
		SELECT id, actor, action, resource, outcome, ip, timestamp
		FROM audit_log ORDER BY timestamp DESC LIMIT $1`, limit)
	if err != nil {
		return nil, fmt.Errorf("cannot list audit: %w", err)
	}
	defer rows.Close()
	var events []AuditEvent
	for rows.Next() {
		var a AuditEvent
		if err := rows.Scan(&a.ID, &a.Actor, &a.Action, &a.Resource, &a.Outcome, &a.IP, &a.Timestamp); err != nil {
			return nil, err
		}
		events = append(events, a)
	}
	return events, rows.Err()
}