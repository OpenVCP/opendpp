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
	ID            uuid.UUID `json:"id"`
	Name          string    `json:"name"`
	Description   string    `json:"description,omitempty"`
	TargetType    string    `json:"target_type"`    // instance | all
	Target        string    `json:"target,omitempty"`
	Project       string    `json:"project"`
	IntervalMin   int       `json:"interval_minutes"`
	Cron          string    `json:"cron,omitempty"`
	RetentionCnt  int       `json:"retention_count"`
	Enabled       bool      `json:"enabled"`
	Status        string    `json:"status"`          // idle | running | error
	LastStatus    string    `json:"last_status,omitempty"`
	LastError     string    `json:"last_error,omitempty"`
	LastRunAt     *time.Time `json:"last_run_at,omitempty"`
	CreatedAt     time.Time `json:"created_at"`
	UpdatedAt     time.Time `json:"updated_at"`
}

// RecoveryPoint representa um ponto-in-time produzido por um run de backup.
type RecoveryPoint struct {
	ID                uuid.UUID `json:"id"`
	PolicyID          uuid.UUID `json:"policy_id"`
	InstanceName      string    `json:"instance_name"`
	Project           string    `json:"project"`
	RepositoryID      uuid.UUID `json:"repository_id"`
	ArchivePath       string    `json:"archive_path,omitempty"`
	ArchiveSize       int64     `json:"archive_size"`
	Status            string    `json:"status"`          // running | completed | failed
	Error             string    `json:"error,omitempty"`
	SnapshotName      string    `json:"snapshot_name,omitempty"`
	ImageFingerprint  string    `json:"image_fingerprint,omitempty"`
	CreatedAt         time.Time `json:"created_at"`
	CompletedAt       *time.Time `json:"completed_at,omitempty"`
}

// Overview contém métricas gerais de proteção de dados.
type Overview struct {
	Policies         int     `json:"policies"`
	PoliciesActive   int     `json:"policies_active"`
	RecoveryPoints   int     `json:"recovery_points"`
	Running          int     `json:"running"`
	TotalBytes       int64   `json:"total_bytes"`
	LastRecoveryPoint *string `json:"last_recovery_point,omitempty"`
	Store            *StoreInfo `json:"store,omitempty"`
}

// StoreInfo contém informações do repositório local.
type StoreInfo struct {
	Path      string `json:"path"`
	Type      string `json:"type"`
	Status    string `json:"status"`
	Capacity  int64  `json:"capacity"`
	FreeSpace int64  `json:"free_space"`
	Archives  int    `json:"archives"`
	BackupBytes int64 `json:"backup_bytes"`
}