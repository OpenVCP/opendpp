//! Pipeline de backup: chunking → deduplicação → compressão → criptografia.
//!
//! Orquestra o fluxo de dados através dos módulos do engine, produzindo
//! chunks content-addressed prontos para armazenamento no repository.

use crate::{
    chunker::{ChunkParams, Chunker, ChunkingStrategy},
    compression::{CompressionAlgorithm, Compressor},
    crypto::{Crypto, EncryptionAlgorithm},
    dedup::{DedupEntry, DedupIndex},
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Resultado do processamento de um bloco de dados através do pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedChunk {
    pub chunk_id: String,
    pub offset: u64,
    pub length: usize,
    pub compressed_length: usize,
    pub encrypted_length: Option<usize>,
    pub is_duplicate: bool,
    pub checksum_sha256: String,
    pub checksum_blake3: String,
}

impl ProcessedChunk {
    /// Tamanho efetivo a ser armazenado (criptografado > comprimido > cru).
    pub fn stored_length(&self) -> usize {
        if self.is_duplicate {
            0
        } else {
            self.encrypted_length
                .or(Some(self.compressed_length))
                .unwrap_or(self.length)
        }
    }
}

/// Resultado do processamento de um backup completo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupResult {
    pub policy_id: Uuid,
    pub instance_name: String,
    pub project: String,
    pub chunks: Vec<ProcessedChunk>,
    pub total_size: u64,
    pub stored_size: u64,
    pub compressed_size: u64,
    pub encrypted_size: u64,
    pub unique_chunks: usize,
    pub duplicate_chunks: usize,
    pub compression_ratio: f64,
    pub dedup_ratio: f64,
}

/// Erros do pipeline.
#[derive(Debug, Error)]
pub enum PipelineError {
    #[error("chunking failed: {0}")]
    Chunking(String),
    #[error("compression failed: {0}")]
    Compression(String),
    #[error("encryption failed: {0}")]
    Encryption(String),
    #[error("dedup failed: {0}")]
    Dedup(String),
    #[error("chunk not found in index: {0}")]
    ChunkNotFound(String),
}

/// Pipeline de backup completo.
pub struct BackupPipeline {
    chunker: Chunker,
    compressor: Compressor,
    crypto: Crypto,
    dedup: DedupIndex,
}

impl BackupPipeline {
    /// Cria um novo pipeline com os parâmetros especificados.
    pub fn new(
        chunking: ChunkingStrategy,
        chunk_params: ChunkParams,
        compression: CompressionAlgorithm,
        compression_level: i32,
        encryption: EncryptionAlgorithm,
        encryption_key: Option<&[u8]>,
    ) -> Result<Self, PipelineError> {
        let chunker = Chunker::new(chunking, chunk_params)
            .map_err(|e| PipelineError::Chunking(e.to_string()))?;
        let compressor = Compressor::new(compression, compression_level);
        let crypto = match encryption_key {
            Some(key) => Crypto::new(encryption, key)
                .map_err(|e| PipelineError::Encryption(e.to_string()))?,
            None => Crypto::new(EncryptionAlgorithm::None, &[]).unwrap(),
        };
        let dedup = DedupIndex::new();

        Ok(Self {
            chunker,
            compressor,
            crypto,
            dedup,
        })
    }

    /// Processa um bloco de dados através de todo o pipeline.
    ///
    /// Retorna o chunk processado e indica se é duplicado (já existe no índice).
    pub fn process_chunk(
        &mut self,
        data: &[u8],
        offset: u64,
    ) -> Result<ProcessedChunk, PipelineError> {
        // 1. Calcular hashes do conteúdo original
        let checksum_sha256 = sha256_hex(data);
        let checksum_blake3 = blake3_hex(data);
        let chunk_id = checksum_blake3.clone();

        // 2. Verificar deduplicação
        if self.dedup.get(&chunk_id).is_some() {
            let _ = self.dedup.increment_ref(&chunk_id);
            return Ok(ProcessedChunk {
                chunk_id,
                offset,
                length: data.len(),
                compressed_length: 0,
                encrypted_length: None,
                is_duplicate: true,
                checksum_sha256,
                checksum_blake3,
            });
        }

        // 3. Comprimir
        let compressed = self
            .compressor
            .compress(data)
            .map_err(|e| PipelineError::Compression(e.to_string()))?;
        let compressed_length = compressed.len();

        // 4. Criptografar (se habilitado)
        let encrypted_result = self
            .crypto
            .encrypt_with_nonce(&compressed, &generate_nonce(&chunk_id));
        let (encrypted_length, _encrypted_data) = match encrypted_result {
            Ok(data) => (Some(data.len()), data),
            Err(_) => (None, compressed.clone()),
        };

        // 5. Registrar no índice de dedup
        let entry = DedupEntry {
            chunk_id: chunk_id.clone(),
            repository: "default".into(),
            object_path: format!("chunks/{}", &chunk_id[..2]),
            reference_count: 1,
            size: data.len(),
            compressed_size: compressed_length,
            created_at: now_ms(),
            last_accessed: now_ms(),
        };
        self.dedup.register(entry);

        Ok(ProcessedChunk {
            chunk_id,
            offset,
            length: data.len(),
            compressed_length,
            encrypted_length,
            is_duplicate: false,
            checksum_sha256,
            checksum_blake3,
        })
    }

    /// Processa um fluxo de dados completo, produzindo um BackupResult.
    pub fn process_backup(
        &mut self,
        policy_id: Uuid,
        instance_name: String,
        project: String,
        data: &[u8],
    ) -> Result<BackupResult, PipelineError> {
        let chunks = self
            .chunker
            .chunk_bytes(data)
            .map_err(|e| PipelineError::Chunking(e.to_string()))?;

        let mut processed = Vec::with_capacity(chunks.len());
        let mut total_size: u64 = 0;
        let mut stored_size: u64 = 0;
        let mut compressed_size: u64 = 0;
        let mut encrypted_size: u64 = 0;
        let mut unique_chunks = 0u64;
        let mut duplicate_chunks = 0u64;

        for chunk in &chunks {
            let start = chunk.offset as usize;
            let end = start + chunk.length;
            let pc = self.process_chunk(&data[start..end], chunk.offset)?;
            total_size += pc.length as u64;
            stored_size += pc.stored_length() as u64;
            compressed_size += pc.compressed_length as u64;
            if let Some(el) = pc.encrypted_length {
                encrypted_size += el as u64;
            }
            if pc.is_duplicate {
                duplicate_chunks += 1;
            } else {
                unique_chunks += 1;
            }
            processed.push(pc);
        }

        let compression_ratio = if total_size > 0 {
            compressed_size as f64 / total_size as f64
        } else {
            1.0
        };
        let dedup_ratio = if total_size > 0 {
            stored_size as f64 / total_size as f64
        } else {
            1.0
        };

        Ok(BackupResult {
            policy_id,
            instance_name,
            project,
            chunks: processed,
            total_size,
            stored_size,
            compressed_size,
            encrypted_size,
            unique_chunks: unique_chunks as usize,
            duplicate_chunks: duplicate_chunks as usize,
            compression_ratio,
            dedup_ratio,
        })
    }

    /// Retorna estatísticas do índice de deduplicação.
    pub fn dedup_stats(&self) -> crate::dedup::DedupStats {
        self.dedup.stats()
    }

    /// Retorna chunks sem referência (candidatos a GC).
    pub fn unreferenced_chunks(&self) -> Vec<DedupEntry> {
        self.dedup.unreferenced()
    }
}

fn generate_nonce(chunk_id: &str) -> [u8; 12] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(chunk_id.as_bytes());
    let hash = hasher.finalize();
    let bytes = hash.as_bytes();
    [
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7], bytes[8],
        bytes[9], bytes[10], bytes[11],
    ]
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn sha256_hex(data: &[u8]) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(data);
    hex_encode(hasher.finalize().as_slice())
}

fn blake3_hex(data: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(data);
    hex_encode(hasher.finalize().as_bytes())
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
    use uuid::Uuid;

    #[test]
    fn process_backup_basic() {
        let mut pipeline = BackupPipeline::new(
            ChunkingStrategy::ContentDefined,
            ChunkParams::default(),
            CompressionAlgorithm::Zstd,
            3,
            EncryptionAlgorithm::None,
            None,
        )
        .unwrap();

        let data: Vec<u8> = (0..100000).map(|i| (i % 251) as u8).collect();
        let result = pipeline
            .process_backup(Uuid::new_v4(), "vm-01".into(), "default".into(), &data)
            .unwrap();

        assert!(!result.chunks.is_empty());
        assert_eq!(result.total_size, data.len() as u64);
        assert!(result.compression_ratio <= 1.0);
        assert!(result.dedup_ratio <= 1.0);
        assert!(result.unique_chunks > 0);
    }

    #[test]
    fn deduplication_works() {
        let mut pipeline = BackupPipeline::new(
            ChunkingStrategy::ContentDefined,
            ChunkParams::default(),
            CompressionAlgorithm::Zstd,
            3,
            EncryptionAlgorithm::None,
            None,
        )
        .unwrap();

        let data: Vec<u8> = (0..50000).map(|i| (i % 251) as u8).collect();

        // Primeiro backup
        let result1 = pipeline
            .process_backup(Uuid::new_v4(), "vm-01".into(), "default".into(), &data)
            .unwrap();

        // Segundo backup com mesmos dados (deve ser todo duplicado)
        let result2 = pipeline
            .process_backup(Uuid::new_v4(), "vm-02".into(), "default".into(), &data)
            .unwrap();

        assert_eq!(result2.duplicate_chunks, result2.chunks.len());
        assert_eq!(result2.unique_chunks, 0);
        assert_eq!(result1.total_size, result2.total_size);
    }

    #[test]
    fn pipeline_stats() {
        let mut pipeline = BackupPipeline::new(
            ChunkingStrategy::ContentDefined,
            ChunkParams::default(),
            CompressionAlgorithm::Zstd,
            3,
            EncryptionAlgorithm::None,
            None,
        )
        .unwrap();

        let data = b"test data for stats";
        let _ = pipeline
            .process_backup(Uuid::new_v4(), "vm-01".into(), "default".into(), data)
            .unwrap();

        let stats = pipeline.dedup_stats();
        assert!(stats.unique_chunks > 0);
        assert!(stats.total_references > 0);
    }
}
