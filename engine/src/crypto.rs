//! Criptografia de chunks e manifests.
//!
//! Usa AES-256-GCM via crates auditadas (aes-gcm, rand). Nenhum algoritmo
//! criptográfico próprio é implementado.
//!
//! Formato de objeto selado (versionado):
//!   [version: u16 LE][nonce: 12 bytes][ciphertext_with_tag: N bytes]
//! onde `ciphertext_with_tag` = AES-256-GCM encrypt(nonce, plaintext),
//! e plaintext = [associated_data_len: u16 LE][associated_data][dados].
//! Os metadados (associated_data) são autenticados (qualquer alteração
//! invalida a tag) e confidenciais. O nonce é aleatório (OsRng), nunca
//! derivado do conteúdo — elimina reuso de nonce com a mesma chave.
//!
//! Qualquer falha criptográfica interrompe a operação: não há fallback
//! silencioso (seção 4.3). Toda decriptação valida a versão do formato
//! (crypto agility, seção 14).

use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit, Nonce};
use rand::rngs::OsRng;
use rand::RngCore;
use thiserror::Error;
use zeroize::Zeroizing;

/// Versão do formato criptográfico de objetos selados.
/// Toda mudança no formato deve incrementar esta versão e manter um
/// caminho de leitura para versões anteriores.
pub const CRYPTO_FORMAT_VERSION: u16 = 1;

/// Tamanho do nonce AES-GCM (96 bits).
const NONCE_LEN: usize = 12;

/// Algoritmo de criptografia suportado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum EncryptionAlgorithm {
    #[default]
    Aes256Gcm,
    None,
}

/// Erros criptográficos. Nenhum é ignorado silenciosamente.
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
    #[error("unsupported crypto format version: {0} (supported: {})", CRYPTO_FORMAT_VERSION)]
    UnsupportedVersion(u16),
    #[error("sealed object too short")]
    TooShort,
    #[error("associated data length mismatch")]
    AadLengthMismatch,
    #[error("associated data verification failed")]
    AadMismatch,
}

/// Contexto criptográfico para um repository ou policy.
pub struct Crypto {
    algorithm: EncryptionAlgorithm,
    /// Chave de 32 bytes (AES-256). Mantida em memória somente durante a
    /// vida do objeto e zeroizada no drop.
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

    /// Criptografa `plaintext` autenticando `associated_data` (metadados).
    ///
    /// Retorna o objeto selado serializado:
    /// `[version: u16 LE][nonce: 12 bytes][ciphertext_with_tag]`.
    ///
    /// O nonce é aleatório (OsRng). Os metadados são incluídos no
    /// plaintext cifrado, portanto são autenticados e confidenciais.
    /// Qualquer falha retorna `Err` — nunca há fallback para texto puro.
    pub fn encrypt_sealed(
        &self,
        plaintext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => {
                let key = Aes256Gcm::new_from_slice(&self.key[..])
                    .map_err(|e| CryptoError::Encrypt(e.to_string()))?;

                // Nonce aleatório de 12 bytes (não derivado do conteúdo).
                let mut nonce_bytes = [0u8; NONCE_LEN];
                OsRng.fill_bytes(&mut nonce_bytes);
                let nonce = Nonce::try_from(nonce_bytes.as_ref())
                    .map_err(|e| CryptoError::Encrypt(e.to_string()))?;

                // plaintext serializado: aad_len(2) || aad || dados.
                // Assim os metadados são autenticados pela tag do GCM.
                let mut pt = Vec::with_capacity(2 + associated_data.len() + plaintext.len());
                pt.extend_from_slice(&(associated_data.len() as u16).to_le_bytes());
                pt.extend_from_slice(associated_data);
                pt.extend_from_slice(plaintext);

                let ciphertext = key
                    .encrypt(&nonce, pt.as_slice())
                    .map_err(|e| CryptoError::Encrypt(e.to_string()))?;

                let mut out = Vec::with_capacity(2 + NONCE_LEN + ciphertext.len());
                out.extend_from_slice(&CRYPTO_FORMAT_VERSION.to_le_bytes());
                out.extend_from_slice(&nonce_bytes);
                out.extend_from_slice(&ciphertext);
                Ok(out)
            }
            EncryptionAlgorithm::None => {
                // Sem criptografia: mantém o formato versionado com nonce nulo
                // e serializa [aad_len][aad][dados] para que o formato do
                // objeto selado seja consistente com o modo AES-256-GCM.
                let mut pt = Vec::with_capacity(2 + associated_data.len() + plaintext.len());
                pt.extend_from_slice(&(associated_data.len() as u16).to_le_bytes());
                pt.extend_from_slice(associated_data);
                pt.extend_from_slice(plaintext);

                let mut out = Vec::with_capacity(2 + NONCE_LEN + pt.len());
                out.extend_from_slice(&CRYPTO_FORMAT_VERSION.to_le_bytes());
                out.extend_from_slice(&[0u8; NONCE_LEN]);
                out.extend_from_slice(&pt);
                Ok(out)
            }
        }
    }

    /// Descriptografa um objeto selado produzido por `encrypt_sealed`.
    ///
    /// Retorna `(associated_data, plaintext)`. Valida a versão do formato,
    /// o nonce (implicit via tag GCM) e autentica os metadados. Qualquer
    /// inconsistência retorna `Err` — nunca retorna sucesso com dados
    /// adulterados (seção 4.3/4.4).
    pub fn decrypt_sealed(
        &self,
        sealed: &[u8],
    ) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
        match self.algorithm {
            EncryptionAlgorithm::Aes256Gcm => {
                if sealed.len() < 2 + NONCE_LEN {
                    return Err(CryptoError::TooShort);
                }
                let version = u16::from_le_bytes([sealed[0], sealed[1]]);
                if version != CRYPTO_FORMAT_VERSION {
                    return Err(CryptoError::UnsupportedVersion(version));
                }
                let nonce_bytes: [u8; NONCE_LEN] =
                    sealed[2..2 + NONCE_LEN].try_into().unwrap();
                let nonce = Nonce::try_from(nonce_bytes.as_ref())
                    .map_err(|e| CryptoError::Decrypt(e.to_string()))?;
                let key = Aes256Gcm::new_from_slice(&self.key[..])
                    .map_err(|e| CryptoError::Decrypt(e.to_string()))?;
                let ciphertext = &sealed[2 + NONCE_LEN..];
                let plaintext = key
                    .decrypt(&nonce, ciphertext)
                    .map_err(|e| CryptoError::Decrypt(e.to_string()))?;

                // Desserializa: aad_len(2) || aad || dados.
                if plaintext.len() < 2 {
                    return Err(CryptoError::AadLengthMismatch);
                }
                let aad_len = u16::from_le_bytes([plaintext[0], plaintext[1]]) as usize;
                if plaintext.len() < 2 + aad_len {
                    return Err(CryptoError::AadLengthMismatch);
                }
                let aad = plaintext[2..2 + aad_len].to_vec();
                let data = plaintext[2 + aad_len..].to_vec();
                Ok((aad, data))
            }
            EncryptionAlgorithm::None => {
                if sealed.len() < 2 + NONCE_LEN {
                    return Err(CryptoError::TooShort);
                }
                let version = u16::from_le_bytes([sealed[0], sealed[1]]);
                if version != CRYPTO_FORMAT_VERSION {
                    return Err(CryptoError::UnsupportedVersion(version));
                }
                let pt = &sealed[2 + NONCE_LEN..];
                if pt.len() < 2 {
                    return Err(CryptoError::AadLengthMismatch);
                }
                let aad_len = u16::from_le_bytes([pt[0], pt[1]]) as usize;
                if pt.len() < 2 + aad_len {
                    return Err(CryptoError::AadLengthMismatch);
                }
                let aad = pt[2..2 + aad_len].to_vec();
                let data = pt[2 + aad_len..].to_vec();
                Ok((aad, data))
            }
        }
    }

    /// Gera um nonce aleatório de 12 bytes (apenas para compatibilidade;
    /// preferir `encrypt_sealed` que gerencia o nonce internamente).
    pub fn generate_nonce() -> [u8; NONCE_LEN] {
        let mut nonce = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce);
        nonce
    }

    pub fn algorithm(&self) -> EncryptionAlgorithm {
        self.algorithm
    }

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
    fn sealed_roundtrip_authenticates_aad() {
        let key = [42u8; 32];
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key).unwrap();
        let plaintext = b"OpenDPP backup data - sensitive";
        let aad = b"chunk-id-abc123";
        let sealed = crypto.encrypt_sealed(plaintext, aad).unwrap();
        let (aad_back, data_back) = crypto.decrypt_sealed(&sealed).unwrap();
        assert_eq!(aad_back, aad);
        assert_eq!(data_back, plaintext);
        // Objeto selado não deve ser igual ao plaintext.
        assert_ne!(sealed, plaintext);
        // Versão embutida.
        assert_eq!(u16::from_le_bytes([sealed[0], sealed[1]]), CRYPTO_FORMAT_VERSION);
    }

    #[test]
    fn sealed_detects_tampered_aad() {
        let key = [42u8; 32];
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key).unwrap();
        let sealed = crypto.encrypt_sealed(b"data", b"aad-original").unwrap();
        // Corrompe um byte do associated data (meio do ciphertext).
        let mut tampered = sealed.clone();
        let flip_idx = 2 + NONCE_LEN + 2; // dentro da região cifrada do aad
        if flip_idx < tampered.len() {
            tampered[flip_idx] ^= 0xFF;
        }
        assert!(crypto.decrypt_sealed(&tampered).is_err());
    }

    #[test]
    fn sealed_detects_tampered_data() {
        let key = [42u8; 32];
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key).unwrap();
        let sealed = crypto.encrypt_sealed(b"data", b"aad").unwrap();
        let mut tampered = sealed.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(crypto.decrypt_sealed(&tampered).is_err());
    }

    #[test]
    fn sealed_rejects_unsupported_version() {
        let key = [42u8; 32];
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key).unwrap();
        let mut sealed = crypto.encrypt_sealed(b"data", b"aad").unwrap();
        sealed[0] = 0xFF; // versão inválida
        sealed[1] = 0xFF;
        assert!(crypto.decrypt_sealed(&sealed).is_err());
    }

    #[test]
    fn sealed_rejects_too_short() {
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        assert!(crypto.decrypt_sealed(&[1u8; 5]).is_err());
    }

    #[test]
    fn wrong_key_fails() {
        let key1 = [42u8; 32];
        let key2 = [43u8; 32];
        let c1 = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key1).unwrap();
        let c2 = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &key2).unwrap();
        let sealed = c1.encrypt_sealed(b"test", b"aad").unwrap();
        assert!(c2.decrypt_sealed(&sealed).is_err());
    }

    #[test]
    fn nonce_is_random_not_deterministic() {
        let crypto = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).unwrap();
        let s1 = crypto.encrypt_sealed(b"same", b"aad").unwrap();
        let s2 = crypto.encrypt_sealed(b"same", b"aad").unwrap();
        // Nonces aleatórios devem fazer os objetos diferir (exceto colisão
        // ignorada; probabilidade desprezível).
        assert_ne!(s1, s2, "dois objetos selados do mesmo conteúdo devem diferir");
    }

    #[test]
    fn none_algorithm_roundtrip() {
        let crypto = Crypto::new(EncryptionAlgorithm::None, &[1u8; 8]).unwrap();
        let sealed = crypto.encrypt_sealed(b"plaintext", b"aad").unwrap();
        let (aad, data) = crypto.decrypt_sealed(&sealed).unwrap();
        assert_eq!(aad, b"aad");
        assert_eq!(data, b"plaintext");
    }
}
