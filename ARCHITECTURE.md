# OpenDPP - Arquitetura da Plataforma de Backup & Recovery

## 1. Contexto

O repositório `OpenVCP/opendpp` é a ferramenta nativa de **Backup & Recovery** do ecossistema OpenVCP. Escrito inteiramente em **Rust** (engine de backup) e **Go** (API e serviços), executado sobre **Alpine Linux** (musl, OpenRC, APK).

Todo o código Java / Spring Boot do `openvcp-backup` legacy foi removido. Não permanece nenhum arquivo `.java`, `.kt`, `.pom`, `.xml` de Maven nem código gerado pelo Spring. A plataforma é exclusiva Rust + Go.

## 2. Princípios arquiteturais

1. **API-first**: o frontend conhece somente as APIs do OpenVCP. Nunca conversa diretamente com Incus/ZFS/NFS/Ceph/S3.
2. **Camada de orquestração**: OpenDPP executa, controla e gerencia backup/restore; o Manager apenas encaminha.
3. **Nada é armazenado no PostgreSQL**: somente metadados/catálogo. Os dados do backup ficam nos repositories.
4. **Não criar algoritmo próprio**: chunking, deduplicação, criptografia, compressão, formato de repository. Delegar a backend especializado (Restic/Kopia no futuro).
5. **Modularidade com interfaces**: `BackupEngine`, `Repository`, `SourceProvider`, `SnapshotProvider`, `RestoreProvider`, `StorageProvider`.
6. **Nunca executar backup dentro do request HTTP**: fila + workers + tarefas assíncronas.
7. **Nunca sobrescrever por padrão**: restore exige confirmação explícita (`overwrite`).
8. **Retention com dry-run**: nunca deletar sem cálculo, lock e confirmação.
9. **Recuperabilidade fora do OpenVCP**: o repository deve ser recuperável com a ferramenta de backend nativa.
10. **Privilegio mínimo**: nunca rodar como root sem necessidade; sem `sudo ALL`.

## 3. Stack tecnológica

| Camada | Tecnologia |
|---|---|
| Linguagem | Rust (edição 2021, musl/Alpine) |
| Build | Cargo, workspaces |
| Banco | PostgreSQL (metadados apenas) |
| Migrações | SQL versionadas (`migrations/`) |
| Contrato API | OpenAPI 3.x (`api/openapi/v1.yaml`) |
| Serialização | JSON (serde) |
| Logging | Estruturado (tracing / slog-style) |
| CLI | `opendpp` binário estático |
| Sistema base | Alpine Linux (musl, OpenRC, APK) |
| Incus | Socket Unix local + REST API |
| Engine backup | Integração com backend especializado (Restic/Kopia futuro) |

## 4. Estrutura de diretórios

```text
opendpp/
├── api/openapi/v1.yaml            # Contrato v0 da API REST
├── cmd/opendpp/                   # Binário principal (server + worker + CLI)
├── internal/
│   ├── api/                       # Boundary HTTP (handlers, rotas, middleware)
│   ├── config/                    # Carregamento YAML + variáveis de ambiente
│   ├── auth/                      # Autenticação e autorização (RBAC, tokens)
│   ├── audit/                     # Log de auditoria (quem, operação, recurso, resultado)
│   ├── monitoring/                # Métricas e health checks (/health/live, /ready)
│   ├── events/                    # Eventos de plataforma (BACKUP_STARTED, ...)
│   ├── backup/                    # Orquestração de jobs e runs (fila + workers)
│   ├── engine/                    # Abstração do motor de backup (interfaces)
│   ├── repository/                # Abstração de repositories (local, NFS, S3, Ceph)
│   ├── incus/                     # Provider Incus (snapshot, export, restore)
│   ├── snapshot/                  # Gerenciamento de snapshots
│   ├── restore/                   # Operações de restore (DR, novo nome, outro host)
│   ├── retention/                 # Engine de retenção (GFS, dry-run)
│   ├── scheduler/                 # Agendamento de políticas (cron/intervalo)
│   ├── verification/              # Verificação de integridade (quick/full)
│   ├── encryption/                # Integração com criptografia do engine
│   ├── compression/               # Integração com compressão do engine
│   ├── workers/                   # Pool de workers assíncronos
│   ├── locks/                     # Locks distribuídos (PostgreSQL advisory)
│   └── store/                     # Catálogo local (metadados no PostgreSQL)
├── migrations/                    # Migrações SQL versionadas
├── configs/                       # Exemplos de config.yaml
├── deployments/                   # systemd units, Dockerfile, docker-compose
├── scripts/                       # Scripts de instalação/operacionais
├── docs/                          # Documentação (ARCHITECTURE, API, SECURITY, ...)
├── tests/                         # Testes unitários e de integração
├── os/                            # Alpine appliance (os-release, stage-ovc.sh)
├── Cargo.toml                     # Workspace Rust
├── Cargo.lock                     # Lockfile Rust
└── README.md
```

## 5. Modelo de dados (metadados no PostgreSQL)

Tabelas iniciais (metadados apenas, PostgreSQL):

- `backup_policy`: o que proteger, quando, quanto reter (id, name, target_type, target, project, interval/cron, retention, enabled, status)
- `recovery_point`: ponto-in-time produzido por cada run (id, policy_id, instance_name, project, archive_path, archive_size, status, fingerprint)
- `backup_repository`: repositories configurados (id, name, type, endpoint, path, capacity, status, encryption)
- `backup_job`: vincula source, repository, policy, schedule
- `backup_run`: execução de um job (status, bytes, duração, erro)
- `restore_job`: operações de restore (target, overwrite, status)
- `backup_event`: eventos de plataforma
- `audit_log`: auditoria (ator, ação, recurso, resultado, timestamp)
- `locks`: locks distribuídos (PostgreSQL advisory locks)

## 6. Contrato da API (v0)

A API segue o padrão do OpenVCP (`/api/v1`, envelope `{"data": [...]}`, JWT bearer, 501 NOT_IMPLEMENTED para endpoints não implementados).

Endpoints v0 (congelados):
- `GET /health/live`, `GET /health/ready`
- `POST /api/v1/auth/login`
- `GET/POST /api/v1/policies`, `GET/PUT/DELETE /api/v1/policies/{id}`, `POST /api/v1/policies/{id}/run`
- `GET /api/v1/recovery-points`, `DELETE /api/v1/recovery-points/{id}`, `POST /api/v1/recovery-points/{id}/restore`, `GET /api/v1/recovery-points/{id}/download`
- `GET /api/v1/repositories`, `POST /api/v1/repositories`, `GET/PUT/DELETE /api/v1/repositories/{id}`, `POST /api/v1/repositories/{id}/test`
- `GET /api/v1/instances`, `GET /api/v1/overview`, `GET /api/v1/health`, `GET /api/v1/metrics`
- `POST /api/v1/dr/restore`, `GET /api/v1/dr/overview`

## 7. Plano de implementação (MVP)

O desenvolvimento é incremental. Após cada etapa: implementar → compilar → testar → corrigir → validar → documentar.

| Fase | Entrega |
|---|---|
| v0.1 - Contrato e esqueleto | OpenAPI v1, boundary Rust com 501 explícito, health checks, testes de contrato, CI |
| v0.2 - Catálogo e store | Modelos de dados, PostgreSQL, repositórios locais, policies CRUD |
| v0.3 - Engine e agendamento | Fila de jobs, workers, scheduler (cron/intervalo), execução assíncrona |
| v0.4 - Fonte Incus | Provider Incus (listar instâncias, snapshots, export, restore) |
| v0.5 - Retenção e restore | Engine de retenção (dry-run), restore como nova instância, DR |
| v0.6 - Verificação e métricas | Verificação de integridade, métricas Prometheus, eventos, auditoria |

## 8. Critérios de sucesso do MVP

1. Criar repository local
2. Testar repository
3. Criar policy (daily=7, weekly=4, monthly=3)
4. Criar Backup Job, selecionar instance Incus
5. Agendar backup
6. Executar backup manualmente
7. Criar snapshot
8. Enviar backup ao repository
9. Registrar BackupRun
10. Verificar backup
11. Listar backups
12. Executar retention dry-run
13. Executar retention
14. Selecionar backup
15. Restaurar como nova instance
16. Registrar RestoreJob
17. Mostrar sucesso/erro
18. Consultar logs
19. Consultar métricas
Tudo através da API.
