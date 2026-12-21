-- OpenDPP - Restore jobs e auditoria (v0.2+)

-- Restore jobs (operações de restore)
CREATE TABLE IF NOT EXISTS restore_job (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recovery_point_id UUID NOT NULL REFERENCES recovery_point(id),
    target_name       VARCHAR(128) NOT NULL,
    target_project    VARCHAR(128) NOT NULL DEFAULT 'default',
    target_repository UUID REFERENCES backup_repository(id),
    overwrite         BOOLEAN NOT NULL DEFAULT FALSE,
    status            VARCHAR(32) NOT NULL DEFAULT 'queued', -- queued | running | completed | failed | cancelled
    started_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at       TIMESTAMPTZ,
    error             VARCHAR(1000),
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Audit log (quem, operação, recurso, resultado, timestamp)
CREATE TABLE IF NOT EXISTS audit_log (
    id        UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    actor     VARCHAR(128) NOT NULL,
    action    VARCHAR(128) NOT NULL,
    resource  VARCHAR(255) NOT NULL,
    outcome   VARCHAR(32) NOT NULL, -- success | failed | denied
    ip        VARCHAR(45),
    timestamp TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Índices
CREATE INDEX IF NOT EXISTS idx_restore_job_status ON restore_job(status);
CREATE INDEX IF NOT EXISTS idx_restore_job_recovery_point ON restore_job(recovery_point_id);
CREATE INDEX IF NOT EXISTS idx_audit_log_timestamp ON audit_log(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_audit_log_actor ON audit_log(actor);
CREATE INDEX IF NOT EXISTS idx_audit_log_action ON audit_log(action);