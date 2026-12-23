//! Repository: coordena storage de chunks, índice de dedup e manifestos.
//!
//! Fornece a camada de persistência do Engine Rust. A persistência é
//! transacional no que diz respeito ao índice de dedup (SQLite) e ao
//! manifesto: os chunks são gravados no storage local (escrita atômica,
//! fsync) e, somente após todos os chunks únicos estarem duráveis, o
//! índice de dedup é atualizado e o manifesto é commitado.

use crate::{
    crypto::Crypto,
    dedup::{DedupEntry, DedupIndex},
    manifest::Manifest,
    storage::LocalStorage,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Erros do repository.
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("storage error: {0}")]
    Storage(String),
    #[error("dedup error: {0}")]
    Dedup(String),
    #[error("manifest error: {0}")]
    Manifest(String),
    #[error("chunk not found: {0}")]
    ChunkNotFound(String),
    #[error("manifest not found: {0}")]
    ManifestNotFound(String),
    #[error("integrity failure: {0}")]
    Integrity(String),
}

pub type RepositoryResult<T> = Result<T, RepositoryError>;

/// Um repository aberto: storage de chunks + índice de dedup persistente.
pub struct Repository {
    pub storage: LocalStorage,
    pub dedup: DedupIndex,
    pub root: PathBuf,
}

impl Repository {
    /// Abre (ou cria) um repository no diretório especificado.
    pub fn open(root: &Path) -> RepositoryResult<Self> {
        fs::create_dir_all(root).map_err(|e| RepositoryError::Storage(e.to_string()))?;
        let storage = LocalStorage::new(root)
            .map_err(|e| RepositoryError::Storage(e.to_string()))?;
        let dedup_path = root.join("dedup.db");
        let dedup = DedupIndex::new(&dedup_path).map_err(|e| RepositoryError::Dedup(e.to_string()))?;
        Ok(Self {
            storage,
            dedup,
            root: root.to_path_buf(),
        })
    }

    /// Persiste um chunk processado (dados selados) no storage e registra
    /// no índice de dedup. Retorna erro se qualquer etapa falhar; nenhum
    /// erro de armazenamento é ignorado (seção 4.1).
    pub fn store_processed_chunk(
        &mut self,
        chunk_id: &str,
        stored_data: &[u8],
        original_size: usize,
        compressed_size: usize,
    ) -> RepositoryResult<()> {
        // Gravar dados reais no storage (escrita atômica + fsync).
        self.storage
            .store_chunk(chunk_id, stored_data)
            .map_err(|e| RepositoryError::Storage(e.to_string()))?;

        // Registrar no índice de dedup (transação SQLite).
        let entry = DedupEntry {
            chunk_id: chunk_id.to_string(),
            repository: "default".into(),
            object_path: format!("chunks/{}", &chunk_id[..2]),
            reference_count: 1,
            size: original_size,
            compressed_size,
            created_at: now_ms(),
            last_accessed: now_ms(),
        };
        self.dedup
            .register(&entry)
            .map_err(|e| RepositoryError::Dedup(e.to_string()))?;
        Ok(())
    }

    /// Lê um chunk do storage, descriptografa/autentica e devolve o
    /// texto puro original (descomprimido). Valida integridade.
    pub fn read_and_verify_chunk(
        &self,
        chunk_id: &str,
        crypto: &Crypto,
    ) -> RepositoryResult<Vec<u8>> {
        let sealed = self
            .storage
            .read_chunk(chunk_id)
            .map_err(|e| RepositoryError::Storage(e.to_string()))?;
        let (_aad, compressed) = crypto
            .decrypt_sealed(&sealed)
            .map_err(|e| RepositoryError::Integrity(format!("autenticação falhou: {e}")))?;
        let decompressor = crate::compression::Compressor::new(
            crate::compression::CompressionAlgorithm::Zstd,
            3,
        );
        let plaintext = decompressor
            .decompress(&compressed)
            .map_err(|e| RepositoryError::Integrity(format!("descompressão falhou: {e}")))?;
        // Validar hash de conteúdo (chunk_id = BLAKE3 do texto puro).
        let actual = blake3_hex(&plaintext);
        if actual != chunk_id {
            return Err(RepositoryError::Integrity(format!(
                "chunk {chunk_id} hash diverge: esperado {chunk_id}, obtido {actual}"
            )));
        }
        Ok(plaintext)
    }

    /// Persiste um manifesto no repository.
    pub fn save_manifest(&self, manifest: &Manifest) -> RepositoryResult<PathBuf> {
        let path = self.manifest_path(&manifest.id.to_string());
        let serialized = serde_json::to_vec_pretty(manifest)
            .map_err(|e| RepositoryError::Manifest(e.to_string()))?;
        // Escrita atômica do manifesto.
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, &serialized)
            .map_err(|e| RepositoryError::Manifest(e.to_string()))?;
        fs::rename(&temp, &path)
            .map_err(|e| RepositoryError::Manifest(e.to_string()))?;
        Ok(path)
    }

    /// Carrega um manifesto pelo id.
    pub fn load_manifest(&self, manifest_id: &str) -> RepositoryResult<Manifest> {
        let path = self.manifest_path(manifest_id);
        if !path.exists() {
            return Err(RepositoryError::ManifestNotFound(manifest_id.to_string()));
        }
        let data = fs::read(&path).map_err(|e| RepositoryError::Manifest(e.to_string()))?;
        let manifest: Manifest =
            serde_json::from_slice(&data).map_err(|e| RepositoryError::Manifest(e.to_string()))?;
        Ok(manifest)
    }

    /// Lista os ids de manifestos armazenados.
    pub fn list_manifests(&self) -> RepositoryResult<Vec<String>> {
        let mut out = Vec::new();
        for entry in fs::read_dir(&self.root)
            .map_err(|e| RepositoryError::Storage(e.to_string()))?
        {
            let entry = entry.map_err(|e| RepositoryError::Storage(e.to_string()))?;
            let path = entry.path();
            if path.extension().map(|e| e == "json").unwrap_or(false) {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    out.push(stem.to_string());
                }
            }
        }
        Ok(out)
    }

    fn manifest_path(&self, id: &str) -> PathBuf {
        self.root.join(format!("{}.json", id))
    }
}

/// Resultado de um backup completo (chunks armazenados + manifesto).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupOutcome {
    pub manifest_id: String,
    pub manifest_path: PathBuf,
    pub total_chunks: usize,
    pub unique_chunks: usize,
    pub duplicate_chunks: usize,
    pub total_size: u64,
    pub stored_size: u64,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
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
    use crate::crypto::EncryptionAlgorithm;
    use crate::crypto::Crypto;

    static REPO_TEST_COUNTER: std::sync::atomic::AtomicU64 =
        std::sync::atomic::AtomicU64::new(0);

    fn temp_dir() -> std::path::PathBuf {
        let n = REPO_TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "opendpp-repo-{}-{}",
            std::process::id(),
            n
        ))
    }

    #[test]
    fn store_and_read_chunk_roundtrip() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        let mut repo = Repository::open(&dir).unwrap();
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();

        let data = b"repository roundtrip data";
        let chunk_id = blake3_hex(data);
        let compressed = crate::compression::Compressor::new(
            crate::compression::CompressionAlgorithm::Zstd,
            3,
        )
        .compress(data)
        .unwrap();
        let sealed = crypto.encrypt_sealed(&compressed, chunk_id.as_bytes()).unwrap();

        repo.store_processed_chunk(&chunk_id, &sealed, data.len(), compressed.len())
            .unwrap();

        let plaintext = repo.read_and_verify_chunk(&chunk_id, &crypto).unwrap();
        assert_eq!(plaintext, data);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_chunk_detects_corruption() {
        let dir = temp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        let mut repo = Repository::open(&dir).unwrap();
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();

        let chunk_id = "corrupt-chunk-id";
        repo.storage.store_chunk(chunk_id, b"garbage").unwrap();
        let res = repo.read_and_verify_chunk(chunk_id, &crypto);
        assert!(res.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
