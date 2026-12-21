# OpenDPP - Open Data Protection Platform

**Protect. Verify. Recover.**

OpenDPP é a plataforma nativa de **Backup & Disaster Recovery** do ecossistema OpenVCP. Escrito inteiramente em **Rust** (motor de backup) e **Go** (API e serviços), sobre **Alpine Linux**, consumindo as APIs do OpenVCP Manager e Incus para proteger instâncias LXC e VMs.

Todo o código Java / Spring Boot do `openvcp-backup` legacy foi removido. Não permanece nenhum arquivo `.java`, `.kt`, `.pom` nem código gerado pelo Spring. A plataforma é exclusiva Rust + Go.

## Posição no ecossistema

| Produto | Responsabilidade |
|---|---|
| OpenVCP | Virtualização e HCI (QEMU+KVM, LXC, SDS, SDN) |
| OpenCCP | Cloud Computing e Multi-Tenancy |
| OpenVNP | SDN e segurança de redes |
| **OpenDPP** | **Backup, Deduplicação, Replicação, Verificação, Recuperação e Disaster Recovery** |
| OpenVCP Observability | Observabilidade |
| OVC | CLI unificada |

OpenDPP é um **appliance independente**: OpenVCP continua funcionando sem OpenDPP, e OpenDPP pode proteger múltiplos clusters OpenVCP com domínio de armazenamento e recuperação independente.

## Stack tecnológica

| Camada | Tecnologia |
|---|---|
| Sistema base | OpenVCP OS - Alpine Linux (musl, OpenRC, APK) |
| Kernel | OpenVCP Kernel - Linux LTS customizado (x86_64) |
| Gerenciamento / API | Go |
| Motor de backup | Rust |
| Frontend | React + TypeScript (Vite) |
| Banco de metadados | PostgreSQL (somente catálogo, nunca dados de backup) |
| API | REST / OpenAPI 3.x |
| Comunicação interna | gRPC / Protobuf |
| Transporte seguro | TLS 1.3 / mTLS |
| Hash de integridade | SHA-256 / BLAKE3 |
| Compressão | Zstandard |
| Criptografia | AES-256-GCM (via crate auditada, nenhuma primitiva própria) |
| Storage local | ZFS, ext4 ou XFS |
| Storage distribuído | Ceph (opcional) |
| Object Storage | S3 compatível |
| CLI | OVC (`ovc bk`) |
| TUI | VCPUI |

## Estrutura do repositório

```text
opendpp/
├── api/openapi/v1.yaml          # Contrato v0 congelado (auth, policies, recovery points, repositories, instances, DR)
├── engine/                      # Motor de backup em Rust (chunker, dedup, compression, crypto, manifest, verification)
├── control-plane/               # Backend Go (API, banco, catálogo, agendador)
│   ├── go.mod
│   ├── database/store.go
│   ├── catalog/models.go
│   ├── catalog/repository.go
│   ├── api/handlers.go
│   └── manager/main.go
├── frontend/openvcp-dpp-ui/     # Frontend React + TypeScript (Vite)
│   ├── package.json
│   ├── vite.config.ts
│   ├── src/main.tsx
│   ├── src/App.tsx
│   ├── src/services/api.ts
│   └── src/theme/index.css
├── migrations/                  # Migrações SQL versionadas (PostgreSQL)
│   ├── V001__initial_schema.sql
│   ├── V002__jobs_and_runs.sql
│   └── V003__restore_and_audit.sql
├── .github/workflows/ci.yml     # CI: cargo fmt, clippy, test, build + go vet + frontend
├── tests/                       # Testes unitários e de integração
├── docs/                        # Documentação (ARCHITECTURE, API, SECURITY, ...)
├── os/                          # Alpine appliance (os-release, stage-ovc.sh)
├── LICENSE                      # Apache 2.0
├── README.md                    # Este arquivo
├── ROADMAP.md                   # Marcos v0.1.0 a v1.0.0
├── Cargo.toml                   # Workspace Rust
└── Cargo.lock                   # Lockfile Rust
```

## Contrato da API (v0)

A API segue o padrão OpenVCP (`/api/v1`, envelope `{"data": [...]}`, JWT bearer, `501 NOT_IMPLEMENTED` para endpoints não implementados).

Endpoints v0 congelados:
- `GET /health/live`, `GET /health/ready`
- `POST /api/v1/auth/login`
- `GET/POST/PUT/DELETE /api/v1/policies{/{id}}`, `POST /api/v1/policies/{id}/run`
- `GET/DELETE /api/v1/recovery-points{/{id}}`, `GET /api/v1/recovery-points/{id}/download`, `POST /api/v1/recovery-points/{id}/restore`
- `GET/POST/PUT/DELETE /api/v1/repositories{/{id}}`, `POST /api/v1/repositories/{id}/test`, `POST /api/v1/repositories/{id}/verify`
- `GET /api/v1/instances`, `GET /api/v1/overview`, `GET /api/v1/health`, `GET /api/v1/metrics`
- `POST /api/v1/dr/restore`, `GET /api/v1/dr/overview`

## Desenvolvimento

O desenvolvimento é incremental. Após cada etapa: implementar → compilar → testar → corrigir → validar → documentar.

```sh
# Rust
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release

# Go
cd control-plane && go vet ./... && go build ./...

# Frontend
cd frontend/openvcp-dpp-ui && npm install && npx tsc --noEmit && npm run build
```

O binário de release fica em `target/release/opendpp-engine`.

## Critérios de sucesso do MVP (v0.1.0)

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

## Licença

Apache 2.0 - veja [LICENSE](LICENSE).