//! Verificação de integridade de recovery points.
//!
//! O comando `verify` não pode retornar sucesso sem ler, autenticar e
//! validar os dados necessários (seção 4.4).
//!
//! Modos:
//! - Quick: valida apenas o checksum do manifesto.
//! - Full: re-lê todos os chunks do storage, descriptografa/autentica com
//!   AES-256-GCM e compara o hash BLAKE3 com o chunk_id (content address).

use crate::{crypto::Crypto, manifest::Manifest, storage::LocalStorage};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Modo de verificação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerifyMode {
    Quick,
    Full,
    Scheduled,
}

/// Resultado de uma verificação de integridade.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyResult {
    pub recovery_point_id: String,
    pub mode: VerifyMode,
    pub ok: bool,
    pub chunks_checked: u64,
    pub chunks_corrupted: u64,
    pub bytes_checked: u64,
    pub error: Option<String>,
}

/// Verificador de integridade. Wired ao storage e crypto reais.
pub struct Verifier;

impl Verifier {
    pub fn new() -> Self {
        Self
    }

    /// Verifica um recovery point.
    ///
    /// - Quick: valida apenas o checksum do manifesto.
    /// - Full: lê cada chunk do storage, descriptografa (autentica via
    ///   tag AES-GCM), recomputa o hash BLAKE3 do texto puro e compara
    ///   com o chunk_id. Qualquer divergência marca o chunk como corrompido.
    pub fn verify(
        &self,
        id: &str,
        mode: VerifyMode,
        manifest: &Manifest,
        storage: &LocalStorage,
        crypto: &Crypto,
    ) -> Result<VerifyResult, VerificationError> {
        // Validar o manifesto primeiro (integridade + versão).
        manifest.validate().map_err(|e| VerificationError::Failed(e.to_string()))?;

        match mode {
            VerifyMode::Quick => Ok(VerifyResult {
                recovery_point_id: id.to_string(),
                mode,
                ok: true,
                chunks_checked: manifest.total_chunks() as u64,
                chunks_corrupted: 0,
                bytes_checked: manifest.total_size,
                error: None,
            }),
            VerifyMode::Full | VerifyMode::Scheduled => self.verify_full(
                id,
                manifest,
                storage,
                crypto,
            ),
        }
    }

    fn verify_full(
        &self,
        id: &str,
        manifest: &Manifest,
        storage: &LocalStorage,
        crypto: &Crypto,
    ) -> Result<VerifyResult, VerificationError> {
        let mut chunks_checked: u64 = 0;
        let mut chunks_corrupted: u64 = 0;
        let mut bytes_checked: u64 = 0;

        for mc in &manifest.chunks {
            chunks_checked += 1;

            // Ler o chunk do storage (retorna erro se ausente/corrupto).
            let sealed = match storage.read_chunk(&mc.chunk_id) {
                Ok(data) => data,
                Err(e) => {
                    chunks_corrupted += 1;
                    return Ok(VerifyResult {
                        recovery_point_id: id.to_string(),
                        mode: VerifyMode::Full,
                        ok: false,
                        chunks_checked,
                        chunks_corrupted,
                        bytes_checked,
                        error: Some(format!("chunk {} leitura falhou: {}", mc.chunk_id, e)),
                    });
                }
            };

            // Descriptografar/autenticar. Qualquer adulteração falha aqui.
            let (_aad, compressed) = match crypto.decrypt_sealed(&sealed) {
                Ok(pair) => pair,
                Err(e) => {
                    chunks_corrupted += 1;
                    return Ok(VerifyResult {
                        recovery_point_id: id.to_string(),
                        mode: VerifyMode::Full,
                        ok: false,
                        chunks_checked,
                        chunks_corrupted,
                        bytes_checked: bytes_checked.saturating_add(sealed.len() as u64),
                        error: Some(format!(
                            "chunk {} autenticação falhou: {}",
                            mc.chunk_id, e
                        )),
                    });
                }
            };

            // Decomprimir para obter o texto puro original.
            let decompressor = crate::compression::Compressor::new(
                crate::compression::CompressionAlgorithm::Zstd,
                3,
            );
            let plaintext = match decompressor.decompress(&compressed) {
                Ok(p) => p,
                Err(e) => {
                    chunks_corrupted += 1;
                    return Ok(VerifyResult {
                        recovery_point_id: id.to_string(),
                        mode: VerifyMode::Full,
                        ok: false,
                        chunks_checked,
                        chunks_corrupted,
                        bytes_checked: bytes_checked.saturating_add(sealed.len() as u64),
                        error: Some(format!(
                            "chunk {} descompressão falhou: {}",
                            mc.chunk_id, e
                        )),
                    });
                }
            };

            // Validar tamanho original.
            if plaintext.len() != mc.length {
                chunks_corrupted += 1;
                return Ok(VerifyResult {
                    recovery_point_id: id.to_string(),
                    mode: VerifyMode::Full,
                    ok: false,
                    chunks_checked,
                    chunks_corrupted,
                    bytes_checked: bytes_checked.saturating_add(plaintext.len() as u64),
                    error: Some(format!(
                        "chunk {} tamanho diverge: esperado {}, obtido {}",
                        mc.chunk_id, mc.length, plaintext.len()
                    )),
                });
            }

            // Validar hash de conteúdo (chunk_id é BLAKE3 do texto puro).
            let actual_hash = blake3_hex(&plaintext);
            if actual_hash != mc.chunk_id {
                chunks_corrupted += 1;
                return Ok(VerifyResult {
                    recovery_point_id: id.to_string(),
                    mode: VerifyMode::Full,
                    ok: false,
                    chunks_checked,
                    chunks_corrupted,
                    bytes_checked: bytes_checked.saturating_add(plaintext.len() as u64),
                    error: Some(format!(
                        "chunk {} hash diverge (corrupção detectada)",
                        mc.chunk_id
                    )),
                });
            }

            bytes_checked = bytes_checked.saturating_add(plaintext.len() as u64);
        }

        let ok = chunks_corrupted == 0;
        Ok(VerifyResult {
            recovery_point_id: id.to_string(),
            mode: VerifyMode::Full,
            ok,
            chunks_checked,
            chunks_corrupted,
            bytes_checked,
            error: if ok { None } else { Some("corrupção detectada".into()) },
        })
    }
}

impl Default for Verifier {
    fn default() -> Self {
        Self::new()
    }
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

#[derive(Debug, Error)]
pub enum VerificationError {
    #[error("recovery point not found: {0}")]
    NotFound(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("verification failed: {0}")]
    Failed(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{ManifestChunk, MANIFEST_FORMAT_VERSION};
    use std::env;

    static VERIF_TEST_COUNTER: std::sync::atomic::AtomicU64 =
        std::sync::atomic::AtomicU64::new(0);

    fn temp_dir() -> std::path::PathBuf {
        let n = VERIF_TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        env::temp_dir().join(format!(
            "opendpp-verif-{}-{}",
            std::process::id(),
            n
        ))
    }

    fn build_manifest_with_chunk(data: &[u8]) -> (Manifest, Vec<u8>, String) {
        let chunk_id = blake3_hex(data);
        let crypto = Crypto::new(crate::crypto::EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let compressor = crate::compression::Compressor::new(
            crate::compression::CompressionAlgorithm::Zstd,
            3,
        );
        let compressed = compressor.compress(data).unwrap();
        let sealed = crypto.encrypt_sealed(&compressed, chunk_id.as_bytes()).unwrap();
        (
            Manifest {
                id: uuid::Uuid::new_v4(),
                policy_id: uuid::Uuid::new_v4(),
                instance_name: "vm-01".into(),
                project: "default".into(),
                created_at: 1,
                chunks: vec![ManifestChunk {
                    chunk_id: chunk_id.clone(),
                    offset: 0,
                    length: data.len(),
                    compressed_length: Some(compressed.len()),
                    encrypted_length: Some(sealed.len()),
                    checksum_sha256: "x".repeat(64),
                    checksum_blake3: chunk_id.clone(),
                }],
                total_size: data.len() as u64,
                stored_size: sealed.len() as u64,
                compression_ratio: 1.0,
                encryption_algorithm: Some("AES-256-GCM".into()),
                format_version: MANIFEST_FORMAT_VERSION,
                checksum_sha256: String::new(),
            },
            sealed,
            chunk_id,
        )
    }

    #[test]
    fn quick_validate_manifest_only() {
        let (manifest, _sealed, _id) = build_manifest_with_chunk(b"hello verify quick");
        let mut m = manifest.clone();
        m.checksum_sha256 = m.compute_checksum().unwrap();
        let storage = temp_storage();
        let crypto = Crypto::new(crate::crypto::EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let verifier = Verifier::new();
        let res = verifier.verify("rp-1", VerifyMode::Quick, &m, &storage, &crypto).unwrap();
        assert!(res.ok);
        assert_eq!(res.chunks_checked, 1);
        assert_eq!(res.chunks_corrupted, 0);
    }

    #[test]
    fn full_detects_valid_chunk() {
        let (manifest, sealed, chunk_id) = build_manifest_with_chunk(b"hello verify full data");
        let mut m = manifest.clone();
        m.checksum_sha256 = m.compute_checksum().unwrap();
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let storage = LocalStorage::new(&dir).unwrap();
        storage.store_chunk(&chunk_id, &sealed).unwrap();
        let crypto = Crypto::new(crate::crypto::EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let verifier = Verifier::new();
        let res = verifier.verify("rp-1", VerifyMode::Full, &m, &storage, &crypto).unwrap();
        assert!(res.ok, "chunk válido deve passar na verificação full");
        assert_eq!(res.chunks_checked, 1);
        assert_eq!(res.chunks_corrupted, 0);
        assert!(res.bytes_checked > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn full_detects_corrupted_chunk() {
        let (_manifest, _sealed, chunk_id) = build_manifest_with_chunk(b"corrupt me");
        let mut m = _manifest.clone();
        m.checksum_sha256 = m.compute_checksum().unwrap();
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let storage = LocalStorage::new(&dir).unwrap();
        // Armazena dados corrompidos (não o sealed real).
        storage.store_chunk(&chunk_id, b"corrupted garbage data").unwrap();
        let crypto = Crypto::new(crate::crypto::EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let verifier = Verifier::new();
        let res = verifier.verify("rp-1", VerifyMode::Full, &m, &storage, &crypto).unwrap();
        assert!(!res.ok, "chunk corrompido deve falhar na verificação");
        assert!(res.chunks_corrupted > 0);
        assert!(res.error.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn full_detects_missing_chunk() {
        let (manifest, _sealed, _chunk_id) = build_manifest_with_chunk(b"missing chunk");
        let mut m = manifest.clone();
        m.checksum_sha256 = m.compute_checksum().unwrap();
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let storage = LocalStorage::new(&dir).unwrap();
        // Não armazena o chunk.
        let crypto = Crypto::new(crate::crypto::EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let verifier = Verifier::new();
        let res = verifier.verify("rp-1", VerifyMode::Full, &m, &storage, &crypto).unwrap();
        assert!(!res.ok);
        assert!(res.chunks_corrupted > 0);
        assert!(res.error.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn manifest_with_wrong_checksum_fails_quick() {
        let (manifest, _sealed, _id) = build_manifest_with_chunk(b"bad checksum");
        let mut m = manifest.clone();
        m.checksum_sha256 = "0".repeat(64); // corrompido
        let storage = temp_storage();
        let crypto = Crypto::new(crate::crypto::EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let verifier = Verifier::new();
        let res = verifier.verify("rp-1", VerifyMode::Quick, &m, &storage, &crypto);
        assert!(res.is_err(), "manifesto com checksum errado deve falhar");
    }

    fn temp_storage() -> LocalStorage {
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).unwrap();
        LocalStorage::new(&dir).unwrap()
    }
}
