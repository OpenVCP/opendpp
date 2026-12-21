//! Índice de deduplicação por conteúdo.
//!
//! Mapeia chunk ids para localizações de armazenamento, permitindo detectar
//! chunks já existentes e evitar gravações duplicadas.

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
    pub created_at: u64,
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

    /// Número total de chunks únicos indexados.
    pub fn len(&self) -> usize {
        let map = self.entries.read().unwrap();
        map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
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
            created_at: 1,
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
            created_at: 1,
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
            created_at: 1,
        };
        index.register(entry);
        assert_eq!(index.increment_ref("x"), Some(2));
        assert_eq!(index.decrement_ref("x"), Some(1));
        assert_eq!(index.decrement_ref("x"), Some(0));
        assert_eq!(index.decrement_ref("x"), Some(0));
    }
}
