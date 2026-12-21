//! Compressão de chunks.
//!
//! Delegada ao Zstandard (zstd) via crate auditada. Nenhum algoritmo próprio.

use std::io::{Read, Write};
use thiserror::Error;
use zstd::stream::read::Decoder as ZstdDecoder;
use zstd::stream::write::Encoder as ZstdEncoder;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompressionAlgorithm {
    #[default]
    Zstd,
    Lz4,
    None,
}

#[derive(Debug, Error)]
pub enum CompressionError {
    #[error("compression failed: {0}")]
    Compress(String),
    #[error("decompression failed: {0}")]
    Decompress(String),
    #[error("unsupported algorithm")]
    Unsupported,
}

/// Compressor aplica/desfaz compressão em blocos de dados.
pub struct Compressor {
    algorithm: CompressionAlgorithm,
    level: i32,
}

impl Compressor {
    pub fn new(algorithm: CompressionAlgorithm, level: i32) -> Self {
        Self { algorithm, level }
    }

    pub fn compress(&self, input: &[u8]) -> Result<Vec<u8>, CompressionError> {
        match self.algorithm {
            CompressionAlgorithm::Zstd => {
                let mut buf = Vec::new();
                let mut encoder = ZstdEncoder::new(&mut buf, self.level)
                    .map_err(|e| CompressionError::Compress(e.to_string()))?;
                encoder
                    .write_all(input)
                    .map_err(|e| CompressionError::Compress(e.to_string()))?;
                encoder
                    .finish()
                    .map_err(|e| CompressionError::Compress(e.to_string()))?;
                Ok(buf)
            }
            CompressionAlgorithm::Lz4 => Err(CompressionError::Unsupported),
            CompressionAlgorithm::None => Ok(input.to_vec()),
        }
    }

    pub fn decompress(&self, input: &[u8]) -> Result<Vec<u8>, CompressionError> {
        match self.algorithm {
            CompressionAlgorithm::Zstd => {
                let mut decoder = ZstdDecoder::new(input)
                    .map_err(|e| CompressionError::Decompress(e.to_string()))?;
                let mut buf = Vec::new();
                decoder
                    .read_to_end(&mut buf)
                    .map_err(|e| CompressionError::Decompress(e.to_string()))?;
                Ok(buf)
            }
            CompressionAlgorithm::Lz4 => Err(CompressionError::Unsupported),
            CompressionAlgorithm::None => Ok(input.to_vec()),
        }
    }

    pub fn ratio(&self, original: usize, compressed: usize) -> f64 {
        if original == 0 {
            return 1.0;
        }
        compressed as f64 / original as f64
    }
}

impl Default for Compressor {
    fn default() -> Self {
        Self::new(CompressionAlgorithm::Zstd, 3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zstd_roundtrip() {
        let compressor = Compressor::default();
        let data: Vec<u8> = (0..10000).map(|i| (i % 256) as u8).collect();
        let compressed = compressor.compress(&data).unwrap();
        assert!(compressed.len() < data.len());
        let decompressed = compressor.decompress(&compressed).unwrap();
        assert_eq!(decompressed, data);
    }

    #[test]
    fn none_algorithm_is_identity() {
        let compressor = Compressor::new(CompressionAlgorithm::None, 0);
        let data = b"test";
        assert_eq!(compressor.compress(data).unwrap(), data);
        assert_eq!(compressor.decompress(data).unwrap(), data);
    }
}
