//! Compressão de chunks.
//!
//! Delegada ao Zstandard (zstd) via crate auditada. Nenhum algoritmo próprio.
//! Suporta múltiplos níveis de compressão e estatísticas de taxa.

use std::io::{Read, Write};
use thiserror::Error;
use zstd::stream::read::Decoder as ZstdDecoder;
use zstd::stream::write::Encoder as ZstdEncoder;

/// Algoritmo de compressão suportado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum CompressionAlgorithm {
    #[default]
    Zstd,
    Lz4,
    None,
}

/// Erros de compressão.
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

    /// Retorna a taxa de compressão (compressed / original). 1.0 = sem compressão.
    pub fn ratio(&self, original: usize, compressed: usize) -> f64 {
        if original == 0 {
            return 1.0;
        }
        compressed as f64 / original as f64
    }

    /// Retorna a economia percentual (0.0 = sem economia, 1.0 = 100% economia).
    pub fn savings_ratio(&self, original: usize, compressed: usize) -> f64 {
        1.0 - self.ratio(original, compressed)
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

    #[test]
    fn compression_ratio_and_savings() {
        let compressor = Compressor::default();
        let data: Vec<u8> = vec![0u8; 100000];
        let compressed = compressor.compress(&data).unwrap();
        let ratio = compressor.ratio(100000, compressed.len());
        let savings = compressor.savings_ratio(100000, compressed.len());
        assert!(ratio < 1.0, "ratio deve ser < 1.0 para dados repetitivos");
        assert!(
            savings > 0.5,
            "savings deve ser > 0.5 para dados repetitivos"
        );
        assert!((ratio + savings - 1.0).abs() < 0.001);
    }

    #[test]
    fn high_compression_level_better_ratio() {
        let data: Vec<u8> = (0..50000).map(|i| (i % 256) as u8).collect();
        let c1 = Compressor::new(CompressionAlgorithm::Zstd, 1);
        let c9 = Compressor::new(CompressionAlgorithm::Zstd, 9);
        let r1 = c1.compress(&data).unwrap().len();
        let r9 = c9.compress(&data).unwrap().len();
        assert!(
            r9 <= r1,
            "nível 9 deve comprimir igual ou melhor que nível 1"
        );
    }
}
