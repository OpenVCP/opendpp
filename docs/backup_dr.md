# PROMPT MESTRE - DESENVOLVIMENTO DO OPENVCP BACKUP

## 1. CONTEXTO DO PROJETO

Você é um engenheiro de software sênior especializado em:

* Go
* Linux
* Incus
* LXC
* ZFS
* NFS
* Ceph
* S3/Object Storage
* sistemas distribuídos
* backup e disaster recovery
* REST APIs
* PostgreSQL
* sistemas de jobs assíncronos
* observabilidade
* segurança de infraestrutura

Você deverá projetar e implementar um novo componente da plataforma OpenVCP chamado:
------------------------------------------------------------------------------------
# # OpenVCP Backup
- o openvcp-backup deve ser um APLICANCE LXC COMPLETO! (EQUIVALENTE AO VEEAM BACKUP & RECOVERY) completamente integrado com o openvcp-manager (integrado VIA backend, e tambem via UI openvcp-ui ( pelo frontend )
- UM LXC usando rocky linux 10.2 completamente HARDENIZADO PRA O PROPÓSITO DE BACKUPS! (POR PADRÃO O OPENVCP-BACKUP DEVE TER DOIS DISCOS)
- EXECUTE COMPLETAMENTE!



# OpenVCP Backup

O OpenVCP Backup será uma plataforma de Backup & Recovery integrada ao OpenVCP Manager.

O objetivo NÃO é criar simplesmente um script de backup.

O objetivo é criar uma plataforma de gerenciamento de backups semelhante conceitualmente a soluções como Veeam Backup, Proxmox Backup Server e outras plataformas profissionais, porém inicialmente focada em:

* Incus
* containers LXC
* VMs gerenciadas pelo Incus
* ZFS
* NFS
* S3/S3-compatible
* Ceph
* filesystem local

A arquitetura deverá permitir expansão futura para outros hypervisors, sistemas de storage e backends.

---

# 2. PRINCÍPIO FUNDAMENTAL

O frontend do OpenVCP NÃO deverá conversar diretamente com Incus, ZFS, NFS, Ceph ou qualquer mecanismo de backup.

A arquitetura deverá ser:

Frontend
↓
OpenVCP Manager API
↓
OpenVCP Backup API
↓
Backup Engine
↓
Incus / ZFS / Repository

O frontend conhece somente as APIs do OpenVCP.

O OpenVCP Manager será a camada de gerenciamento/orquestração.

O OpenVCP Backup será responsável pela execução, controle e gerenciamento de operações de backup e restore.

---

# 3. OBJETIVOS

O sistema deverá permitir:

1. Criar Backup Jobs.
2. Editar Backup Jobs.
3. Excluir Backup Jobs.
4. Executar Backup Jobs manualmente.
5. Agendar Backup Jobs.
6. Criar políticas de retenção.
7. Criar repositories.
8. Testar repositories.
9. Monitorar repositories.
10. Criar snapshots.
11. Executar backups incrementais.
12. Executar backups completos.
13. Armazenar backups localmente.
14. Armazenar backups em NFS.
15. Armazenar backups em S3.
16. Armazenar backups em S3-compatible.
17. Armazenar backups em Ceph/Object Gateway.
18. Criptografar backups.
19. Comprimir backups.
20. Deduplicar dados através de backend especializado.
21. Verificar integridade dos backups.
22. Restaurar uma instância inteira.
23. Restaurar uma instância com novo nome.
24. Restaurar em outro host.
25. Restaurar em outro cluster.
26. Restaurar arquivos individualmente quando suportado.
27. Visualizar histórico de backups.
28. Visualizar logs.
29. Visualizar erros.
30. Visualizar consumo de storage.
31. Criar políticas de retenção.
32. Criar políticas de verificação.
33. Configurar backup immutable quando o backend suportar.
34. Implementar RBAC.
35. Implementar auditoria.
36. Implementar métricas.
37. Implementar health checks.
38. Implementar HA futuramente.
39. Permitir múltiplos repositories.
40. Permitir múltiplos clusters/hosts Incus.

---

# 4. STACK TECNOLÓGICA

Utilizar preferencialmente:

Backend:

* Go
* Go modules
* REST API
* PostgreSQL
* UUID
* context.Context
* structured logging

API:

* REST
* JSON
* OpenAPI 3.x

Frontend:

* integrar posteriormente ao frontend existente do OpenVCP
* não criar lógica de infraestrutura no frontend

Storage:

* filesystem
* ZFS
* NFS
* S3
* S3-compatible
* Ceph

Backup engine:

A primeira implementação deverá utilizar um backend externo especializado em backup, preferencialmente Restic ou Kopia.

IMPORTANTE:

Não implementar inicialmente um algoritmo próprio de:

* chunking
* deduplicação
* criptografia de backup
* compressão
* repository format

Essas funções deverão ser delegadas a um backend especializado.

O OpenVCP Backup deverá funcionar como uma camada de gerenciamento/orquestração.

---

# 5. ARQUITETURA

Criar uma arquitetura modular.

Estrutura inicial:

openvcp-backup/

```
cmd/
    openvcp-backup/

internal/

    api/
    backup/
    repository/
    engine/
    incus/
    zfs/
    storage/
    snapshot/
    restore/
    retention/
    scheduler/
    verification/
    encryption/
    compression/
    workers/
    events/
    audit/
    auth/
    monitoring/
    config/

pkg/

    api/
    models/
    types/

migrations/

configs/

deployments/

scripts/

docs/

tests/

Dockerfile

Makefile

go.mod

README.md
```

---

# 6. PRINCÍPIO DE MODULARIDADE

O sistema deverá utilizar interfaces.

Por exemplo:

type BackupEngine interface

type Repository interface

type SourceProvider interface

type SnapshotProvider interface

type RestoreProvider interface

type StorageProvider interface

Isso permitirá trocar o backend sem reescrever o sistema.

Exemplo:

Backup Engine

```
ResticEngine
KopiaEngine
NativeEngine (futuro)
```

Repository

```
LocalRepository
NFSRepository
S3Repository
CephRepository
```

Source

```
IncusSource
ZFSSource
FutureVMwareSource
FutureCloudStackSource
```

---

# 7. BACKUP ENGINE

Criar uma abstração:

BackupEngine

Responsabilidades:

* iniciar backup
* cancelar backup
* verificar backup
* listar snapshots
* remover snapshots
* restaurar
* verificar repository
* obter estatísticas

Interface conceitual:

Backup()

Restore()

Verify()

Prune()

Forget()

Snapshots()

Stats()

Check()

O engine NÃO deverá conhecer detalhes da API HTTP.

Ele deverá trabalhar internamente com modelos Go.

---

# 8. INCUS PROVIDER

Criar um provider específico para Incus.

Responsabilidades:

* conectar ao Incus
* listar instances
* obter informações da instance
* obter estado
* iniciar/parar instance
* criar snapshot
* listar snapshots
* remover snapshot
* exportar instance
* restaurar instance
* obter storage pool
* obter informações do cluster

Não colocar chamadas Incus diretamente nos handlers HTTP.

Fluxo:

API
↓
Service
↓
Incus Provider
↓
Incus API/CLI

---

# 9. ZFS PROVIDER

Criar provider ZFS.

Responsabilidades:

* listar pools
* listar datasets
* obter uso
* criar snapshot
* destruir snapshot
* listar snapshots
* enviar snapshot
* receber snapshot
* verificar estado do pool
* verificar espaço livre

Comandos poderão ser executados via wrappers controlados.

Exemplo:

zpool list

zpool status

zfs list

zfs snapshot

zfs destroy

zfs send

zfs receive

IMPORTANTE:

Nunca concatenar argumentos diretamente provenientes do usuário em shell commands.

Utilizar exec.CommandContext() com argumentos separados.

---

# 10. REPOSITORIES

Repository é um dos objetos principais do sistema.

Um repository deverá possuir:

id
name
description
type
endpoint
path
capacity
free_space
status
encryption
compression
immutable
created_at
updated_at

Tipos:

LOCAL

NFS

S3

S3_COMPATIBLE

CEPH

FUTURE

---

# 11. LOCAL REPOSITORY

Exemplo:

/var/lib/openvcp-backup/repository01

Características:

* filesystem local
* permissões restritas
* suporte a XFS/ext4/ZFS
* health check
* espaço total
* espaço utilizado
* espaço disponível

---

# 12. NFS REPOSITORY

Configuração:

server
export
mount_point
options

Exemplo:

server: 10.10.10.20

export: /backup/openvcp

mount_point:

/mnt/openvcp-backup

O sistema deverá:

* verificar conectividade
* verificar montagem
* verificar permissões
* verificar espaço
* verificar leitura
* verificar escrita
* verificar disponibilidade

Não montar NFS em cada execução de backup.

Criar mecanismo controlado de mount/unmount ou utilizar mount persistente previamente configurado.

---

# 13. S3 REPOSITORY

Configuração:

endpoint
bucket
region
access_key
secret_key
prefix
tls
path_style

NUNCA armazenar secrets em texto puro.

Credenciais deverão ser armazenadas utilizando mecanismo seguro.

A API nunca deverá retornar secret_key.

---

# 14. CEPH

Preparar arquitetura para:

* CephFS
* Ceph Object Gateway / S3

Não assumir que "Ceph" é um único backend.

Modelar:

CEPHFS

CEPH_S3

---

# 15. BACKUP JOB

Criar entidade:

BackupJob

Campos:

id
name
description
enabled
source_type
source_id
repository_id
policy_id
schedule_id
priority
concurrency
status
created_at
updated_at

Um Job deverá permitir selecionar:

* cluster
* host
* instance
* grupo de instances
* labels/tags

Exemplo:

Job:

"Produção Containers"

Source:

Incus Cluster

Instances:

openvcp-api
openvcp-db
openvcp-ui

Repository:

backup-nfs-01

Policy:

critical

Schedule:

02:00 diariamente

---

# 16. SELEÇÃO DE INSTANCES

Permitir:

Instance individual

Grupo

Regex

Labels

Tags

Todos os containers

Todos os containers de determinado projeto

Todos os containers de determinado host

Exemplo:

include:

environment=production

exclude:

temporary=true

---

# 17. BACKUP POLICY

Criar entidade:

BackupPolicy

Campos:

id
name
compression
encryption
verification
retention
repository
immutable
created_at
updated_at

---

# 18. RETENTION

Implementar GFS:

Daily
Weekly
Monthly
Yearly

Exemplo:

Daily: 14
Weekly: 8
Monthly: 12
Yearly: 3

O sistema deverá determinar automaticamente quais backups podem ser removidos.

Nunca apagar backup sem:

* policy
* cálculo de retenção
* lock
* confirmação interna

---

# 19. SCHEDULE

Criar scheduler interno.

Suportar:

cron

Exemplos:

0 2 * * *

0 */6 * * *

30 1 * * 0

O scheduler deverá:

* carregar jobs habilitados
* calcular próxima execução
* criar execution
* impedir execução duplicada
* respeitar concurrency
* registrar eventos

---

# 20. BACKUP RUN

Cada execução deverá criar:

BackupRun

Campos:

id
job_id
instance_id
repository_id
started_at
finished_at
status
bytes_read
bytes_written
duration
snapshot_id
error
verification_status

Status:

QUEUED

RUNNING

SUCCESS

FAILED

CANCELLED

WARNING

VERIFYING

---

# 21. WORKER ENGINE

Não executar backup diretamente dentro do request HTTP.

Errado:

POST /backup/jobs/123/run

→ executar backup

Correto:

POST /backup/jobs/123/run

→ criar BackupRun

→ colocar na fila

→ retornar

Worker:

queue

→ worker

→ snapshot

→ backup engine

→ verify

→ retention

→ finalizar

---

# 22. CONCORRÊNCIA

Criar controle de workers.

Exemplo:

workers: 4

Permitir:

global concurrency

repository concurrency

host concurrency

instance concurrency

Isso evitará saturação do storage.

---

# 23. SNAPSHOT

Fluxo recomendado:

Instance

↓

pre-backup hook

↓

snapshot

↓

backup

↓

verify

↓

post-backup hook

↓

manter/remover snapshot

O snapshot deverá receber nome único.

Exemplo:

openvcp-backup-<timestamp>-<uuid>

---

# 24. CONSISTÊNCIA

Suportar modos:

CRASH_CONSISTENT

APPLICATION_CONSISTENT

STOPPED

SNAPSHOT

O padrão deverá ser seguro para containers.

Não assumir que parar a instance é sempre necessário.

---

# 25. RESTORE

Criar RestoreJob.

Campos:

id
backup_id
target_host
target_project
target_storage
target_instance_name
network_mode
overwrite
status
started_at
finished_at
error

---

# 26. MODOS DE RESTORE

Implementar:

1. Restore original.

2. Restore como nova instance.

3. Restore em outro host.

4. Restore em outro cluster.

5. Restore com novo nome.

6. Restore de arquivos, quando suportado pelo backend.

---

# 27. RESTORE SAFETY

Por padrão:

overwrite = false

Se a instance já existir:

não sobrescrever automaticamente.

Exigir operação explícita.

Implementar:

--overwrite

ou equivalente na API.

---

# 28. BACKUP CATALOG

Criar catálogo central.

O banco PostgreSQL deverá armazenar metadados.

Exemplo:

Backup:

id
job_id
instance_id
repository_id
created_at
size
checksum
engine
engine_snapshot_id
status

Não armazenar os dados do backup no PostgreSQL.

Somente metadados.

---

# 29. BANCO DE DADOS

PostgreSQL.

Tabelas iniciais:

users
roles
permissions

backup_jobs
backup_policies
backup_repositories
backup_schedules

backup_runs
backup_items
backup_snapshots
backup_objects

restore_jobs

repository_stats

backup_events

audit_logs

locks

workers

---

# 30. API REST

Criar API versionada:

/api/v1

Endpoints:

GET    /api/v1/backups

GET    /api/v1/backups/{id}

POST   /api/v1/backups

DELETE /api/v1/backups/{id}

GET    /api/v1/backup-jobs

POST   /api/v1/backup-jobs

GET    /api/v1/backup-jobs/{id}

PUT    /api/v1/backup-jobs/{id}

DELETE /api/v1/backup-jobs/{id}

POST   /api/v1/backup-jobs/{id}/run

POST   /api/v1/backup-jobs/{id}/enable

POST   /api/v1/backup-jobs/{id}/disable

GET    /api/v1/backup-runs

GET    /api/v1/backup-runs/{id}

POST   /api/v1/backup-runs/{id}/cancel

GET    /api/v1/repositories

POST   /api/v1/repositories

GET    /api/v1/repositories/{id}

PUT    /api/v1/repositories/{id}

DELETE /api/v1/repositories/{id}

POST   /api/v1/repositories/{id}/test

POST   /api/v1/repositories/{id}/verify

GET    /api/v1/repositories/{id}/stats

GET    /api/v1/policies

POST   /api/v1/policies

PUT    /api/v1/policies/{id}

DELETE /api/v1/policies/{id}

GET    /api/v1/schedules

POST   /api/v1/schedules

GET    /api/v1/restores

POST   /api/v1/restores

GET    /api/v1/restores/{id}

POST   /api/v1/restores/{id}/cancel

GET    /api/v1/instances

GET    /api/v1/clusters

GET    /api/v1/health

GET    /api/v1/metrics

---

# 31. API DOCUMENTATION

Gerar OpenAPI 3.

Documentar:

* request
* response
* errors
* authentication
* authorization
* pagination
* filtering
* sorting

---

# 32. PAGINAÇÃO

Listagens deverão suportar:

page

page_size

limit

offset

cursor, quando aplicável

Não retornar milhares de objetos de uma vez.

---

# 33. FILTROS

Exemplo:

GET /api/v1/backup-runs?status=FAILED

GET /api/v1/backups?instance=openvcp-db

GET /api/v1/backup-jobs?enabled=true

---

# 34. SEGURANÇA

Implementar:

authentication

authorization

RBAC

audit logs

secret protection

TLS support

API tokens

service authentication

Nunca registrar secrets em logs.

Nunca retornar:

password
secret_key
access_token

em respostas.

---

# 35. RBAC

Permissões:

backup.view

backup.create

backup.update

backup.delete

backup.execute

backup.restore

backup.repository.view

backup.repository.create

backup.repository.update

backup.repository.delete

backup.policy.manage

backup.audit.view

---

# 36. AUDITORIA

Registrar:

quem executou

qual operação

quando

qual objeto

resultado

IP/origem quando disponível

Exemplo:

USER:

admin

ACTION:

RESTORE_BACKUP

RESOURCE:

openvcp-db

RESULT:

SUCCESS

---

# 37. OBSERVABILIDADE

Implementar:

logs estruturados

métricas

health checks

events

tracing preparado

Métricas:

backup_total

backup_success_total

backup_failed_total

backup_bytes_total

backup_duration_seconds

restore_total

restore_failed_total

repository_capacity_bytes

repository_used_bytes

repository_free_bytes

worker_active

worker_queue_size

---

# 38. HEALTH

Endpoints:

/health/live

/health/ready

/health

Verificar:

database

scheduler

workers

repositories

engine

Incus

---

# 39. EVENTOS

Criar eventos:

BACKUP_STARTED

BACKUP_COMPLETED

BACKUP_FAILED

BACKUP_CANCELLED

RESTORE_STARTED

RESTORE_COMPLETED

RESTORE_FAILED

REPOSITORY_ONLINE

REPOSITORY_OFFLINE

VERIFY_FAILED

RETENTION_COMPLETED

SPACE_LOW

SPACE_CRITICAL

---

# 40. ALERTAS

Preparar integração futura com:

Discord

Webhook

Email

Slack

Microsoft Teams

PagerDuty

Não implementar todas inicialmente.

Criar interface:

NotificationProvider

---

# 41. SPACE MANAGEMENT

Repository deverá ter thresholds.

Exemplo:

warning: 70%

critical: 85%

full: 95%

Quando atingir threshold:

gerar evento

SPACE_LOW

ou

SPACE_CRITICAL

---

# 42. IMMUTABILITY

Preparar arquitetura para backup immutable.

O sistema deverá suportar futuramente:

S3 Object Lock

NFS immutable filesystem

ZFS snapshots protegidos

WORM storage

A propriedade deverá existir:

immutable

immutable_until

Não permitir delete de backup protegido.

---

# 43. ENCRYPTION

O backup deverá suportar encryption at rest.

Nunca implementar criptografia caseira.

Utilizar a criptografia fornecida pelo engine.

A chave:

* não deve ficar no código
* não deve aparecer nos logs
* não deve ser retornada pela API

Preparar integração futura com:

Vault

KMS

secret manager

---

# 44. COMPRESSION

Suportar:

ZSTD

LZ4

NONE

Preferência inicial:

ZSTD

A configuração deverá ser por policy.

---

# 45. VERIFY

Após backup:

backup

↓

verify

↓

SUCCESS

A verificação poderá ser:

quick

full

scheduled

Exemplo:

backup diário

verification semanal

---

# 46. RETENTION ENGINE

Criar serviço:

RetentionService

Entrada:

repository

policy

backups

Saída:

backups_to_delete

Nunca deletar diretamente.

Primeiro:

dry-run

Depois:

confirm

Depois:

delete

Registrar tudo em audit log.

---

# 47. DRY RUN

Operações destrutivas deverão possuir dry-run.

Exemplo:

POST /repositories/{id}/retention?dry_run=true

Resposta:

Would delete:

backup-001

backup-002

backup-003

---

# 48. BACKUP LOCKS

Implementar locks distribuídos.

Evitar:

dois backups da mesma instance simultaneamente.

Evitar:

restore durante backup.

Evitar:

retention enquanto repository está sendo usado.

---

# 49. MULTI-NODE

O design deverá considerar que futuramente haverá:

OpenVCP Node 01
OpenVCP Node 02
OpenVCP Node 03

Os workers poderão executar em diferentes hosts.

Portanto:

não assumir filesystem local compartilhado.

Locks deverão funcionar distribuídos.

Jobs deverão ser idempotentes.

---

# 50. IDEMPOTÊNCIA

Se uma operação for repetida:

não gerar corrupção.

Exemplo:

POST /backup-jobs/123/run

com idempotency key:

abc123

Se o mesmo request for recebido novamente:

retornar execução existente.

---

# 51. CONFIGURAÇÃO

Utilizar:

YAML

environment variables

flags

Exemplo:

config.yaml

server:
address: 0.0.0.0
port: 8080

database:
url: ...

workers:
count: 4

engine:
type: restic

logging:
level: info

---

# 52. CLI

Criar CLI:

openvcp-backup

Comandos:

openvcp-backup server

openvcp-backup worker

openvcp-backup repository list

openvcp-backup repository test

openvcp-backup job list

openvcp-backup job run <id>

openvcp-backup backup list

openvcp-backup backup verify <id>

openvcp-backup restore <id>

openvcp-backup retention dry-run

---

# 53. DOCKER

Criar:

Dockerfile

docker-compose.yml

Serviços:

openvcp-backup-api

openvcp-backup-worker

postgres

Opcionalmente:

redis

Não adicionar Redis sem necessidade.

Preferir PostgreSQL como mecanismo de persistência/fila inicialmente.

---

# 54. SYSTEMD

Criar units:

openvcp-backup-api.service

openvcp-backup-worker.service

Configurar:

Restart=always

RestartSec

LimitNOFILE

ProtectSystem

ProtectHome

NoNewPrivileges

PrivateTmp

CapabilityBoundingSet

Ajustar permissões de acordo com necessidade de acesso ao Incus/ZFS.

---

# 55. PRINCÍPIO DE PRIVILÉGIO MÍNIMO

O processo não deverá rodar como root sem necessidade.

Porém operações ZFS/Incus podem exigir privilégios.

Criar arquitetura para:

* serviço privilegiado mínimo
* helper controlado
* socket
* sudoers extremamente restrito

Nunca liberar:

sudo ALL

---

# 56. TESTES

Implementar:

unit tests

integration tests

API tests

repository tests

engine tests

Incus provider tests

ZFS provider tests

scheduler tests

retention tests

restore tests

security tests

---

# 57. MOCKS

Criar interfaces para permitir testes sem:

* Incus real
* ZFS real
* NFS real
* S3 real

Exemplo:

MockIncusProvider

MockRepository

MockBackupEngine

---

# 58. TESTE DE FALHAS

Testar:

repository offline

NFS desmontado

sem espaço

Incus offline

instance inexistente

backup interrompido

worker morto

processo morto

database offline

network failure

S3 timeout

restore interrompido

duplicação de execução

---

# 59. RECOVERY

Se o worker morrer durante backup:

o sistema deverá detectar:

RUNNING antigo

e marcá-lo como:

FAILED

ou:

ORPHANED

Após timeout.

Nunca deixar jobs presos indefinidamente em RUNNING.

---

# 60. STORAGE ARCHITECTURE

Separar:

Backup Catalog

Backup Repository

Backup Source

Backup Engine

Exemplo:

PostgreSQL:

metadados

NFS:

dados

Incus:

origem

Restic:

engine

---

# 61. BACKUP FORMAT

Não criar formato proprietário inicialmente.

O repository deverá ser compatível com o engine utilizado.

Isso permitirá:

recuperação fora do OpenVCP.

IMPORTANTE:

O OpenVCP nunca deverá ser o único mecanismo capaz de recuperar os dados.

O administrador deverá conseguir recuperar o repository usando a ferramenta de backend quando necessário.

---

# 62. BACKUP CHAIN

O sistema deverá suportar:

FULL

INCREMENTAL

SNAPSHOT

Dependendo das capacidades do engine.

Não implementar artificialmente uma cadeia própria se o backend já possuir seu próprio mecanismo.

---

# 63. MULTI-REPOSITORY

Um job deverá poder definir:

primary repository

secondary repository

Futuramente:

backup copy

Exemplo:

Primary:

NFS

Secondary:

S3

Fluxo futuro:

Incus
↓
NFS
↓
S3

---

# 64. BACKUP COPY

Preparar para:

Backup Copy Job

Exemplo:

Backup local

↓

replicar para S3

↓

retenção independente

---

# 65. STORAGE TIERS

Preparar conceito:

Tier 1:

Local ZFS

Tier 2:

NFS

Tier 3:

S3

Tier 4:

Archive

Permitir política:

Day 0-2:

Local

Day 3-30:

NFS

Day 31-365:

S3

---

# 66. DASHBOARD

Preparar dados para frontend.

Dashboard deverá mostrar:

Total Backups

Successful

Failed

Running

Protected Instances

Repository Capacity

Repository Used

Repository Free

Last Backup

Last Failed Backup

Restore Jobs

Backup Health

---

# 67. BACKUP JOB UI

Frontend futuro:

Backup Jobs

| Name | Status | Schedule | Repository | Last Run | Next Run |

Ações:

Run

Edit

Disable

Delete

History

---

# 68. REPOSITORY UI

Tela:

Repositories

| Name | Type | Capacity | Used | Free | Status |

Ações:

Test

Edit

Verify

Delete

Stats

---

# 69. BACKUP DETAIL

Mostrar:

Instance

Job

Repository

Created

Duration

Size

Compressed Size

Deduplicated Size

Status

Verification

Snapshot

Engine

Errors

Logs

---

# 70. RESTORE WIZARD

Passos:

1. Select Backup
2. Select Target
3. Select Storage
4. Select Network
5. Review
6. Restore

Antes de executar:

mostrar resumo completo.

---

# 71. API ERROR MODEL

Padronizar:

{
"error": {
"code": "REPOSITORY_UNAVAILABLE",
"message": "Repository is unavailable",
"details": {}
}
}

Códigos:

INVALID_REQUEST

NOT_FOUND

UNAUTHORIZED

FORBIDDEN

CONFLICT

REPOSITORY_UNAVAILABLE

INSUFFICIENT_SPACE

BACKUP_FAILED

RESTORE_FAILED

ENGINE_ERROR

INCUS_ERROR

ZFS_ERROR

INTERNAL_ERROR

---

# 72. LOGGING

Formato JSON.

Exemplo:

{
"timestamp": "...",
"level": "INFO",
"component": "backup-worker",
"job_id": "...",
"instance": "openvcp-db",
"repository": "backup-nfs-01",
"message": "backup completed"
}

Nunca registrar:

passwords

tokens

secret keys

encryption keys

---

# 73. PERFORMANCE

O sistema deverá ser capaz de lidar futuramente com:

centenas de instances

milhares de backup jobs

múltiplos repositories

múltiplos workers

Não fazer operações pesadas no HTTP handler.

Utilizar:

queues

workers

batch operations

streaming

context cancellation

timeouts

---

# 74. TIMEOUTS

Definir timeout para:

Incus API

repository

S3

database

restore

verification

Nunca deixar goroutine bloqueada indefinidamente.

---

# 75. GRACEFUL SHUTDOWN

Ao receber:

SIGTERM

SIGINT

o serviço deverá:

parar de aceitar novos jobs

esperar operações críticas

cancelar operações quando seguro

fechar database

fechar workers

finalizar corretamente

---

# 76. SEGURANÇA DE COMMAND EXECUTION

Quando executar:

incus

zfs

restic

kopia

não usar:

sh -c

com input concatenado.

Utilizar:

exec.CommandContext()

com argumentos separados.

Validar:

paths

names

IDs

repository IDs

instance names

---

# 77. PATH SECURITY

Impedir:

path traversal

../

absolute path não autorizado

symlink attacks

repository path fora da configuração

---

# 78. DATABASE MIGRATIONS

Usar migrations versionadas.

Exemplo:

001_initial.sql

002_backup_jobs.sql

003_repositories.sql

004_restore_jobs.sql

etc.

Nunca modificar migration já aplicada.

---

# 79. DOCUMENTAÇÃO

Criar:

README.md

ARCHITECTURE.md

API.md

DEPLOYMENT.md

SECURITY.md

BACKUP_ENGINE.md

REPOSITORIES.md

INCUS.md

ZFS.md

RESTORE.md

TROUBLESHOOTING.md

DEVELOPMENT.md

---

# 80. ROADMAP

## MVP 1

Implementar:

* Go
* PostgreSQL
* REST API
* Incus provider
* Local repository
* NFS repository
* Restic engine
* Backup Job
* Schedule
* Policy
* Retention
* Snapshot
* Backup Run
* Restore
* Logs
* Health
* Metrics básicas

## MVP 2

Adicionar:

* S3
* S3-compatible
* Ceph S3
* Verification
* Backup Copy
* RBAC
* Audit
* Webhooks
* Discord

## MVP 3

Adicionar:

* Multi-node
* Distributed workers
* Immutable backup
* Object Lock
* Advanced restore
* File restore
* Storage tiers
* Backup replication

## FUTURO

Preparar suporte para:

* VMware
* Proxmox
* KVM
* CloudStack
* Kubernetes
* KubeVirt

---

# 81. REGRAS IMPORTANTES DE IMPLEMENTAÇÃO

1. Não criar código monolítico.
2. Não colocar lógica de negócio nos handlers.
3. Não colocar SQL espalhado pelo código.
4. Não colocar chamadas Incus diretamente nos handlers.
5. Não colocar comandos ZFS diretamente nos handlers.
6. Não executar backup dentro do request HTTP.
7. Não armazenar backup no PostgreSQL.
8. Não armazenar secrets em plaintext.
9. Não implementar criptografia própria.
10. Não implementar deduplicação própria inicialmente.
11. Não assumir filesystem compartilhado.
12. Não assumir que existe apenas um host.
13. Não assumir que existe apenas um repository.
14. Todas as operações devem ser canceláveis.
15. Todas as operações devem ser auditáveis.
16. Operações destrutivas devem possuir proteção.
17. Restore nunca deve sobrescrever por padrão.
18. Retention deve possuir dry-run.
19. Jobs devem ser idempotentes.
20. Workers devem ser recuperáveis após crash.

---

# 82. PRINCÍPIO ARQUITETURAL FINAL

O OpenVCP Backup deverá funcionar como:

```
            OPENVCP PLATFORM

                   │
                   ▼

           OpenVCP Manager

                   │
                   ▼

            OpenVCP Backup

                   │
    ┌──────────────┼──────────────┐
    │              │              │
    ▼              ▼              ▼

  Incus           ZFS          Repository

    │                             │
    │                 ┌───────────┼───────────┐
    │                 │           │           │
    ▼                 ▼           ▼           ▼
```

Containers          Local         NFS         S3
│
▼
Ceph

```
                   │
                   ▼

              Backup Engine

                   │
             ┌─────┴─────┐
             ▼           ▼
           Restic      Kopia
            futuro      futuro
```

---

# 83. ENTREGÁVEIS

Ao implementar este projeto, produzir:

1. Código-fonte completo.
2. API REST funcional.
3. PostgreSQL migrations.
4. OpenAPI.
5. CLI.
6. Dockerfile.
7. docker-compose.yml.
8. systemd units.
9. Configuração YAML.
10. Testes.
11. Mock providers.
12. Documentação.
13. Exemplos de configuração.
14. Exemplos de Backup Jobs.
15. Exemplos de repositories.
16. Exemplos de policies.
17. Procedimento de instalação.
18. Procedimento de backup.
19. Procedimento de restore.
20. Procedimento de disaster recovery.

---

# 84. PRIMEIRA TAREFA

Antes de escrever código:

1. Analise o repositório existente.
2. Identifique a arquitetura atual do OpenVCP.
3. Identifique linguagem e frameworks já utilizados.
4. Identifique como o OpenVCP Manager está estruturado.
5. Identifique como autenticação é implementada.
6. Identifique como PostgreSQL é utilizado.
7. Identifique padrões existentes de API.
8. Identifique padrões existentes de logging.
9. Identifique padrões existentes de configuração.
10. Identifique padrões existentes de observabilidade.
11. Identifique integração atual com Incus/LXC.
12. Identifique a estrutura do frontend.
13. Não duplique funcionalidades existentes.
14. Reutilize padrões existentes sempre que possível.

Depois da análise:

* apresentar a arquitetura proposta;
* apresentar as mudanças necessárias;
* apresentar o plano de implementação;
* somente então iniciar a implementação.

---

# 85. MODO DE DESENVOLVIMENTO

Trabalhe de forma incremental.

Após cada etapa:

1. implementar;
2. compilar;
3. executar testes;
4. corrigir erros;
5. validar;
6. documentar.

Nunca deixar código propositalmente quebrado.

Nunca utilizar TODO como substituto de implementação de funcionalidades essenciais.

Quando uma integração real não estiver disponível, criar uma interface + mock funcional.

---

# 86. CRITÉRIO DE SUCESSO DO MVP

O MVP será considerado funcional quando for possível realizar:

1.

Criar repository NFS.

2.

Testar repository.

3.

Criar policy:

Daily = 7
Weekly = 4
Monthly = 3

4.

Criar Backup Job.

5.

Selecionar uma instance Incus.

6.

Agendar backup.

7.

Executar backup manualmente.

8.

Criar snapshot.

9.

Enviar backup ao repository.

10.

Registrar BackupRun.

11.

Verificar backup.

12.

Listar backups.

13.

Executar retention dry-run.

14.

Executar retention.

15.

Selecionar backup.

16.

Restaurar como nova instance.

17.

Registrar RestoreJob.

18.

Mostrar sucesso/erro.

19.

Consultar logs.

20.

Consultar métricas.

Tudo isso deverá funcionar através da API.

---

# 87. OBJETIVO FINAL

Não criar apenas uma ferramenta de backup.

Criar a base de uma plataforma profissional chamada:

# OpenVCP Backup

Ela deverá ser:

* modular
* segura
* escalável
* observável
* multi-repository
* multi-node ready
* API-first
* automation-friendly
* preparada para HA
* preparada para multi-tenant
* preparada para múltiplos engines
* preparada para múltiplos hypervisors

O sistema deverá ter uma arquitetura suficientemente limpa para que, no futuro, seja possível adicionar:

Incus → VMware → Proxmox → KVM → CloudStack → Kubernetes

sem reescrever o núcleo do produto.

Comece analisando o código existente e produzindo a arquitetura concreta baseada no repositório atual. Não assuma estruturas que não existam. Reutilize os padrões existentes do projeto quando forem tecnicamente adequados.
