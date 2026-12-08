//! `StorePort` over rusqlite (bundled SQLite). WAL + busy_timeout so the
//! session store survives concurrent readers.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use qrush_core::error::{CoreError, CoreResult};
use qrush_core::ports::StorePort;
use rusqlite::Connection;

pub struct SessionStore {
    conn: Mutex<Connection>,
}

impl SessionStore {
    /// Opens (or creates) the database and its schema.
    pub fn open(path: &Path) -> CoreResult<Self> {
        let conn = Connection::open(path).map_err(store_err)?;
        Self::init(conn)
    }

    /// In-memory store, for tests and headless runs.
    pub fn in_memory() -> CoreResult<Self> {
        Self::init(Connection::open_in_memory().map_err(store_err)?)
    }

    fn init(conn: Connection) -> CoreResult<Self> {
        conn.busy_timeout(Duration::from_millis(2_000))
            .map_err(store_err)?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(store_err)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS session (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );",
        )
        .map_err(store_err)?;
        Ok(Self { conn: Mutex::new(conn) })
    }
}

fn store_err(e: rusqlite::Error) -> CoreError {
    CoreError::Store(e.to_string())
}

fn lock_err<T>(_: std::sync::PoisonError<T>) -> CoreError {
    CoreError::Store("session store lock poisoned".to_string())
}

impl StorePort for SessionStore {
    fn get(&self, key: &str) -> CoreResult<Option<String>> {
        let conn = self.conn.lock().map_err(lock_err)?;
        let mut stmt = conn
            .prepare("SELECT value FROM session WHERE key = ?1")
            .map_err(store_err)?;
        let mut rows = stmt.query([key]).map_err(store_err)?;
        match rows.next().map_err(store_err)? {
            Some(row) => Ok(Some(row.get(0).map_err(store_err)?)),
            None => Ok(None),
        }
    }

    fn set(&self, key: &str, value: &str) -> CoreResult<()> {
        let conn = self.conn.lock().map_err(lock_err)?;
        conn.execute(
            "INSERT INTO session (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [key, value],
        )
        .map_err(store_err)?;
        Ok(())
    }

    fn delete(&self, key: &str) -> CoreResult<()> {
        let conn = self.conn.lock().map_err(lock_err)?;
        conn.execute("DELETE FROM session WHERE key = ?1", [key])
            .map_err(store_err)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrush_core::ports::session_keys;

    #[test]
    fn set_get_delete_roundtrip() {
        let store = SessionStore::in_memory().unwrap();
        assert_eq!(store.get(session_keys::LAST_OPEN_FILE).unwrap(), None);

        store.set(session_keys::LAST_OPEN_FILE, "src/main.rs").unwrap();
        assert_eq!(
            store.get(session_keys::LAST_OPEN_FILE).unwrap(),
            Some("src/main.rs".to_string())
        );

        store.set(session_keys::LAST_OPEN_FILE, "src/lib.rs").unwrap();
        assert_eq!(
            store.get(session_keys::LAST_OPEN_FILE).unwrap(),
            Some("src/lib.rs".to_string())
        );

        store.delete(session_keys::LAST_OPEN_FILE).unwrap();
        assert_eq!(store.get(session_keys::LAST_OPEN_FILE).unwrap(), None);
    }
}
