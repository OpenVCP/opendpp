//! Criptografia de chunks e manifests.
//!
//! Usa AES-256-GCM via crates auditadas (aes-gcm, rand). Nenhum algoritmo
//! criptográfico próprio é implementado.
//! Chaves nunca são geradas, armazenadas ou retornadas por este módulo;
//! recebem-se chaves já providas pelo gerenciador de chaves externo.

use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit};
use rand::rngs::OsRng;
use rand::RngCore;
use thiserror::Error;
use zeroize::Zeroizing;

/// Algoritmo de criptografia suportado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum EncryptionAlgorithm {
    #[default]
    Aes256Gcm,
    None,
}

/// Erros criptográficos.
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
    /// Chave de 32 bytes (AES-256). Mantida em memória somente durante a vida
    /// do objeto e zeroizada no drop.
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

    /// Criptografa com nonce explícito (12 bytes).
    /// Retorna nonce (12 bytes) + ciphertext + tag (16 bytes).
    pub fn encrypt_with_nonce(
        &self,
        plaintext: &[u8],
        nonce: &[u8; 12],
    ) -> Result<Vec<u8>, CryptoError> {
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => {
                let key = Aes256Gcm::new_from_slice(&self.key[..])
                    .map_err(|e| CryptoError::Encrypt(e.to_string()))?;
                let nonce_obj = aes_gcm::Nonce::try_from(nonce.as_ref())
                    .map_err(|e| CryptoError::Encrypt(e.to_string()))?;
                key.encrypt(&nonce_obj, plaintext)
                    .map_err(|e| CryptoError::Encrypt(e.to_string()))
            }
            EncryptionAlgorithm::None => Ok(plaintext.to_vec()),
        }
    }

    /// Descriptografa nonce + ciphertext + tag.
    /// Espera os primeiros 12 bytes como nonce, seguido do ciphertext+tag.
    pub fn decrypt(&self, ciphertext_with_nonce: &[u8]) -> Result<Vec<u8>, CryptoError> {
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => {
                if ciphertext_with_nonce.len() < 12 {
                    return Err(CryptoError::Decrypt(
                        "ciphertext too short for nonce".into(),
                    ));
                }
                let (nonce_bytes, ciphertext) = ciphertext_with_nonce.split_at(12);
                let key = Aes256Gcm::new_from_slice(&self.key[..])
                    .map_err(|e| CryptoError::Decrypt(e.to_string()))?;
                let nonce_obj = aes_gcm::Nonce::try_from(nonce_bytes)
                    .map_err(|e| CryptoError::Decrypt(e.to_string()))?;
                key.decrypt(&nonce_obj, ciphertext)
                    .map_err(|e| CryptoError::Decrypt(e.to_string()))
            }
            EncryptionAlgorithm::None => Ok(ciphertext_with_nonce.to_vec()),
        }
    }

    /// Gera um nonce aleatório de 12 bytes para uso com encrypt_with_nonce.
    pub fn generate_nonce() -> [u8; 12] {
        let mut nonce = [0u8; 12];
        OsRng.fill_bytes(&mut nonce);
        nonce
    }

    pub fn algorithm(&self) -> EncryptionAlgorithm {
        self.algorithm
    }

    /// Retorna true se a criptografia está ativa.
    pub fn is_enabled(&self) -> bool {
        matches!(self.algorithm, EncryptionAlgorithm::Aes256Gcm)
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

    #[test]
    fn aes256gcm_roundtrip() {
        let key = [42u8; 32];
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key).unwrap();
        let plaintext = b"OpenDPP backup data - sensitive";
        let nonce = Crypto::generate_nonce();
        let encrypted = crypto.encrypt_with_nonce(plaintext, &nonce).unwrap();
        assert_ne!(encrypted, plaintext);
        // descriptografar precisa do nonce prefixado ao ciphertext
        let mut nonce_and_ciphertext = nonce.to_vec();
        nonce_and_ciphertext.extend_from_slice(&encrypted);
        let decrypted = crypto.decrypt(&nonce_and_ciphertext).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn aes256gcm_wrong_key_fails() {
        let key1 = [42u8; 32];
        let key2 = [43u8; 32];
        let crypto1 = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key1).unwrap();
        let crypto2 = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key2).unwrap();
        let plaintext = b"test";
        let nonce = Crypto::generate_nonce();
        let encrypted = crypto1.encrypt_with_nonce(plaintext, &nonce).unwrap();
        assert!(crypto2.decrypt(&encrypted).is_err());
    }

    #[test]
    fn none_algorithm_is_identity() {
        let key = [1u8; 8];
        let crypto = Crypto::new(EncryptionAlgorithm::None, &key).unwrap();
        let data = b"test";
        let nonce = Crypto::generate_nonce();
        assert_eq!(crypto.encrypt_with_nonce(data, &nonce).unwrap(), data);
        assert_eq!(crypto.decrypt(data).unwrap(), data);
    }

    #[test]
    fn is_enabled_reflects_algorithm() {
        let crypto_aes = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        assert!(crypto_aes.is_enabled());
        let crypto_none = Crypto::new(EncryptionAlgorithm::None, &[1u8; 8]).unwrap();
        assert!(!crypto_none.is_enabled());
    }
}
