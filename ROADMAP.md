# Roadmap do OpenDPP - Data Protection Platform

**Cloud Computing · Backup & Recovery · IaaS** · [Visão geral](README.md) · [Arquitetura](ARCHITECTURE.md)

O OpenDPP é a ferramenta nativa de backup e disaster recovery do ecossistema OpenVCP. Escrito inteiramente em **Rust** (motor de backup) e **Go** (API e serviços), sobre **Alpine Linux**, consumindo as APIs do OpenVCP Manager e Incus para proteger instâncias LXC e VMs.

Todo o código Java / Spring Boot do `openvcp-backup` legacy foi removido. A plataforma é exclusiva Rust + Go.

Princípios de desenvolvimento:

1. API-first: o frontend conhece somente as APIs do OpenVCP.
2. Nada de dados de backup no PostgreSQL: somente metadados/catálogo.
3. Não executar backup dentro do request HTTP: fila + workers + tarefas assíncronas.
4. Não criar algoritmo próprio de chunking/deduplicação/criptografia/compressão inicialmente.
5. Nunca sobrescrever por padrão: restore exige confirmação explícita.
6. Retention com dry-run.
7. Autorização e auditoria em todos os endpoints.
8. Um passo é considerado concluído apenas quando o cenário é testado.

## 1. Marcos de versão

### v0.1 — Contrato e esqueleto (concluído)

- [x] Contrato OpenAPI v1 congelado (`api/openapi/v1.yaml`)
- [x] Boundary Rust com 501 NOT_IMPLEMENTED explícito em todos os endpoints de tenant
- [x] Health checks `/health/live` e `/health/ready`
- [x] Testes de contrato (rotas, status, envelopes)
- [x] CI verde (cargo fmt, clippy, cargo test, cargo build)
- [x] Binário estático `opendpp` para Alpine x86_64 (musl)

### v0.2 — Catálogo e store (em desenvolvimento)

- [x] Modelos de dados no PostgreSQL (`migrations/V001` a `V003`)
- [x] Backend Go com `control-plane/` (database, catalog, API handlers)
- [x] Frontend React + TypeScript (`frontend/openvcp-dpp-ui/`)
- [x] Repositórios locais (create, list, test, stats) — contrato definido
- [x] Policies CRUD (create, read, update, delete, clone) — contrato definido
- [x] Endpoints de overview, health e métricas básicas — contrato definido
- [ ] Testes de integração com banco descartável
- [ ] CI incluindo Go vet/build e frontend build/test

### v0.3 — Engine e agendamento (planejado)

- [ ] Fila de jobs e pool de workers assíncronos
- [ ] Scheduler de políticas (intervalo e cron)
- [ ] Execução de backup fora do request HTTP
- [ ] Registro de BackupRun
- [ ] Testes de concorrência e idempotência

### v0.4 — Fonte Incus (planejado)

- [ ] Provider Incus: listar instâncias, snapshots, export, restore
- [ ] Criação de snapshot por política
- [ ] Exportação de snapshot para arquivo do repository
- [ ] Testes com Incus real/mock

### v0.5 — Retenção e restore (planejado)

- [ ] Engine de retenção (dry-run e execução)
- [ ] Restore como nova instância (overwrite explícito)
- [ ] Disaster recovery (dr/restore, dr/overview)
- [ ] Download de recovery point
- [ ] Testes de falha e recuperação de worker

### v0.6 — Verificação, métricas e auditoria (planejado)

- [ ] Verificação de integridade (quick/full)
- [ ] Métricas Prometheus (backup_total, bytes, duração, repository capacity)
- [ ] Eventos de plataforma (BACKUP_STARTED, COMPLETED, FAILED, ...)
- [ ] Auditoria (ator, ação, recurso, resultado)
- [ ] Testes de segurança (sem secrets em logs/respostas)

## 2. Contrato de integração com o OpenVCP

O OpenDPP consome as APIs do OpenVCP Manager e Incus:

| Uso no OpenDPP | Endpoint OpenVCP | Observações |
|---|---|---|
| Autenticação de sessão | `POST /api/v1/auth/login` | JWT do Manager |
| Inventário de instâncias | `GET /api/v1/cluster/nodes`, `GET /api/v1/hosts` | Fonte de verdade de instâncias protegíveis |
| Discos locais | `GET /api/v1/disks`, `GET /api/v1/disks/{device}` | Proteção de discos do sistema |
| Redes e interfaces | `GET /api/v1/networks`, `/networks/interfaces` | Conectividade de backup |

## 3. Hierarquia de recursos

```text
Repository
 └─ Policy
     └─ Job
         └─ Run
             └─ Recovery Point
                 └─ Restore Job
```

## 4. Critérios de aceite

- [ ] Dois repositórios de tipos diferentes (local + NFS) podem ser criados e testados.
- [ ] Uma policy com retenção GFS produz recovery points e executa retention sem deletar acidentalmente.
- [ ] Um backup concluído pode ser restaurado como nova instância sem sobrescrever a original.
- [ ] A indisponibilidade de um repository não corrompe jobs existentes.
- [ ] Toda operação autorizada deixa registro auditável.
- [ ] Nenhum dado de backup reside no PostgreSQL.

Os marcos indicam ordem de entrega. Uma caixa marcada registra apenas o cenário testado.