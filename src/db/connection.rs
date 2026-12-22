use rusqlite::{Connection, Result as SqliteResult, params};
use std::path::Path;
use parking_lot::Mutex;
use std::sync::Arc;

pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> SqliteResult<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn initialize(&self) -> SqliteResult<()> {
        let conn = self.conn.lock();

        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS variables (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                device_id TEXT NOT NULL,
                address TEXT NOT NULL,
                data_type TEXT NOT NULL,
                scan_rate_ms INTEGER DEFAULT 1000,
                enabled INTEGER DEFAULT 1,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS devices (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                protocol TEXT NOT NULL,
                address TEXT,
                enabled INTEGER DEFAULT 1,
                config TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS alarm_definitions (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                variable_id TEXT NOT NULL,
                alarm_type TEXT NOT NULL,
                priority INTEGER DEFAULT 8,
                message TEXT,
                limits TEXT,
                enabled INTEGER DEFAULT 1,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (variable_id) REFERENCES variables(id)
            );

            CREATE TABLE IF NOT EXISTS alarm_events (
                id TEXT PRIMARY KEY,
                alarm_id TEXT NOT NULL,
                state TEXT NOT NULL,
                value TEXT,
                timestamp TEXT NOT NULL,
                acknowledged_by TEXT,
                acknowledged_at TEXT,
                FOREIGN KEY (alarm_id) REFERENCES alarm_definitions(id)
            );

            CREATE TABLE IF NOT EXISTS trend_archives (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                sample_interval_ms INTEGER NOT NULL,
                retention_days INTEGER DEFAULT 30,
                enabled INTEGER DEFAULT 1,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS trend_archive_variables (
                archive_id TEXT NOT NULL,
                variable_id TEXT NOT NULL,
                PRIMARY KEY (archive_id, variable_id),
                FOREIGN KEY (archive_id) REFERENCES trend_archives(id),
                FOREIGN KEY (variable_id) REFERENCES variables(id)
            );

            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                username TEXT UNIQUE NOT NULL,
                password_hash TEXT NOT NULL,
                role TEXT NOT NULL,
                enabled INTEGER DEFAULT 1,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                last_login TEXT
            );

            CREATE TABLE IF NOT EXISTS audit_log (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id TEXT,
                action TEXT NOT NULL,
                resource_type TEXT,
                resource_id TEXT,
                details TEXT,
                ip_address TEXT,
                timestamp TEXT DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (user_id) REFERENCES users(id)
            );

            CREATE TABLE IF NOT EXISTS system_config (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            );

            CREATE INDEX IF NOT EXISTS idx_variables_device ON variables(device_id);
            CREATE INDEX IF NOT EXISTS idx_alarm_events_alarm ON alarm_events(alarm_id);
            CREATE INDEX IF NOT EXISTS idx_alarm_events_timestamp ON alarm_events(timestamp);
            CREATE INDEX IF NOT EXISTS idx_audit_log_user ON audit_log(user_id);
            CREATE INDEX IF NOT EXISTS idx_audit_log_timestamp ON audit_log(timestamp);
            "#,
        )?;

        Ok(())
    }

    pub fn log_audit(&self, user_id: Option<&str>, action: &str, details: Option<&str>) -> SqliteResult<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO audit_log (user_id, action, details) VALUES (?1, ?2, ?3)",
            params![user_id, action, details],
        )?;
        Ok(())
    }

    pub fn get_connection(&self) -> Arc<Mutex<Connection>> {
        self.conn.clone()
    }
}

impl Clone for Database {
    fn clone(&self) -> Self {
        Self {
            conn: self.conn.clone(),
        }
    }
}
