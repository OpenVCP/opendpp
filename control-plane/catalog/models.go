// Package catalog contém os modelos de dados do catálogo do OpenDPP.
package catalog

import (
	"time"

	"github.com/google/uuid"
)

// Repository representa um repositório de backup.
type Repository struct {
	ID          uuid.UUID `json:"id"`
	Name        string    `json:"name"`
	Description string    `json:"description,omitempty"`
	Type        string    `json:"type"`            // LOCAL | NFS | S3 | S3_COMPATIBLE | CEPH
	Endpoint    string    `json:"endpoint,omitempty"`
	Path        string    `json:"path"`
	Capacity    *int64    `json:"capacity,omitempty"`
	FreeSpace   *int64    `json:"free_space,omitempty"`
	Encryption  bool      `json:"encryption"`
	Compression bool      `json:"compression"`
	Immutable   bool      `json:"immutable"`
	Status      string    `json:"status"`          // online | offline | degraded | maintenance
	CreatedAt   time.Time `json:"created_at"`
	UpdatedAt   time.Time `json:"updated_at"`
}

// Policy representa uma política de backup.
type Policy struct {
	ID            uuid.UUID  `json:"id"`
	Name          string     `json:"name"`
	Description   string     `json:"description,omitempty"`
	TargetType    string     `json:"target_type"`    // instance | all
	Target        string     `json:"target,omitempty"`
	Project       string     `json:"project"`
	IntervalMin   int        `json:"interval_minutes"`
	Cron          string     `json:"cron,omitempty"`
	RetentionCnt  int        `json:"retention_count"`
	Enabled       bool       `json:"enabled"`
	Status        string     `json:"status"`          // idle | running | error
	LastStatus    string     `json:"last_status,omitempty"`
	LastError     string     `json:"last_error,omitempty"`
	LastRunAt     *time.Time `json:"last_run_at,omitempty"`
	CreatedAt     time.Time  `json:"created_at"`
	UpdatedAt     time.Time  `json:"updated_at"`
}

// RecoveryPoint representa um ponto-in-time produzido por um run de backup.
type RecoveryPoint struct {
	ID                uuid.UUID  `json:"id"`
	PolicyID          uuid.UUID  `json:"policy_id"`
	InstanceName      string     `json:"instance_name"`
	Project           string     `json:"project"`
	RepositoryID      uuid.UUID  `json:"repository_id"`
	ArchivePath       string     `json:"archive_path,omitempty"`
	ArchiveSize       int64      `json:"archive_size"`
	Status            string     `json:"status"`          // running | completed | failed
	Error             string     `json:"error,omitempty"`
	SnapshotName      string     `json:"snapshot_name,omitempty"`
	ImageFingerprint  string     `json:"image_fingerprint,omitempty"`
	CreatedAt         time.Time  `json:"created_at"`
	CompletedAt       *time.Time `json:"completed_at,omitempty"`
}

// Overview contém métricas gerais de proteção de dados.
type Overview struct {
	Policies          int        `json:"policies"`
	PoliciesActive    int        `json:"policies_active"`
	RecoveryPoints    int        `json:"recovery_points"`
	Running           int        `json:"running"`
	TotalBytes        int64      `json:"total_bytes"`
	LastRecoveryPoint *string    `json:"last_recovery_point,omitempty"`
	Store             *StoreInfo `json:"store,omitempty"`
}

// StoreInfo contém informações do repositório local.
type StoreInfo struct {
	Path       string `json:"path"`
	Type       string `json:"type"`
	Status     string `json:"status"`
	Capacity   int64  `json:"capacity"`
	FreeSpace  int64  `json:"free_space"`
	Archives   int    `json:"archives"`
	BackupBytes int64 `json:"backup_bytes"`
}

// Job representa um job de backup.
type Job struct {
	ID           uuid.UUID `json:"id"`
	Name         string    `json:"name"`
	Description  string    `json:"description,omitempty"`
	SourceType   string    `json:"source_type"`   // instance | all | group
	SourceID     string    `json:"source_id,omitempty"`
	RepositoryID uuid.UUID `json:"repository_id"`
	PolicyID     uuid.UUID `json:"policy_id"`
	ScheduleID   *uuid.UUID `json:"schedule_id,omitempty"`
	Priority     int       `json:"priority"`
	Concurrency  int       `json:"concurrency"`
	Status       string    `json:"status"`         // idle | running | completed | failed | cancelled
	CreatedAt    time.Time `json:"created_at"`
	UpdatedAt    time.Time `json:"updated_at"`
}

// Run representa uma execução de backup.
type Run struct {
	ID                uuid.UUID  `json:"id"`
	JobID             uuid.UUID  `json:"job_id"`
	InstanceID        string     `json:"instance_id,omitempty"`
	RepositoryID      uuid.UUID  `json:"repository_id"`
	StartedAt         time.Time  `json:"started_at"`
	FinishedAt        *time.Time `json:"finished_at,omitempty"`
	Status            string     `json:"status"`         // queued | running | success | failed | cancelled | verifying
	BytesRead         int64      `json:"bytes_read"`
	BytesWritten      int64      `json:"bytes_written"`
	DurationSeconds   *int       `json:"duration_seconds,omitempty"`
	SnapshotID        string     `json:"snapshot_id,omitempty"`
	Error             string     `json:"error,omitempty"`
	VerificationStatus string     `json:"verification_status,omitempty"`
	CreatedAt         time.Time  `json:"created_at"`
}

// RestoreJob representa uma operação de restore.
type RestoreJob struct {
	ID               uuid.UUID `json:"id"`
	RecoveryPointID  uuid.UUID `json:"recovery_point_id"`
	TargetName       string    `json:"target_name"`
	TargetProject    string    `json:"target_project"`
	TargetRepository *uuid.UUID `json:"target_repository,omitempty"`
	Overwrite        bool      `json:"overwrite"`
	Status           string    `json:"status"`          // queued | running | completed | failed | cancelled
	StartedAt        time.Time `json:"started_at"`
	FinishedAt       *time.Time `json:"finished_at,omitempty"`
	Error            string    `json:"error,omitempty"`
	CreatedAt        time.Time `json:"created_at"`
}

// AuditEvent representa uma entrada de auditoria.
type AuditEvent struct {
	ID        uuid.UUID `json:"id"`
	Actor     string    `json:"actor"`
	Action    string    `json:"action"`
	Resource  string    `json:"resource"`
	Outcome   string    `json:"outcome"`    // success | failed | denied
	IP        string    `json:"ip,omitempty"`
	Timestamp time.Time `json:"timestamp"`
}