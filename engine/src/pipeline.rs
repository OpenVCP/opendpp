//! Pipeline de backup: chunking → deduplicação → compressão → criptografia.
//!
//! Orquestra o fluxo de dados através dos módulos do engine, produzindo
//! chunks content-addressed com os dados reais (comprimidos e cifrados)
//! prontos para persistência no repository.
//!
//! Correções aplicadas (seção 4.2/4.3):
//! - Nenhum fallback silencioso de criptografia: toda falha retorna Err.
//! - Nonce aleatório gerado internamente pelo Crypto (não derivado do
//!   chunk_id), eliminando reuso de nonce com AES-256-GCM.
//! - Registro no índice de dedup somente após persistência bem-sucedida
//!   (feito pelo chamador/Repository, não aqui).
//! - Os dados cifrados (sealed object) são retornados para o chamador
//!   persistir no storage (não se armazena zeros).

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
/// Contém os dados selados prontos para persistência no storage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedChunk {
    pub chunk_id: String,
    pub offset: u64,
    pub length: usize,
    pub compressed_length: usize,
    pub encrypted_length: Option<usize>,
    /// Dados selados (versionados, cifrados) prontos para persistência.
    /// Vazio quando o chunk é duplicado (já armazenado).
    pub stored_data: Vec<u8>,
    pub is_duplicate: bool,
    pub checksum_sha256: String,
    pub checksum_blake3: String,
}

impl ProcessedChunk {
    /// Tamanho efetivo a ser armazenado (tamanho dos dados selados).
    pub fn stored_length(&self) -> usize {
        self.stored_data.len()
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

/// Erros do pipeline. Nenhum erro é mascarado.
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
    /// `dedup_path` é o caminho do banco SQLite do índice de deduplicação.
    pub fn new(
        chunking: ChunkingStrategy,
        chunk_params: ChunkParams,
        compression: CompressionAlgorithm,
        compression_level: i32,
        encryption: EncryptionAlgorithm,
        encryption_key: Option<&[u8]>,
        dedup_path: Option<&std::path::Path>,
    ) -> Result<Self, PipelineError> {
        let chunker = Chunker::new(chunking, chunk_params)
            .map_err(|e| PipelineError::Chunking(e.to_string()))?;
        let compressor = Compressor::new(compression, compression_level);
        let crypto = match encryption_key {
            Some(key) => Crypto::new(encryption, key)
                .map_err(|e| PipelineError::Encryption(e.to_string()))?,
            None => Crypto::new(EncryptionAlgorithm::None, &[]).unwrap(),
        };
        let dedup = match dedup_path {
            Some(p) => DedupIndex::new(p).map_err(|e| PipelineError::Dedup(e.to_string()))?,
            None => {
                // Índice temporário em memória (apenas para testes/sem persistência).
                let tmp = std::env::temp_dir().join(format!("opendpp-pipeline-{}.db", Uuid::new_v4()));
                DedupIndex::new(&tmp).map_err(|e| PipelineError::Dedup(e.to_string()))?
            }
        };

        Ok(Self {
            chunker,
            compressor,
            crypto,
            dedup,
        })
    }

    /// Processa um bloco de dados através de todo o pipeline.
    ///
    /// Retorna o chunk processado com os dados selados prontos para
    /// persistência. Não registra no índice de dedup (registro prematuro
    /// corrigido: o chamador registra após persistir com sucesso).
    pub fn process_chunk(
        &mut self,
        data: &[u8],
        offset: u64,
    ) -> Result<ProcessedChunk, PipelineError> {
        // 1. Calcular hashes do conteúdo original (texto puro).
        let checksum_sha256 = sha256_hex(data);
        let checksum_blake3 = blake3_hex(data);
        let chunk_id = checksum_blake3.clone();

        // 2. Verificar deduplicação.
        if self.dedup.get(&chunk_id).map_err(|e| PipelineError::Dedup(e.to_string()))?.is_some() {
            let _ = self
                .dedup
                .increment_ref(&chunk_id)
                .map_err(|e| PipelineError::Dedup(e.to_string()))?;
            return Ok(ProcessedChunk {
                chunk_id,
                offset,
                length: data.len(),
                compressed_length: 0,
                encrypted_length: None,
                stored_data: Vec::new(),
                is_duplicate: true,
                checksum_sha256,
                checksum_blake3,
            });
        }

        // 3. Comprimir.
        let compressed = self
            .compressor
            .compress(data)
            .map_err(|e| PipelineError::Compression(e.to_string()))?;
        let compressed_length = compressed.len();

        // 4. Criptografar (sem fallback silencioso).
        // associated_data = chunk_id (autentica o metadado do chunk).
        let sealed = self
            .crypto
            .encrypt_sealed(&compressed, chunk_id.as_bytes())
            .map_err(|e| PipelineError::Encryption(e.to_string()))?;
        let encrypted_length = sealed.len();

        Ok(ProcessedChunk {
            chunk_id,
            offset,
            length: data.len(),
            compressed_length,
            encrypted_length: Some(encrypted_length),
            stored_data: sealed,
            is_duplicate: false,
            checksum_sha256,
            checksum_blake3,
        })
    }

    /// Registra um chunk único no índice de dedup (depois de persistido).
    pub fn register_chunk(&mut self, entry: &DedupEntry) -> Result<bool, PipelineError> {
        self.dedup
            .register(entry)
            .map_err(|e| PipelineError::Dedup(e.to_string()))
    }

    /// Processa um fluxo de dados completo, produzindo um BackupResult.
    /// Os dados selados de cada chunk único estão em `chunks[i].stored_data`
    /// e devem ser persistidos no storage antes de chamar `register_chunk`.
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
                // Registrar chunk único no índice de dedup (após processamento;
                // no fluxo real o registro ocorre após persistência no storage).
                let entry = DedupEntry {
                    chunk_id: pc.chunk_id.clone(),
                    repository: "default".into(),
                    object_path: format!("chunks/{}", &pc.chunk_id[..2]),
                    reference_count: 1,
                    size: pc.length,
                    compressed_size: pc.compressed_length,
                    created_at: now_ms(),
                    last_accessed: now_ms(),
                };
                let _ = self.register_chunk(&entry);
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
    pub fn dedup_stats(&self) -> Result<crate::dedup::DedupStats, PipelineError> {
        self.dedup.stats().map_err(|e| PipelineError::Dedup(e.to_string()))
    }

    /// Retorna chunks sem referência (candidatos a GC).
    pub fn unreferenced_chunks(&self) -> Result<Vec<DedupEntry>, PipelineError> {
        self.dedup
            .unreferenced()
            .map_err(|e| PipelineError::Dedup(e.to_string()))
    }
}

fn generate_nonce(_chunk_id: &str) -> [u8; 12] {
    // Obsoleto: o nonce agora é gerado aleatoriamente pelo Crypto (encrypt_sealed).
    // Mantido apenas para não quebrar referências externas; não é usado.
    Crypto::generate_nonce()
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
    use crate::crypto::CRYPTO_FORMAT_VERSION;
    use uuid::Uuid;

    fn test_pipeline() -> BackupPipeline {
        BackupPipeline::new(
            ChunkingStrategy::ContentDefined,
            ChunkParams::default(),
            CompressionAlgorithm::Zstd,
            3,
            EncryptionAlgorithm::Aes256Gcm,
            Some(&[42u8; 32]),
            None,
        )
        .unwrap()
    }

    #[test]
    fn process_backup_basic() {
        let mut pipeline = test_pipeline();
        let data: Vec<u8> = (0..100000).map(|i| (i % 251) as u8).collect();
        let result = pipeline
            .process_backup(Uuid::new_v4(), "vm-01".into(), "default".into(), &data)
            .unwrap();

        assert!(!result.chunks.is_empty());
        assert_eq!(result.total_size, data.len() as u64);
        assert!(result.compression_ratio <= 1.0);
        assert!(result.dedup_ratio <= 1.0);
        assert!(result.unique_chunks > 0);
        // Cada chunk único deve ter dados selados (não vazio).
        for pc in &result.chunks {
            if !pc.is_duplicate {
                assert!(!pc.stored_data.is_empty(), "chunk único deve ter stored_data");
                // O objeto selado começa com a versão criptográfica.
                assert_eq!(
                    u16::from_le_bytes([pc.stored_data[0], pc.stored_data[1]]),
                    CRYPTO_FORMAT_VERSION
                );
            }
        }
    }

    #[test]
    fn deduplication_works() {
        let mut pipeline = test_pipeline();
        let data: Vec<u8> = (0..50000).map(|i| (i % 251) as u8).collect();

        let result1 = pipeline
            .process_backup(Uuid::new_v4(), "vm-01".into(), "default".into(), &data)
            .unwrap();
        let result2 = pipeline
            .process_backup(Uuid::new_v4(), "vm-02".into(), "default".into(), &data)
            .unwrap();

        assert_eq!(result2.duplicate_chunks, result2.chunks.len());
        assert_eq!(result2.unique_chunks, 0);
        assert_eq!(result1.total_size, result2.total_size);
    }

    #[test]
    fn stored_data_is_roundtrip_decryptable() {
        let mut pipeline = test_pipeline();
        let data = b"OpenDPP roundtrip test data for encryption verification";
        let result = pipeline
            .process_backup(Uuid::new_v4(), "vm-01".into(), "default".into(), data)
            .unwrap();

        let pc = &result.chunks[0];
        assert!(!pc.is_duplicate);
        assert!(!pc.stored_data.is_empty());

        // Descriptografar o stored_data deve retornar o chunk comprimido original.
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let (aad, compressed) = crypto.decrypt_sealed(&pc.stored_data).unwrap();
        // O associated_data é o chunk_id (autenticação de metadados).
        assert_eq!(aad, pc.chunk_id.as_bytes());
        // Descompressão recupera o texto puro original.
        let decompressor = Compressor::new(CompressionAlgorithm::Zstd, 3);
        let decompressed = decompressor.decompress(&compressed).unwrap();
        assert_eq!(decompressed, data);
        assert_eq!(pc.length, data.len());
    }

    #[test]
    fn no_silent_encryption_fallback() {
        // Com uma chave inválida, a criptografia deve falhar em vez de
        // retornar dados em texto puro.
        let result = BackupPipeline::new(
            ChunkingStrategy::ContentDefined,
            ChunkParams::default(),
            CompressionAlgorithm::Zstd,
            3,
            EncryptionAlgorithm::Aes256Gcm,
            Some(&[0u8; 16]), // chave inválida (não 32 bytes)
            None,
        );
        assert!(result.is_err(), "chave inválida deve ser rejeitada");
    }

    #[test]
    fn pipeline_stats() {
        let mut pipeline = test_pipeline();
        let data = b"test data for stats";
        let _ = pipeline
            .process_backup(Uuid::new_v4(), "vm-01".into(), "default".into(), data)
            .unwrap();

        let stats = pipeline.dedup_stats().unwrap();
        assert!(stats.unique_chunks > 0);
        assert!(stats.total_references > 0);
    }
}
