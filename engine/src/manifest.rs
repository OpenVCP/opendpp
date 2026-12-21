//! Backup Manifest.
//!
//! Descreve um recovery point: lista de chunks, seus hashes, tamanhos,
//! chaves de criptografia referenciadas e metadados de integridade.
//! O manifesto é assinado/autenticado antes de ser considerado válido.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Um manifesto de backup produzido por uma execução de engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub id: Uuid,
    pub policy_id: Uuid,
    pub instance_name: String,
    pub project: String,
    pub created_at: u64,
    pub chunks: Vec<ManifestChunk>,
    pub total_size: u64,
    pub stored_size: u64,
    pub compression_ratio: f64,
    pub encryption_algorithm: Option<String>,
    pub checksum_sha256: String, // hash do próprio manifesto para integridade
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestChunk {
    pub chunk_id: String,
    pub offset: u64,
    pub length: usize,
    pub compressed_length: Option<usize>,
    pub encrypted_length: Option<usize>,
    pub checksum_sha256: String,
    pub checksum_blake3: String,
}

/// Erros do manifesto.
#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("invalid manifest checksum")]
    InvalidChecksum,
    #[error("chunk not found: {0}")]
    ChunkNotFound(String),
    #[error("serialization error: {0}")]
    Serialization(String),
}

impl Manifest {
    /// Calcula o hash SHA-256 do manifesto (sem o campo checksum) para integridade.
    pub fn compute_checksum(&self) -> Result<String, ManifestError> {
        let mut without_checksum = self.clone();
        without_checksum.checksum_sha256 = String::new();
        let serialized = serde_json::to_vec(&without_checksum)
            .map_err(|e| ManifestError::Serialization(e.to_string()))?;
        Ok(sha256_hex(&serialized))
    }

    /// Valida a integridade do manifesto comparando o checksum armazenado.
    pub fn validate(&self) -> Result<(), ManifestError> {
        let expected = self.compute_checksum()?;
        if self.checksum_sha256 != expected {
            return Err(ManifestError::InvalidChecksum);
        }
        Ok(())
    }

    pub fn total_chunks(&self) -> usize {
        self.chunks.len()
    }
}

fn sha256_hex(data: &[u8]) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(data);
    hex_encode(hasher.finalize().as_slice())
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_validate_roundtrip() {
        let manifest = Manifest {
            id: Uuid::new_v4(),
            policy_id: Uuid::new_v4(),
            instance_name: "vm-01".into(),
            project: "default".into(),
            created_at: 1_000_000,
            chunks: vec![ManifestChunk {
                chunk_id: "chunk-1".into(),
                offset: 0,
                length: 4096,
                compressed_length: Some(2048),
                encrypted_length: Some(2080),
                checksum_sha256: "a".repeat(64),
                checksum_blake3: "b".repeat(64),
            }],
            total_size: 4096,
            stored_size: 2080,
            compression_ratio: 0.5,
            encryption_algorithm: Some("AES-256-GCM".into()),
            checksum_sha256: String::new(),
        };
        let checksum = manifest.compute_checksum().unwrap();
        assert!(!checksum.is_empty());
        let mut validated = manifest.clone();
        validated.checksum_sha256 = checksum.clone();
        assert!(validated.validate().is_ok());
        // Checksum corrompido deve falhar.
        let mut corrupted = validated.clone();
        corrupted.checksum_sha256 = "0".repeat(64);
        assert!(corrupted.validate().is_err());
    }
}
