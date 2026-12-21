//! Verificação de integridade de recovery points.
//!
//! Modos: quick (apenas checksums de manifesto) e full (re-leitura dos chunks).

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

/// Verificador de integridade.
pub struct Verifier;

impl Verifier {
    pub fn new() -> Self {
        Self
    }

    /// Verifica um recovery point. No modo quick valida apenas o manifesto;
    /// no modo full re-lê todos os chunks e compara hashes.
    pub fn verify(&self, _id: &str, _mode: VerifyMode) -> Result<VerifyResult, VerificationError> {
        // Implementação real requer acesso ao repository de chunks.
        // Aqui retorna resultado esqueleto até o storage provider ser implementado.
        Ok(VerifyResult {
            recovery_point_id: _id.to_string(),
            mode: _mode,
            ok: false,
            chunks_checked: 0,
            chunks_corrupted: 0,
            bytes_checked: 0,
            error: Some("verifier not wired to storage provider yet".into()),
        })
    }
}

impl Default for Verifier {
    fn default() -> Self {
        Self::new()
    }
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

    #[test]
    fn verify_returns_not_implemented_until_storage_wired() {
        let verifier = Verifier::new();
        let result = verifier.verify("rp-1", VerifyMode::Quick).unwrap();
        assert!(!result.ok);
        assert!(result.error.is_some());
        assert_eq!(result.chunks_checked, 0);
    }
}
