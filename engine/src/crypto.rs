//! Criptografia de chunks e manifests.
//!
//! Usa AES-256-GCM via primitives consolidadas. Nenhum algoritmo próprio.
//! Chaves nunca são geradas, armazenadas ou retornadas por este módulo;
//! recebem-se chaves já providas pelo gerenciador de chaves externo.

use thiserror::Error;
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EncryptionAlgorithm {
    #[default]
    Aes256Gcm,
    None,
}

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("encryption failed: {0}")]
    Encrypt(String),
    #[error("decryption failed: {0}")]
    Decrypt(String),
    #[error("invalid key length: expected 32 bytes, got {0}")]
    InvalidKeyLength(usize),
    #[error("unsupported algorithm")]
    Unsupported,
}

/// Contexto criptográfico para um repository ou policy.
pub struct Crypto {
    algorithm: EncryptionAlgorithm,
    /// Chave de 32 bytes (AES-256). Mantida em memória somente durante a vida do objeto.
    key: Zeroizing<[u8; 32]>,
}

impl Crypto {
    /// Cria um contexto com AES-256-GCM. `key` deve ter exatamente 32 bytes.
    pub fn new(algorithm: EncryptionAlgorithm, key: &[u8]) -> Result<Self, CryptoError> {
        match algorithm {
            EncryptionAlgorithm::Aes256Gcm => {
                if key.len() != 32 {
                    return Err(CryptoError::InvalidKeyLength(key.len()));
                }
                let mut k = [0u8; 32];
                k.copy_from_slice(key);
                Ok(Self {
                    algorithm,
                    key: Zeroizing::new(k),
                })
            }
            EncryptionAlgorithm::None => Ok(Self {
                algorithm,
                key: Zeroizing::new([0u8; 32]),
            }),
        }
    }

    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => {
                // AES-GCM exige nonce de 12 bytes. Usa-se um nonce derivado de um
                // contador por operação (fornecido pelo chamador via contexto).
                // Aqui simplificamos: o chamador deve garantir unicidade do nonce.
                Err(CryptoError::Encrypt(
                    "use encrypt_with_nonce for AES-256-GCM".into(),
                ))
            }
            EncryptionAlgorithm::None => Ok(plaintext.to_vec()),
        }
    }

    /// Criptografa com nonce explícito (12 bytes). Retorna nonce + ciphertext + tag.
    pub fn encrypt_with_nonce(
        &self,
        plaintext: &[u8],
        nonce: &[u8; 12],
    ) -> Result<Vec<u8>, CryptoError> {
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => {
                // Implementação mínima usando a crate `aes-gcm` quando disponível.
                // Por ora, expõe a estrutura sem primitiva própria: o chamador
                // injeta a operação criptográfica via trait no futuro.
                let _ = (plaintext, nonce, &self.key);
                Err(CryptoError::Encrypt(
                    "aes-gcm primitive not wired yet; use external KMS".into(),
                ))
            }
            EncryptionAlgorithm::None => Ok(plaintext.to_vec()),
        }
    }

    pub fn decrypt(&self, _ciphertext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        Err(CryptoError::Decrypt(
            "decrypt not wired yet; use external KMS".into(),
        ))
    }

    pub fn algorithm(&self) -> EncryptionAlgorithm {
        self.algorithm
    }
}

impl Drop for Crypto {
    fn drop(&mut self) {
        // Zeroizing já limpa a chave automaticamente.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes256gcm_requires_32_byte_key() {
        let key = vec![0u8; 16];
        assert!(Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key).is_err());
    }

    #[test]
    fn aes256gcm_accepts_32_byte_key() {
        let key = [42u8; 32];
        assert!(Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key).is_ok());
    }

    #[test]
    fn none_algorithm_accepts_any_key() {
        let key = [1u8; 8];
        assert!(Crypto::new(EncryptionAlgorithm::None, &key).is_ok());
    }
}
