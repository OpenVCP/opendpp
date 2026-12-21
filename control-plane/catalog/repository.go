// Package catalog fornece acesso aos dados de catálogo no PostgreSQL.
package catalog

import (
	"context"
	"errors"
	"fmt"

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
	err := q.pool.QueryRow(ctx, `
		SELECT
			(SELECT COUNT(*) FROM backup_policy),
			(SELECT COUNT(*) FROM backup_policy WHERE enabled = TRUE),
			(SELECT COUNT(*) FROM recovery_point),
			(SELECT COUNT(*) FROM recovery_point WHERE status = 'running'),
			(SELECT COALESCE(SUM(archive_size), 0) FROM recovery_point),
			(SELECT created_at::text FROM recovery_point WHERE status = 'completed' ORDER BY created_at DESC LIMIT 1)
		`).Scan(&o.Policies, &o.PoliciesActive, &o.RecoveryPoints, &o.Running, &o.TotalBytes, &o.LastRecoveryPoint)
	if err != nil {
		return nil, fmt.Errorf("cannot get overview: %w", err)
	}
	return &o, nil
}