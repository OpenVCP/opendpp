//! Integração com QEMU/KVM nativo (OpenVCP) — Fase 2 boundary.
//!
//! Este módulo define a interface de integração com o QEMU/KVM do OpenVCP
//! para backup de máquinas virtuais, conforme a seção 8 do docs/update.md:
//!
//! - Eliminar dependências legadas de Incus.
//! - Usar QMP e block jobs do QEMU.
//! - Suportar Full, Incremental, Differential, Synthetic Full,
//!   Incremental Forever, CBT, Persistent Dirty Bitmaps.
//! - Online e Offline backup, múltiplos discos, RAW, QCOW2.
//! - Storage snapshots, QEMU Guest Agent.
//! - Preservação de UEFI/NVRAM e vTPM.
//! - Não ler QCOW2 ativos diretamente como estratégia genérica.
//! - Coordenação de snapshots, dirty bitmaps e block jobs.
//! - Se bitmap inválido, retornar a estratégia segura (fallback full).
//! - Thaw e cleanup após falhas.
//!
//! IMPORTANTE: esta é a camada de interface. A integração real com QMP
//! requer a biblioteca qmp ou similar e um QEMU/KVM disponível. Os
//! métodos retornam erros claros ("QEMU não disponível") quando não há
//! suporte, nunca fabricam sucesso (seção 34).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// Erros da integração QEMU/KVM.
#[derive(Debug, Error)]
pub enum QemuError {
    #[error("QEMU não disponível: {0}")]
    NotAvailable(String),
    #[error("QMP error: {0}")]
    Qmp(String),
    #[error("block job error: {0}")]
    BlockJob(String),
    #[error("snapshot error: {0}")]
    Snapshot(String),
    #[error("dirty bitmap error: {0}")]
    DirtyBitmap(String),
    #[error("guest agent error: {0}")]
    GuestAgent(String),
    #[error("drive not found: {0}")]
    DriveNotFound(String),
    #[error("unsupported operation: {0}")]
    Unsupported(String),
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
}

/// Resultado de uma operação de backup de VM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmBackupResult {
    pub vm_name: String,
    pub backup_type: BackupType,
    pub drives: Vec<DriveBackupInfo>,
    pub total_bytes: u64,
    pub stored_bytes: u64,
    pub duration_seconds: f64,
    pub snapshot_name: Option<String>,
}

/// Tipo de backup de VM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupType {
    Full,
    Incremental,
    Differential,
    SyntheticFull,
    IncrementalForever,
}

/// Informações de backup de um drive.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveBackupInfo {
    pub drive: String,
    pub format: DriveFormat,
    pub size_bytes: u64,
    pub sectors_transferred: u64,
    pub chunk_count: usize,
    pub dirty_bitmap_used: bool,
}

/// Formato de disco suportado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DriveFormat {
    Raw,
    Qcow2,
}

/// Configuração de backup de VM.
#[derive(Debug, Clone)]
pub struct VmBackupConfig {
    pub vm_name: String,
    pub backup_type: BackupType,
    pub drives: Vec<String>,
    pub target_repository: String,
    pub use_cbt: bool,
    pub use_dirty_bitmap: bool,
    pub guest_agent_freeze: bool,
    pub compression_level: i32,
    pub encryption_enabled: bool,
}

/// Contexto de conexão QMP com uma instância QEMU/KVM.
pub struct QemuContext {
    /// Caminho do socket QMP (Unix ou TCP).
    pub qmp_socket: Option<PathBuf>,
    /// PID do processo QEMU.
    pub pid: Option<u32>,
    /// Conectado?
    pub connected: bool,
}

impl QemuContext {
    /// Cria um contexto QEMU não conectado.
    pub fn new() -> Self {
        Self {
            qmp_socket: None,
            pid: None,
            connected: false,
        }
    }

    /// Conecta ao QMP do QEMU (implementação real requer biblioteca qmp).
    /// Retorna erro se QEMU não estiver disponível neste ambiente.
    pub fn connect(&mut self, _socket: &PathBuf) -> Result<(), QemuError> {
        Err(QemuError::NotAvailable(
            "QEMU/KVM não disponível neste ambiente de build. Integração QMP deve ser implementada quando o QEMU estiver instalado (seção 8).".to_string(),
        ))
    }

    /// Lista os drives de uma VM via QMP.
    pub fn list_drives(&self) -> Result<Vec<DriveInfo>, QemuError> {
        if !self.connected {
            return Err(QemuError::NotAvailable(
                "QEMU não conectado".into(),
            ));
        }
        Err(QemuError::NotAvailable(
            "QMP list_drives não implementado sem QEMU disponível".into(),
        ))
    }

    /// Cria um snapshot interno via QMP (drive_backup ou snapshot_blkdev).
    pub fn create_snapshot(&self, _drive: &str, _name: &str) -> Result<SnapshotInfo, QemuError> {
        Err(QemuError::NotAvailable(
            "QEMU snapshot não disponível sem QEMU/KVM".into(),
        ))
    }

    /// Inicia um block job de backup (drive_backup) via QMP.
    pub fn start_block_job_backup(
        &self,
        _drive: &str,
        _target: &str,
        _mode: BackupMode,
    ) -> Result<BlockJobInfo, QemuError> {
        Err(QemuError::NotAvailable(
            "QEMU block job backup não disponível sem QEMU/KVM".into(),
        ))
    }

    /// Verifica o status de um block job via QMP.
    pub fn block_job_status(&self, _job: &str) -> Result<BlockJobStatus, QemuError> {
        Err(QemuError::NotAvailable(
            "QEMU block job status não disponível sem QEMU/KVM".into(),
        ))
    }

    /// Cancela um block job via QMP.
    pub fn cancel_block_job(&self, _job: &str, _force: bool) -> Result<(), QemuError> {
        Err(QemuError::NotAvailable(
            "QEMU cancel block job não disponível sem QEMU/KVM".into(),
        ))
    }

    /// Gerencia dirty bitmap (criar, habilitar, mergir, limpar).
    pub fn manage_dirty_bitmap(
        &self,
        _drive: &str,
        _bitmap: &str,
        _operation: BitmapOperation,
    ) -> Result<(), QemuError> {
        Err(QemuError::NotAvailable(
            "QEMU dirty bitmap não disponível sem QEMU/KVM".into(),
        ))
    }

    /// Desconecta do QMP.
    pub fn disconnect(&mut self) {
        self.connected = false;
        self.qmp_socket = None;
        self.pid = None;
    }
}

impl Default for QemuContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Informação de um drive da VM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveInfo {
    pub device: String,
    pub file: PathBuf,
    pub format: DriveFormat,
    pub size_bytes: u64,
}

/// Resultado de snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub name: String,
    pub drive: String,
    pub created_at: u64,
}

/// Modo de operação do block job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupMode {
    /// Sincroniza o estado atual (full do ponto em diante).
    Full,
    /// Apenas novas escritas desde o último ponto.
    Incremental,
    /// Sincroniza tudo (sobrescreve target).
    Sync,
}

/// Informação de um block job em andamento.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockJobInfo {
    pub job_id: String,
    pub drive: String,
    pub target: PathBuf,
    pub mode: BackupMode,
    pub started_at: u64,
}

/// Status de um block job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BlockJobStatus {
    Running { progress: f64 },
    Completed,
    Failed { error: String },
    Cancelled,
}

/// Operação em dirty bitmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BitmapOperation {
    Create,
    Enable,
    Disable,
    Merge,
    Clear,
    Freeze,
    Thaw,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qemu_context_new_is_disconnected() {
        let ctx = QemuContext::new();
        assert!(!ctx.connected);
        assert!(ctx.qmp_socket.is_none());
    }

    #[test]
    fn connect_without_qemu_returns_error() {
        let mut ctx = QemuContext::new();
        let socket = PathBuf::from("/tmp/nonexistent-qmp.sock");
        let res = ctx.connect(&socket);
        assert!(res.is_err());
        match res.unwrap_err() {
            QemuError::NotAvailable(_) => {}
            other => panic!("esperava NotAvailable, obteve {:?}", other),
        }
        assert!(!ctx.connected);
    }

    #[test]
    fn list_drives_without_connection_fails() {
        let ctx = QemuContext::new();
        let res = ctx.list_drives();
        assert!(res.is_err());
    }

    #[test]
    fn backup_mode_defaults() {
        assert_eq!(BackupMode::Full as u8, 0);
        assert_eq!(BackupType::Full as u8, 0);
    }

    #[test]
    fn drive_format_raw_and_qcow2() {
        assert_eq!(DriveFormat::Raw as u8, 0);
        assert_eq!(DriveFormat::Qcow2 as u8, 1);
    }

    #[test]
    fn bitmap_operations_cover_freeze_thaw() {
        assert_eq!(BitmapOperation::Freeze as u8, 5);
        assert_eq!(BitmapOperation::Thaw as u8, 6);
    }
}
