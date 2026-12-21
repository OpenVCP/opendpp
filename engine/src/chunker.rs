//! Content-defined and fixed-size chunking.
//!
//! Divide o fluxo de dados em chunks para deduplicação por conteúdo.
//! Nenhuma estratégia é ativada por padrão sem configuração explícita.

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

/// Chunker produz chunks a partir de um leitor de dados.
pub struct Chunker {
    strategy: ChunkingStrategy,
    target_size: usize,
    min_size: usize,
    max_size: usize,
}

impl Chunker {
    /// Cria um chunker com a estratégia e tamanhos alvo.
    pub fn new(strategy: ChunkingStrategy, target_size: usize) -> Result<Self, ChunkerError> {
        if target_size == 0 {
            return Err(ChunkerError::InvalidStrategy);
        }
        Ok(Self {
            strategy,
            target_size,
            min_size: target_size / 4,
            max_size: target_size * 2,
        })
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
        for piece in data.chunks(self.target_size) {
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

    fn chunk_content_defined(&self, data: &[u8]) -> Result<Vec<Chunk>, ChunkerError> {
        // Implementação simplificada de CDC com janela rolante baseada em blake3.
        // Produz chunk quando o hash da janela tem N bits inferiores zero.
        const WINDOW: usize = 48;
        const MASK: u64 = 0x0FFF; // ~1/4096 chance de corte por byte -> ~4KB alvo
        let mut chunks = Vec::new();
        let mut start: usize = 0;
        let n = data.len();
        let mut i = 0;
        while i < n {
            let end = (i + WINDOW).min(n);
            let window = &data[i..end];
            let h = blake3_u64(window);
            let cut = (h & MASK) == 0 || end >= n || (i - start) >= self.max_size;
            let size = i - start;
            let ready = cut && size >= self.min_size;
            if ready || end >= n {
                let actual_end = if end >= n { n } else { i + 1 };
                let piece = &data[start..actual_end];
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
                start = actual_end;
                i = actual_end;
            } else {
                i += 1;
            }
        }
        Ok(chunks)
    }
}

impl Default for Chunker {
    fn default() -> Self {
        Self::new(ChunkingStrategy::ContentDefined, 4 * 1024).expect("default chunker valid")
    }
}

impl Chunk {
    /// Tamanho efetivo a ser armazenado (comprimido > cru).
    pub fn stored_length(&self) -> usize {
        self.encrypted_length
            .or(self.compressed_length)
            .unwrap_or(self.length)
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
        let chunker = Chunker::new(ChunkingStrategy::FixedSize, 4096).unwrap();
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
}
