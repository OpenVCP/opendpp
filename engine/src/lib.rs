//! OpenDPP backup engine core.
//!
//! Motor de proteção de dados: chunking, hashing, deduplicação, compressão,
//! criptografia, verificação de integridade, manifests e garbage collection.
//!
//! Nenhum algoritmo criptográfico próprio é implementado; todas as primitivas
//! vêm de crates auditadas (sha2, blake3, zstd, aes-gcm).

pub mod chunker;
pub mod compression;
pub mod crypto;
pub mod dedup;
pub mod manifest;
pub mod pipeline;
pub mod qemu;
pub mod storage;
pub mod verification;

pub use chunker::{Chunk, Chunker, ChunkingStrategy};
pub use compression::Compressor;
pub use crypto::Crypto;
pub use dedup::DedupIndex;
pub use manifest::Manifest;
pub use pipeline::BackupPipeline;
pub use qemu::{
    BackupMode, BackupType, BlockDeviceInfo, BlockJobStatus, DirtyBitmapInfo, DriveFormat,
    QmpClient, SnapshotInfo, VmBackupConfig, VmBackupEngine,
};
pub use storage::LocalStorage;
pub use verification::Verifier;

#[cfg(test)]
mod tests {
    #[test]
    fn engine_version_is_set() {
        assert!(!env!("CARGO_PKG_VERSION").is_empty());
    }
}
