-- OpenDPP - Jobs e runs de backup (v0.2+)

-- Backup jobs (vinculam source, repository, policy, schedule)
CREATE TABLE IF NOT EXISTS backup_job (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name            VARCHAR(128) NOT NULL UNIQUE,
    description     VARCHAR(500),
    source_type     VARCHAR(32)  NOT NULL DEFAULT 'instance', -- instance | all | group
    source_id       VARCHAR(128),                             -- id da instância ou grupo
    repository_id   UUID NOT NULL REFERENCES backup_repository(id),
    policy_id       UUID NOT NULL REFERENCES backup_policy(id),
    schedule_id     UUID,                                     -- referência ao agendamento
    priority        INTEGER NOT NULL DEFAULT 5,               -- 1 (alta) a 10 (baixa)
    concurrency     INTEGER NOT NULL DEFAULT 1,
    status          VARCHAR(32) NOT NULL DEFAULT 'idle',      -- idle | running | completed | failed | cancelled
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Backup runs (execução de um job)
CREATE TABLE IF NOT EXISTS backup_run (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id           UUID NOT NULL REFERENCES backup_job(id) ON DELETE CASCADE,
    instance_id      VARCHAR(128),
    repository_id    UUID NOT NULL REFERENCES backup_repository(id),
    started_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at      TIMESTAMPTZ,
    status           VARCHAR(32) NOT NULL DEFAULT 'queued', -- queued | running | success | failed | cancelled | verifying
    bytes_read       BIGINT DEFAULT 0,
    bytes_written    BIGINT DEFAULT 0,
    duration_seconds INTEGER,
    snapshot_id      VARCHAR(128),
    error            VARCHAR(1000),
    verification_status VARCHAR(32), -- none | quick | full | passed | failed
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Índices
CREATE INDEX IF NOT EXISTS idx_backup_job_status ON backup_job(status);
CREATE INDEX IF NOT EXISTS idx_backup_job_repository ON backup_job(repository_id);
CREATE INDEX IF NOT EXISTS idx_backup_job_policy ON backup_job(policy_id);
CREATE INDEX IF NOT EXISTS idx_backup_run_job ON backup_run(job_id, started_at DESC);
CREATE INDEX IF NOT EXISTS idx_backup_run_status ON backup_run(status);
CREATE INDEX IF NOT EXISTS idx_backup_run_repository ON backup_run(repository_id);