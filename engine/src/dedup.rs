//! Índice de deduplicação por conteúdo.
//!
//! Mapeia chunk ids para localizações de armazenamento, permitindo detectar
//! chunks já existentes e evitar gravações duplicadas. Suporta contagem de
//! referências para garbage collection segura.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Entrada do índice de deduplicação.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedupEntry {
    pub chunk_id: String,
    pub repository: String,
    pub object_path: String,
    pub reference_count: u64,
    pub size: usize,
    pub compressed_size: usize,
    pub created_at: u64,
    pub last_accessed: u64,
}

/// Índice em memória (substituído por armazenamento persistente no futuro).
#[derive(Default)]
pub struct DedupIndex {
    entries: Arc<RwLock<HashMap<String, DedupEntry>>>,
}

impl DedupIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registra um chunk no índice. Retorna true se o chunk era novo.
    pub fn register(&self, entry: DedupEntry) -> bool {
        self.entries
            .write()
            .unwrap()
            .insert(entry.chunk_id.clone(), entry)
            .is_none()
    }

    /// Consulta um chunk pelo id.
    pub fn get(&self, chunk_id: &str) -> Option<DedupEntry> {
        let map = self.entries.read().unwrap();
        map.get(chunk_id).cloned()
    }

    /// Incrementa a contagem de referências de um chunk.
    pub fn increment_ref(&self, chunk_id: &str) -> Option<u64> {
        let mut map = self.entries.write().unwrap();
        let entry = map.get_mut(chunk_id)?;
        entry.reference_count += 1;
        entry.last_accessed = now_ms();
        Some(entry.reference_count)
    }

    /// Decrementa a contagem de referências. Retorna a nova contagem.
    pub fn decrement_ref(&self, chunk_id: &str) -> Option<u64> {
        let mut map = self.entries.write().unwrap();
        let entry = map.get_mut(chunk_id)?;
        if entry.reference_count > 0 {
            entry.reference_count -= 1;
        }
        Some(entry.reference_count)
    }

    /// Retorna chunks com zero referências (candidatos a garbage collection).
    pub fn unreferenced(&self) -> Vec<DedupEntry> {
        let map = self.entries.read().unwrap();
        map.values()
            .filter(|e| e.reference_count == 0)
            .cloned()
            .collect()
    }

    /// Número total de chunks únicos indexados.
    pub fn len(&self) -> usize {
        let map = self.entries.read().unwrap();
        map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Estatísticas do índice.
    pub fn stats(&self) -> DedupStats {
        let map = self.entries.read().unwrap();
        let total_refs: u64 = map.values().map(|e| e.reference_count).sum();
        let total_size: usize = map.values().map(|e| e.size).sum();
        let total_compressed: usize = map.values().map(|e| e.compressed_size).sum();
        DedupStats {
            unique_chunks: map.len(),
            total_references: total_refs,
            total_size_bytes: total_size,
            total_compressed_bytes: total_compressed,
        }
    }
}

/// Estatísticas de deduplicação.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DedupStats {
    pub unique_chunks: usize,
    pub total_references: u64,
    pub total_size_bytes: usize,
    pub total_compressed_bytes: usize,
}

impl DedupStats {
    pub fn dedup_ratio(&self) -> f64 {
        if self.total_size_bytes == 0 {
            return 1.0;
        }
        self.total_compressed_bytes as f64 / self.total_size_bytes as f64
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_new_chunk_returns_true() {
        let index = DedupIndex::new();
        let entry = DedupEntry {
            chunk_id: "abc".into(),
            repository: "local".into(),
            object_path: "chunks/abc".into(),
            reference_count: 1,
            size: 100,
            compressed_size: 80,
            created_at: 1,
            last_accessed: 1,
        };
        assert!(index.register(entry));
    }

    #[test]
    fn register_duplicate_chunk_returns_false() {
        let index = DedupIndex::new();
        let entry = DedupEntry {
            chunk_id: "abc".into(),
            repository: "local".into(),
            object_path: "chunks/abc".into(),
            reference_count: 1,
            size: 100,
            compressed_size: 80,
            created_at: 1,
            last_accessed: 1,
        };
        assert!(index.register(entry.clone()));
        assert!(!index.register(entry));
    }

    #[test]
    fn ref_count_increment_decrement() {
        let index = DedupIndex::new();
        let entry = DedupEntry {
            chunk_id: "x".into(),
            repository: "r".into(),
            object_path: "p".into(),
            reference_count: 1,
            size: 10,
            compressed_size: 8,
            created_at: 1,
            last_accessed: 1,
        };
        index.register(entry);
        assert_eq!(index.increment_ref("x"), Some(2));
        assert_eq!(index.decrement_ref("x"), Some(1));
        assert_eq!(index.decrement_ref("x"), Some(0));
        assert_eq!(index.decrement_ref("x"), Some(0));
    }

    #[test]
    fn unreferenced_chunks() {
        let index = DedupIndex::new();
        let entry = DedupEntry {
            chunk_id: "unref".into(),
            repository: "r".into(),
            object_path: "p".into(),
            reference_count: 0,
            size: 10,
            compressed_size: 8,
            created_at: 1,
            last_accessed: 1,
        };
        index.register(entry);
        let unref = index.unreferenced();
        assert_eq!(unref.len(), 1);
        assert_eq!(unref[0].chunk_id, "unref");
    }

    #[test]
    fn stats_dedup_ratio() {
        let index = DedupIndex::new();
        let entry = DedupEntry {
            chunk_id: "a".into(),
            repository: "r".into(),
            object_path: "p".into(),
            reference_count: 1,
            size: 1000,
            compressed_size: 400,
            created_at: 1,
            last_accessed: 1,
        };
        index.register(entry);
        let stats = index.stats();
        assert_eq!(stats.unique_chunks, 1);
        assert!((stats.dedup_ratio() - 0.4).abs() < 0.001);
    }
}
