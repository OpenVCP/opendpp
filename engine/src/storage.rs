//! Armazenamento de chunks no filesystem local.
//!
//! Salva chunks como arquivos individuais organizados por diretórios
//! baseados nos primeiros caracteres do chunk id, evitando diretórios
//! com muitos arquivos.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Erros de storage.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("io error: {0}")]
    Io(String),
    #[error("chunk not found: {0}")]
    ChunkNotFound(String),
    #[error("invalid path: {0}")]
    InvalidPath(String),
    #[error("storage not initialized: {0}")]
    NotInitialized(String),
}

/// Resultado de armazenamento de um chunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredChunk {
    pub chunk_id: String,
    pub path: PathBuf,
    pub size: usize,
}

/// Storage local baseado em filesystem.
pub struct LocalStorage {
    root: PathBuf,
}

impl LocalStorage {
    /// Cria um novo storage local no diretório especificado.
    pub fn new(root: &Path) -> Result<Self, StorageError> {
        fs::create_dir_all(root).map_err(|e| StorageError::Io(e.to_string()))?;
        Ok(Self {
            root: root.to_path_buf(),
        })
    }

    /// Salva um chunk no storage.
    pub fn store_chunk(&self, chunk_id: &str, data: &[u8]) -> Result<StoredChunk, StorageError> {
        let path = self.chunk_path(chunk_id);

        // Criar diretórios pais
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| StorageError::Io(e.to_string()))?;
        }

        // Escrever arquivo
        fs::write(&path, data).map_err(|e| StorageError::Io(e.to_string()))?;

        let size = data.len();
        Ok(StoredChunk {
            chunk_id: chunk_id.to_string(),
            path,
            size,
        })
    }

    /// Lê um chunk do storage.
    pub fn read_chunk(&self, chunk_id: &str) -> Result<Vec<u8>, StorageError> {
        let path = self.chunk_path(chunk_id);

        if !path.exists() {
            return Err(StorageError::ChunkNotFound(chunk_id.to_string()));
        }

        let mut file = fs::File::open(&path).map_err(|e| StorageError::Io(e.to_string()))?;
        let mut data = Vec::new();
        file.read_to_end(&mut data)
            .map_err(|e| StorageError::Io(e.to_string()))?;

        Ok(data)
    }

    /// Remove um chunk do storage.
    pub fn delete_chunk(&self, chunk_id: &str) -> Result<(), StorageError> {
        let path = self.chunk_path(chunk_id);

        if !path.exists() {
            return Err(StorageError::ChunkNotFound(chunk_id.to_string()));
        }

        fs::remove_file(&path).map_err(|e| StorageError::Io(e.to_string()))?;

        // Tentar remover diretório pai se estiver vazio
        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir(parent);
        }

        Ok(())
    }

    /// Verifica se um chunk existe.
    pub fn chunk_exists(&self, chunk_id: &str) -> bool {
        self.chunk_path(chunk_id).exists()
    }

    /// Lista todos os chunks armazenados.
    pub fn list_chunks(&self) -> Result<Vec<String>, StorageError> {
        let mut chunks = Vec::new();
        self.list_chunks_recursive(&self.root, &mut chunks)?;
        Ok(chunks)
    }

    /// Retorna o tamanho total armazenado em bytes.
    pub fn total_size(&self) -> Result<u64, StorageError> {
        let mut total: u64 = 0;
        for chunk_id in self.list_chunks()? {
            if let Ok(metadata) = fs::metadata(self.chunk_path(&chunk_id)) {
                total += metadata.len();
            }
        }
        Ok(total)
    }

    /// Caminho do arquivo de um chunk baseado nos primeiros 2 caracteres do ID.
    fn chunk_path(&self, chunk_id: &str) -> PathBuf {
        if chunk_id.len() >= 2 {
            self.root
                .join(&chunk_id[..2])
                .join(format!("{}.chunk", chunk_id))
        } else {
            self.root.join(format!("{}.chunk", chunk_id))
        }
    }

    /// Lista chunks recursivamente.
    fn list_chunks_recursive(
        &self,
        dir: &Path,
        chunks: &mut Vec<String>,
    ) -> Result<(), StorageError> {
        if !dir.is_dir() {
            return Ok(());
        }

        for entry in fs::read_dir(dir).map_err(|e| StorageError::Io(e.to_string()))? {
            let entry = entry.map_err(|e| StorageError::Io(e.to_string()))?;
            let path = entry.path();

            if path.is_dir() {
                self.list_chunks_recursive(&path, chunks)?;
            } else if matches!(path.extension(), Some(e) if e == "chunk") {
                if let Some(stem) = path.file_stem() {
                    if let Some(name) = stem.to_str() {
                        chunks.push(name.to_string());
                    }
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_read_chunk() {
        let temp = std::env::temp_dir().join(format!("opendpp-test-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();

        let storage = LocalStorage::new(&temp).unwrap();
        let data = b"test data for storage";

        let stored = storage.store_chunk("abc123", data).unwrap();
        assert!(stored.path.exists());
        assert_eq!(stored.size, data.len());

        let read_back = storage.read_chunk("abc123").unwrap();
        assert_eq!(read_back, data);

        assert!(storage.chunk_exists("abc123"));
        assert!(!storage.chunk_exists("nonexistent"));

        // Cleanup
        storage.delete_chunk("abc123").unwrap();
        assert!(!storage.chunk_exists("abc123"));

        fs::remove_dir_all(&temp).unwrap();
    }

    #[test]
    fn list_chunks() {
        let temp = std::env::temp_dir().join(format!("opendpp-test-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();

        let storage = LocalStorage::new(&temp).unwrap();

        storage.store_chunk("aa111", b"data1").unwrap();
        storage.store_chunk("aa222", b"data2").unwrap();
        storage.store_chunk("bb333", b"data3").unwrap();

        let chunks = storage.list_chunks().unwrap();
        assert_eq!(chunks.len(), 3);

        // Cleanup
        fs::remove_dir_all(&temp).unwrap();
    }

    #[test]
    fn total_size() {
        let temp = std::env::temp_dir().join(format!("opendpp-test-{}", std::process::id()));
        fs::create_dir_all(&temp).unwrap();

        let storage = LocalStorage::new(&temp).unwrap();

        storage.store_chunk("size1", b"hello world").unwrap();
        storage.store_chunk("size2", b"").unwrap();

        let total = storage.total_size().unwrap();
        assert_eq!(total, 11);

        // Cleanup
        fs::remove_dir_all(&temp).unwrap();
    }
}
