//! Índice de deduplicação por conteúdo — persistente e transacional.
//!
//! Substitui o índice exclusivamente em memória (seção 4.5) por um índice
//! SQLite com transações ACID, garantindo que o índice sobreviva a
//! reinicializações do engine e permaneça consistente com o storage.
//!
//! Tabelas:
//!   chunks(chunk_id TEXT PRIMARY KEY, repository TEXT, object_path TEXT,
//!          reference_count INTEGER, size INTEGER, compressed_size INTEGER,
//!          created_at INTEGER, last_accessed INTEGER)
//!   journal(id INTEGER PRIMARY KEY AUTOINCREMENT, operation TEXT NOT NULL,
//!           chunk_id TEXT NOT NULL, repository TEXT NOT NULL,
//!           created_at INTEGER NOT NULL)

use serde::{Deserialize, Serialize};
use std::path::Path;
use rusqlite::OptionalExtension;
use thiserror::Error;

/// Erros do índice de deduplicação.
#[derive(Debug, Error)]
pub enum DedupError {
    #[error("database error: {0}")]
    Database(String),
    #[error("chunk not found: {0}")]
    ChunkNotFound(String),
    #[error("serialization error: {0}")]
    Serialization(String),
}

/// Tipo de operação registrada no journal (para crash recovery).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum JournalOperation {
    StoreChunk,
    DeleteChunk,
    SaveManifest,
    IncrementRef,
    DecrementRef,
}

/// Entrada do journal de operações.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: Option<i64>,
    pub operation: JournalOperation,
    pub chunk_id: String,
    pub repository: String,
    pub created_at: u64,
}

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

/// Índice de deduplicação persistente (SQLite, transacional).
pub struct DedupIndex {
    conn: rusqlite::Connection,
}

impl DedupIndex {
    /// Abre (ou cria) o índice no caminho especificado.
    pub fn new(path: &Path) -> Result<Self, DedupError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| DedupError::Database(e.to_string()))?;
        }
        let conn = rusqlite::Connection::open(path)
            .map_err(|e| DedupError::Database(e.to_string()))?;

        // Ativar WAL para melhor concorrência leitura/escrita.
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON;",
        )
        .map_err(|e| DedupError::Database(e.to_string()))?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS chunks (
                chunk_id TEXT PRIMARY KEY NOT NULL,
                repository TEXT NOT NULL DEFAULT 'default',
                object_path TEXT NOT NULL,
                reference_count INTEGER NOT NULL DEFAULT 1,
                size INTEGER NOT NULL,
                compressed_size INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                last_accessed INTEGER NOT NULL
            )",
            [],
        )
        .map_err(|e| DedupError::Database(e.to_string()))?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS journal (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                operation TEXT NOT NULL,
                chunk_id TEXT NOT NULL,
                repository TEXT NOT NULL,
                created_at INTEGER NOT NULL
            )",
            [],
        )
        .map_err(|e| DedupError::Database(e.to_string()))?;

        Ok(Self { conn })
    }

    /// Registra um chunk no índice dentro de uma transação.
    /// Retorna true se o chunk era novo (não existia previamente).
    pub fn register(&mut self, entry: &DedupEntry) -> Result<bool, DedupError> {
        let tx = self.conn.transaction().map_err(|e| DedupError::Database(e.to_string()))?;

        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM chunks WHERE chunk_id = ?1)",
                [&entry.chunk_id],
                |row| row.get(0),
            )
            .map_err(|e| DedupError::Database(e.to_string()))?;

        if exists {
            tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
            return Ok(false);
        }

        tx.execute(
            "INSERT INTO chunks (chunk_id, repository, object_path, reference_count,
                              size, compressed_size, created_at, last_accessed)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                &entry.chunk_id,
                &entry.repository,
                &entry.object_path,
                entry.reference_count as i64,
                entry.size as i64,
                entry.compressed_size as i64,
                entry.created_at as i64,
                entry.last_accessed as i64,
            ],
        )
        .map_err(|e| DedupError::Database(e.to_string()))?;

        tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
        Ok(true)
    }

    /// Consulta um chunk pelo id.
    pub fn get(&self, chunk_id: &str) -> Result<Option<DedupEntry>, DedupError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT chunk_id, repository, object_path, reference_count,
                        size, compressed_size, created_at, last_accessed
                 FROM chunks WHERE chunk_id = ?1",
            )
            .map_err(|e| DedupError::Database(e.to_string()))?;

        let row = stmt.query_row([chunk_id], |row| {
            Ok(DedupEntry {
                chunk_id: row.get(0)?,
                repository: row.get(1)?,
                object_path: row.get(2)?,
                reference_count: row.get::<_, i64>(3)? as u64,
                size: row.get::<_, i64>(4)? as usize,
                compressed_size: row.get::<_, i64>(5)? as usize,
                created_at: row.get::<_, i64>(6)? as u64,
                last_accessed: row.get::<_, i64>(7)? as u64,
            })
        });

        row.optional().map_err(|e| DedupError::Database(e.to_string()))
    }

    /// Incrementa a contagem de referências de um chunk.
    pub fn increment_ref(&mut self, chunk_id: &str) -> Result<Option<u64>, DedupError> {
        let tx = self.conn.transaction().map_err(|e| DedupError::Database(e.to_string()))?;

        let entry: Option<DedupEntry> = tx
            .query_row(
                "SELECT chunk_id, repository, object_path, reference_count,
                        size, compressed_size, created_at, last_accessed
                 FROM chunks WHERE chunk_id = ?1",
                [chunk_id],
                |row| {
                    Ok(DedupEntry {
                        chunk_id: row.get(0)?,
                        repository: row.get(1)?,
                        object_path: row.get(2)?,
                        reference_count: row.get::<_, i64>(3)? as u64,
                        size: row.get::<_, i64>(4)? as usize,
                        compressed_size: row.get::<_, i64>(5)? as usize,
                        created_at: row.get::<_, i64>(6)? as u64,
                        last_accessed: row.get::<_, i64>(7)? as u64,
                    })
                },
            )
            .optional()
            .map_err(|e| DedupError::Database(e.to_string()))?;

        let Some(mut entry) = entry else {
            tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
            return Ok(None);
        };

        entry.reference_count += 1;
        entry.last_accessed = now_ms();

        tx.execute(
            "UPDATE chunks SET reference_count = ?1, last_accessed = ?2 WHERE chunk_id = ?3",
            rusqlite::params![entry.reference_count as i64, entry.last_accessed as i64, chunk_id],
        )
        .map_err(|e| DedupError::Database(e.to_string()))?;

        tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
        Ok(Some(entry.reference_count))
    }

    /// Decrementa a contagem de referências. Retorna a nova contagem.
    pub fn decrement_ref(&mut self, chunk_id: &str) -> Result<Option<u64>, DedupError> {
        let tx = self.conn.transaction().map_err(|e| DedupError::Database(e.to_string()))?;

        let entry: Option<u64> = tx
            .query_row(
                "SELECT reference_count FROM chunks WHERE chunk_id = ?1",
                [chunk_id],
                |row| row.get::<_, i64>(0).map(|v| v as u64),
            )
            .optional()
            .map_err(|e| DedupError::Database(e.to_string()))?;

        let Some(count) = entry else {
            tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
            return Ok(None);
        };

        let new_count = count.saturating_sub(1);
        let now = now_ms();

        tx.execute(
            "UPDATE chunks SET reference_count = ?1, last_accessed = ?2 WHERE chunk_id = ?3",
            rusqlite::params![new_count as i64, now, chunk_id],
        )
        .map_err(|e| DedupError::Database(e.to_string()))?;

        tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
        Ok(Some(new_count))
    }

    /// Retorna chunks com zero referências (candidatos a garbage collection).
    pub fn unreferenced(&self) -> Result<Vec<DedupEntry>, DedupError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT chunk_id, repository, object_path, reference_count,
                        size, compressed_size, created_at, last_accessed
                 FROM chunks WHERE reference_count = 0",
            )
            .map_err(|e| DedupError::Database(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(DedupEntry {
                    chunk_id: row.get(0)?,
                    repository: row.get(1)?,
                    object_path: row.get(2)?,
                    reference_count: row.get::<_, i64>(3)? as u64,
                    size: row.get::<_, i64>(4)? as usize,
                    compressed_size: row.get::<_, i64>(5)? as usize,
                    created_at: row.get::<_, i64>(6)? as u64,
                    last_accessed: row.get::<_, i64>(7)? as u64,
                })
            })
            .map_err(|e| DedupError::Database(e.to_string()))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| DedupError::Database(e.to_string()))?);
        }
        Ok(out)
    }

    /// Número total de chunks únicos indexados.
    pub fn len(&self) -> Result<usize, DedupError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM chunks", [], |row| row.get(0))
            .map_err(|e| DedupError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    pub fn is_empty(&self) -> Result<bool, DedupError> {
        self.len().map(|l| l == 0)
    }

    /// Estatísticas do índice.
    pub fn stats(&self) -> Result<DedupStats, DedupError> {
        let (unique_chunks, total_references, total_size, total_compressed): (i64, i64, i64, i64) =
            self.conn
                .query_row(
                    "SELECT COUNT(*), COALESCE(SUM(reference_count),0),
                            COALESCE(SUM(size),0), COALESCE(SUM(compressed_size),0)
                     FROM chunks",
                    [],
                    |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                        ))
                    },
                )
                .map_err(|e| DedupError::Database(e.to_string()))?;

        Ok(DedupStats {
            unique_chunks: unique_chunks as usize,
            total_references: total_references as u64,
            total_size_bytes: total_size as usize,
            total_compressed_bytes: total_compressed as usize,
        })
    }

    /// Fecha a conexão explicitamente (opcional; o Drop também fecha).
    pub fn close(mut self) -> Result<(), DedupError> {
        match self.conn.close() {
            Ok(()) => Ok(()),
            Err((_conn, e)) => Err(DedupError::Database(e.to_string())),
        }
    }

    /// Escreve uma entrada no journal de operações (crash recovery).
    pub fn write_journal_entry(
        &mut self,
        operation: JournalOperation,
        chunk_id: &str,
        repository: &str,
    ) -> Result<(), DedupError> {
        let tx = self.conn.transaction().map_err(|e| DedupError::Database(e.to_string()))?;

        let op_str = match operation {
            JournalOperation::StoreChunk => "store_chunk",
            JournalOperation::DeleteChunk => "delete_chunk",
            JournalOperation::SaveManifest => "save_manifest",
            JournalOperation::IncrementRef => "increment_ref",
            JournalOperation::DecrementRef => "decrement_ref",
        };

        tx.execute(
            "INSERT INTO journal (operation, chunk_id, repository, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![op_str, chunk_id, repository, now_ms() as i64],
        )
        .map_err(|e| DedupError::Database(e.to_string()))?;

        tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
        Ok(())
    }

    /// Retorna todas as entradas do journal ordenadas por id.
    pub fn journal_entries(&self) -> Result<Vec<JournalEntry>, DedupError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, operation, chunk_id, repository, created_at
                 FROM journal ORDER BY id",
            )
            .map_err(|e| DedupError::Database(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                let op_str: String = row.get(1)?;
                let operation = match op_str.as_str() {
                    "store_chunk" => JournalOperation::StoreChunk,
                    "delete_chunk" => JournalOperation::DeleteChunk,
                    "save_manifest" => JournalOperation::SaveManifest,
                    "increment_ref" => JournalOperation::IncrementRef,
                    "decrement_ref" => JournalOperation::DecrementRef,
                    _ => return Err(rusqlite::Error::InvalidColumnType(1, "operation".to_string(), rusqlite::types::Type::Text)),
                };
                Ok(JournalEntry {
                    id: row.get(0)?,
                    operation,
                    chunk_id: row.get(2)?,
                    repository: row.get(3)?,
                    created_at: row.get::<_, i64>(4)? as u64,
                })
            })
            .map_err(|e| DedupError::Database(e.to_string()))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| DedupError::Database(e.to_string()))?);
        }
        Ok(out)
    }

    /// Limpa entradas antigas do journal (manutenção).
    pub fn clear_journal(&mut self) -> Result<usize, DedupError> {
        let tx = self.conn.transaction().map_err(|e| DedupError::Database(e.to_string()))?;
        let count: i64 = tx
            .query_row("SELECT COUNT(*) FROM journal", [], |row| row.get(0))
            .map_err(|e| DedupError::Database(e.to_string()))?;
        tx.execute("DELETE FROM journal", [])
            .map_err(|e| DedupError::Database(e.to_string()))?;
        tx.commit().map_err(|e| DedupError::Database(e.to_string()))?;
        Ok(count as usize)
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
    use std::env;

    static DEDUP_TEST_COUNTER: std::sync::atomic::AtomicU64 =
        std::sync::atomic::AtomicU64::new(0);

    fn temp_db() -> (DedupIndex, std::path::PathBuf) {
        let n = DEDUP_TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = env::temp_dir().join(format!(
            "opendpp-dedup-test-{}-{}",
            std::process::id(),
            n
        ));
        let path = dir.join("dedup.db");
        let index = DedupIndex::new(&path).unwrap();
        (index, path)
    }

    #[test]
    fn register_new_and_duplicate() {
        let (mut index, _path) = temp_db();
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
        assert!(index.register(&entry).unwrap());
        assert!(!index.register(&entry).unwrap());
    }

    #[test]
    fn get_and_ref_count() {
        let (mut index, _path) = temp_db();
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
        index.register(&entry).unwrap();
        assert_eq!(index.get("x").unwrap().unwrap().reference_count, 1);
        assert_eq!(index.increment_ref("x").unwrap(), Some(2));
        assert_eq!(index.get("x").unwrap().unwrap().reference_count, 2);
        assert_eq!(index.decrement_ref("x").unwrap(), Some(1));
        assert_eq!(index.decrement_ref("x").unwrap(), Some(0));
        assert_eq!(index.decrement_ref("x").unwrap(), Some(0));
    }

    #[test]
    fn unreferenced() {
        let (mut index, _path) = temp_db();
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
        index.register(&entry).unwrap();
        let unref = index.unreferenced().unwrap();
        assert_eq!(unref.len(), 1);
        assert_eq!(unref[0].chunk_id, "unref");
    }

    #[test]
    fn persists_across_reopen() {
        let n = DEDUP_TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = env::temp_dir().join(format!(
            "opendpp-dedup-persist-{}-{}",
            std::process::id(),
            n
        ));
        let path = dir.join("dedup.db");
        {
            let mut index = DedupIndex::new(&path).unwrap();
            let entry = DedupEntry {
                chunk_id: "persist-me".into(),
                repository: "r".into(),
                object_path: "p".into(),
                reference_count: 1,
                size: 5,
                compressed_size: 4,
                created_at: 1,
                last_accessed: 1,
            };
            index.register(&entry).unwrap();
            // Fecha explicitamente para forçar flush.
            index.close().unwrap();
        }
        // Reabre o mesmo banco.
        let index2 = DedupIndex::new(&path).unwrap();
        assert!(index2.get("persist-me").unwrap().is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn journal_write_and_read() {
        let (mut index, _path) = temp_db();
        index
            .write_journal_entry(
                JournalOperation::StoreChunk,
                "chunk-abc",
                "repo-local",
            )
            .unwrap();
        index
            .write_journal_entry(
                JournalOperation::IncrementRef,
                "chunk-abc",
                "repo-local",
            )
            .unwrap();

        let entries = index.journal_entries().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].operation, JournalOperation::StoreChunk);
        assert_eq!(entries[0].chunk_id, "chunk-abc");
        assert_eq!(entries[1].operation, JournalOperation::IncrementRef);
    }

    #[test]
    fn journal_persists_across_reopen() {
        let n = DEDUP_TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = env::temp_dir().join(format!(
            "opendpp-dedup-journal-{}-{}",
            std::process::id(),
            n
        ));
        let path = dir.join("dedup.db");
        {
            let mut index = DedupIndex::new(&path).unwrap();
            index
                .write_journal_entry(
                    JournalOperation::StoreChunk,
                    "chunk-journal",
                    "repo-local",
                )
                .unwrap();
            index.close().unwrap();
        }
        let index2 = DedupIndex::new(&path).unwrap();
        let entries = index2.journal_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].chunk_id, "chunk-journal");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
