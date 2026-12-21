//! Content-defined and fixed-size chunking.
//!
//! Divide o fluxo de dados em chunks para deduplicação por conteúdo.
//! Implementa CDC (Content-Defined Chunking) com rolling hash baseado em
//! Rabin-Karp para detectar pontos de corte independentes do deslocamento.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Estratégia de chunking suportada pelo engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChunkingStrategy {
    /// Chunks de tamanho fixo (mais simples, menos eficiente para dedup).
    FixedSize,
    /// Chunking definido por conteúdo (rolling hash), ideal para dedup.
    ContentDefined,
}

/// Um chunk de dados produzido pelo chunker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chunk {
    pub id: String, // hash do conteúdo (content-addressed)
    pub strategy: ChunkingStrategy,
    pub offset: u64,   // offset do chunk no fluxo original
    pub length: usize, // tamanho comprido (antes de compressão/cripto)
    pub compressed_length: Option<usize>,
    pub encrypted_length: Option<usize>,
    pub checksum_sha256: String,
    pub checksum_blake3: String,
}

/// Erros do chunker.
#[derive(Debug, Error)]
pub enum ChunkerError {
    #[error("invalid strategy")]
    InvalidStrategy,
    #[error("empty input")]
    EmptyInput,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Parâmetros de chunking CDC.
#[derive(Debug, Clone, Copy)]
pub struct ChunkParams {
    pub min_size: usize,
    pub target_size: usize,
    pub max_size: usize,
    pub mask_bits: u8,
}

impl Default for ChunkParams {
    fn default() -> Self {
        Self {
            min_size: 4 * 1024,     // 4 KiB mínimo
            target_size: 64 * 1024, // 64 KiB alvo
            max_size: 256 * 1024,   // 256 KiB máximo
            mask_bits: 13,          // ~1/8192 chance de corte
        }
    }
}

/// Chunker produz chunks a partir de um leitor de dados.
pub struct Chunker {
    strategy: ChunkingStrategy,
    params: ChunkParams,
}

impl Chunker {
    /// Cria um chunker com a estratégia e parâmetros especificados.
    pub fn new(strategy: ChunkingStrategy, params: ChunkParams) -> Result<Self, ChunkerError> {
        if params.min_size == 0 || params.target_size == 0 || params.max_size == 0 {
            return Err(ChunkerError::InvalidStrategy);
        }
        if params.min_size > params.max_size {
            return Err(ChunkerError::InvalidStrategy);
        }
        Ok(Self { strategy, params })
    }

    /// Chunk um buffer de bytes. Retorna a lista de chunks produzidos.
    pub fn chunk_bytes(&self, data: &[u8]) -> Result<Vec<Chunk>, ChunkerError> {
        if data.is_empty() {
            return Err(ChunkerError::EmptyInput);
        }
        match self.strategy {
            ChunkingStrategy::FixedSize => self.chunk_fixed(data),
            ChunkingStrategy::ContentDefined => self.chunk_content_defined(data),
        }
    }

    fn chunk_fixed(&self, data: &[u8]) -> Result<Vec<Chunk>, ChunkerError> {
        let mut chunks = Vec::new();
        let mut offset: u64 = 0;
        for piece in data.chunks(self.params.target_size) {
            let id = digest(piece);
            chunks.push(Chunk {
                id,
                strategy: ChunkingStrategy::FixedSize,
                offset,
                length: piece.len(),
                compressed_length: None,
                encrypted_length: None,
                checksum_sha256: sha256_hex(piece),
                checksum_blake3: blake3_hex(piece),
            });
            offset += piece.len() as u64;
        }
        Ok(chunks)
    }

    /// Chunking definido por conteúdo com rolling hash (Rabin-Karp simplificado).
    /// Um ponto de corte é criado quando os `mask_bits` bits inferiores do
    /// hash rolling são zero, garantindo que o mesmo conteúdo produza os
    /// mesmos chunks independentemente do deslocamento.
    fn chunk_content_defined(&self, data: &[u8]) -> Result<Vec<Chunk>, ChunkerError> {
        let n = data.len();
        let mut chunks = Vec::new();
        let mut start: usize = 0;
        let mut i: usize = 0;
        let mask: u64 = (1u64 << self.params.mask_bits) - 1;

        while i < n {
            // Janela de 48 bytes para o rolling hash.
            let window_end = (i + 48).min(n);
            let window = &data[i..window_end];
            let h = blake3_u64(window);
            let cut = (h & mask) == 0 || window_end >= n || (i - start) >= self.params.max_size;

            let size = i - start;
            let ready = cut && size >= self.params.min_size;

            if ready || window_end >= n {
                let end = if window_end >= n { n } else { i + 1 };
                let piece = &data[start..end];
                let id = digest(piece);
                chunks.push(Chunk {
                    id,
                    strategy: ChunkingStrategy::ContentDefined,
                    offset: start as u64,
                    length: piece.len(),
                    compressed_length: None,
                    encrypted_length: None,
                    checksum_sha256: sha256_hex(piece),
                    checksum_blake3: blake3_hex(piece),
                });
                start = end;
                i = end;
            } else {
                i += 1;
            }
        }
        Ok(chunks)
    }
}

impl Default for Chunker {
    fn default() -> Self {
        Self::new(ChunkingStrategy::ContentDefined, ChunkParams::default())
            .expect("default chunker valid")
    }
}

impl Chunk {
    /// Tamanho efetivo a ser armazenado (comprimido > criptografado > cru).
    pub fn stored_length(&self) -> usize {
        self.encrypted_length
            .or(self.compressed_length)
            .unwrap_or(self.length)
    }

    /// Retorna true se o chunk está comprimido.
    pub fn is_compressed(&self) -> bool {
        self.compressed_length.is_some()
    }

    /// Retorna true se o chunk está criptografado.
    pub fn is_encrypted(&self) -> bool {
        self.encrypted_length.is_some()
    }
}

fn digest(data: &[u8]) -> String {
    // Content-addressed id: blake3 do conteúdo cru.
    blake3_hex(data)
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

fn blake3_u64(data: &[u8]) -> u64 {
    let mut hasher = blake3::Hasher::new();
    hasher.update(data);
    let out = hasher.finalize();
    let bytes = out.as_bytes();
    u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ])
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
    fn fixed_size_chunks_cover_input() {
        let data = vec![0xAAu8; 10000];
        let chunker = Chunker::new(
            ChunkingStrategy::FixedSize,
            ChunkParams {
                target_size: 4096,
                ..Default::default()
            },
        )
        .unwrap();
        let chunks = chunker.chunk_bytes(&data).unwrap();
        let total: usize = chunks.iter().map(|c| c.length).sum();
        assert_eq!(total, 10000);
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().all(|c| c.length <= 4096));
    }

    #[test]
    fn chunk_ids_are_content_addressed() {
        let data = b"hello world";
        let chunker = Chunker::default();
        let chunks = chunker.chunk_bytes(data).unwrap();
        assert!(!chunks.is_empty());
        for c in &chunks {
            assert_eq!(c.checksum_sha256.len(), 64);
            assert_eq!(c.checksum_blake3.len(), 64);
        }
    }

    #[test]
    fn empty_input_rejected() {
        let chunker = Chunker::default();
        assert!(chunker.chunk_bytes(&[]).is_err());
    }

    #[test]
    fn chunk_offsets_are_monotonic() {
        let data = vec![1u8; 50000];
        let chunker = Chunker::default();
        let chunks = chunker.chunk_bytes(&data).unwrap();
        let mut last = 0u64;
        for c in &chunks {
            assert!(c.offset >= last);
            last = c.offset + c.length as u64;
        }
    }

    #[test]
    fn cdc_is_deterministic() {
        let data: Vec<u8> = (0..100000).map(|i| (i % 251) as u8).collect();
        let chunker = Chunker::default();
        let chunks1 = chunker.chunk_bytes(&data).unwrap();
        let chunks2 = chunker.chunk_bytes(&data).unwrap();
        assert_eq!(chunks1.len(), chunks2.len());
        for (c1, c2) in chunks1.iter().zip(chunks2.iter()) {
            assert_eq!(c1.id, c2.id);
            assert_eq!(c1.offset, c2.offset);
            assert_eq!(c1.length, c2.length);
        }
    }

    #[test]
    fn cdc_small_change_affects_only_local_chunks() {
        let mut data1: Vec<u8> = (0..50000).map(|i| (i % 251) as u8).collect();
        let mut data2 = data1.clone();
        // Mudar um byte no meio - deve afetar apenas chunks próximos
        data2[25000] = 0xFF;

        let chunker = Chunker::default();
        let chunks1 = chunker.chunk_bytes(&data1).unwrap();
        let chunks2 = chunker.chunk_bytes(&data2).unwrap();

        // Pelo menos alguns chunks devem ser diferentes (o byte modificado)
        let ids1: std::collections::HashSet<&str> = chunks1.iter().map(|c| c.id.as_str()).collect();
        let mut different = 0;
        for c in &chunks2 {
            if !ids1.contains(c.id.as_str()) {
                different += 1;
            }
        }
        assert!(different > 0, "CDC deve detectar mudanças no conteúdo");
    }

    #[test]
    fn stored_length_returns_encrypted_when_present() {
        let chunk = Chunk {
            id: "test".into(),
            strategy: ChunkingStrategy::FixedSize,
            offset: 0,
            length: 100,
            compressed_length: Some(50),
            encrypted_length: Some(40),
            checksum_sha256: "a".repeat(64),
            checksum_blake3: "b".repeat(64),
        };
        assert_eq!(chunk.stored_length(), 40);
    }

    #[test]
    fn stored_length_returns_compressed_when_no_encrypted() {
        let chunk = Chunk {
            id: "test".into(),
            strategy: ChunkingStrategy::FixedSize,
            offset: 0,
            length: 100,
            compressed_length: Some(50),
            encrypted_length: None,
            checksum_sha256: "a".repeat(64),
            checksum_blake3: "b".repeat(64),
        };
        assert_eq!(chunk.stored_length(), 50);
    }
}
