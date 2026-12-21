-- OpenDPP - Schema inicial de metadados (apenas catálogo, nunca dados de backup)
-- Tabelas para v0.2: Catálogo e store

-- Repositórios de backup (local, NFS, S3, Ceph)
CREATE TABLE IF NOT EXISTS backup_repository (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name            VARCHAR(128) NOT NULL UNIQUE,
    description     VARCHAR(500),
    type            VARCHAR(32)  NOT NULL DEFAULT 'LOCAL', -- LOCAL | NFS | S3 | S3_COMPATIBLE | CEPH
    endpoint        VARCHAR(500),
    path            VARCHAR(1000) NOT NULL,
    capacity        BIGINT,                       -- capacidade física em bytes
    free_space      BIGINT,                       -- espaço disponível em bytes
    encryption      BOOLEAN NOT NULL DEFAULT FALSE,
    compression     BOOLEAN NOT NULL DEFAULT FALSE,
    immutable       BOOLEAN NOT NULL DEFAULT FALSE,
    status          VARCHAR(32) NOT NULL DEFAULT 'online', -- online | offline | degraded | maintenance
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Políticas de backup (o que proteger, quando, quanto reter)
CREATE TABLE IF NOT EXISTS backup_policy (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name             VARCHAR(128) NOT NULL UNIQUE,
    description      VARCHAR(500),
    target_type      VARCHAR(32)  NOT NULL DEFAULT 'instance', -- instance | all
    target           VARCHAR(128),                             -- nome da instância ou '*'
    project          VARCHAR(128) NOT NULL DEFAULT 'default',
    interval_minutes INTEGER NOT NULL DEFAULT 1440,
    cron             VARCHAR(64),
    retention_count  INTEGER NOT NULL DEFAULT 7,
    enabled          BOOLEAN NOT NULL DEFAULT TRUE,
    status           VARCHAR(32) NOT NULL DEFAULT 'idle',      -- idle | running | error
    last_status      VARCHAR(16),
    last_error       VARCHAR(1000),
    last_run_at      TIMESTAMPTZ,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Recovery points (pontos-in-time produzidos por cada run)
CREATE TABLE IF NOT EXISTS recovery_point (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    policy_id     UUID NOT NULL REFERENCES backup_policy(id) ON DELETE CASCADE,
    instance_name VARCHAR(128) NOT NULL,
    project       VARCHAR(128) NOT NULL DEFAULT 'default',
    repository_id UUID NOT NULL REFERENCES backup_repository(id),
    archive_path  VARCHAR(1000),
    archive_size  BIGINT NOT NULL DEFAULT 0,
    status        VARCHAR(16) NOT NULL DEFAULT 'running', -- running | completed | failed
    error         VARCHAR(1000),
    snapshot_name VARCHAR(128),
    image_fingerprint VARCHAR(128),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    completed_at  TIMESTAMPTZ
);

-- Índices para consultas frequentes
CREATE INDEX IF NOT EXISTS idx_backup_repository_type ON backup_repository(type);
CREATE INDEX IF NOT EXISTS idx_backup_repository_status ON backup_repository(status);
CREATE INDEX IF NOT EXISTS idx_backup_policy_enabled ON backup_policy(enabled);
CREATE INDEX IF NOT EXISTS idx_backup_policy_status ON backup_policy(status);
CREATE INDEX IF NOT EXISTS idx_recovery_point_policy ON recovery_point(policy_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_recovery_point_instance ON recovery_point(instance_name, project);
CREATE INDEX IF NOT EXISTS idx_recovery_point_status ON recovery_point(status);
CREATE INDEX IF NOT EXISTS idx_recovery_point_repository ON recovery_point(repository_id);