use crate::core::provider::{ProbeResult, ProbeStatus};
use rusqlite::{params, Connection};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub(crate) struct RunRecord {
    pub(crate) id: i64,
    pub(crate) provider: String,
    pub(crate) started_at: String,
    pub(crate) total: i64,
    pub(crate) ok_count: i64,
}

#[derive(Clone, Debug)]
pub(crate) struct AlertRecord {
    pub(crate) ts: String,
    pub(crate) model: String,
    pub(crate) from_status: String,
    pub(crate) to_status: String,
}

#[derive(Clone, Debug)]
pub(crate) struct RunDetail {
    pub(crate) model: String,
    pub(crate) status: ProbeStatus,
    pub(crate) latency_ms: i64,
    pub(crate) error: String,
}

/// Diretório de dados da app (`%APPDATA%\ApiVerifier`), criado se faltar.
pub(crate) fn appdata_dir() -> PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(base).join("ApiVerifier");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub(crate) fn db_path() -> PathBuf {
    appdata_dir().join("data.db")
}

pub(crate) fn open_db() -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS runs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            provider TEXT NOT NULL,
            base_url TEXT NOT NULL,
            started_at TEXT NOT NULL,
            finished_at TEXT,
            total INTEGER NOT NULL,
            ok_count INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS probe_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            run_id INTEGER NOT NULL,
            model TEXT NOT NULL,
            status TEXT NOT NULL,
            latency_ms INTEGER NOT NULL,
            error TEXT NOT NULL,
            FOREIGN KEY(run_id) REFERENCES runs(id)
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS alerts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            ts TEXT NOT NULL,
            model TEXT NOT NULL,
            from_status TEXT NOT NULL,
            to_status TEXT NOT NULL
        );",
    )?;
    Ok(conn)
}

pub(crate) fn init_db() -> rusqlite::Result<()> {
    let _ = open_db()?;
    Ok(())
}

pub(crate) fn save_setting(key: &str, value: &str) {
    if let Ok(conn) = open_db() {
        let _ = conn.execute(
            "INSERT INTO settings (key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=?2",
            rusqlite::params![key, value],
        );
    }
}

pub(crate) fn load_setting(key: &str) -> Option<String> {
    let conn = open_db().ok()?;
    conn.query_row(
        "SELECT value FROM settings WHERE key=?1",
        rusqlite::params![key],
        |r| r.get(0),
    )
    .ok()
}

pub(crate) fn log_alert(model: &str, from: &str, to: &str) {
    if let Ok(conn) = open_db() {
        let ts = chrono_now();
        let _ = conn.execute(
            "INSERT INTO alerts (ts, model, from_status, to_status) VALUES (?1,?2,?3,?4)",
            rusqlite::params![ts, model, from, to],
        );
    }
}

pub(crate) fn save_run(
    provider: &str,
    base_url: &str,
    results: &[ProbeResult],
) -> rusqlite::Result<i64> {
    let conn = open_db()?;
    let now = chrono_now();
    let ok_count = results
        .iter()
        .filter(|r| r.status == ProbeStatus::Ok)
        .count() as i64;
    conn.execute(
        "INSERT INTO runs (provider, base_url, started_at, finished_at, total, ok_count) VALUES (?1,?2,?3,?4,?5,?6)",
        params![provider, base_url, now, now, results.len() as i64, ok_count],
    )?;
    let run_id = conn.last_insert_rowid();
    for r in results {
        conn.execute(
            "INSERT INTO probe_results (run_id, model, status, latency_ms, error) VALUES (?1,?2,?3,?4,?5)",
            params![run_id, r.model, r.status.as_str(), r.latency_ms as i64, r.error],
        )?;
    }
    Ok(run_id)
}

pub(crate) fn load_latest_run(provider: &str) -> rusqlite::Result<Option<(i64, Vec<RunDetail>)>> {
    let conn = open_db()?;
    let mut stmt =
        conn.prepare("SELECT id FROM runs WHERE provider=?1 ORDER BY id DESC LIMIT 1")?;
    let mut rows = stmt.query(params![provider])?;
    if let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let details = load_run_details(id)?;
        return Ok(Some((id, details)));
    }
    Ok(None)
}

pub(crate) fn load_runs() -> rusqlite::Result<Vec<RunRecord>> {
    let conn = open_db()?;
    let mut stmt = conn.prepare(
        "SELECT id, provider, started_at, total, ok_count FROM runs ORDER BY id DESC LIMIT 100",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(RunRecord {
            id: row.get(0)?,
            provider: row.get(1)?,
            started_at: row.get(2)?,
            total: row.get(3)?,
            ok_count: row.get(4)?,
        })
    })?;
    let mut out = vec![];
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub(crate) fn load_run_details(run_id: i64) -> rusqlite::Result<Vec<RunDetail>> {
    let conn = open_db()?;
    let mut stmt = conn.prepare(
        "SELECT model, status, latency_ms, error FROM probe_results WHERE run_id=?1 ORDER BY id",
    )?;
    let rows = stmt.query_map(params![run_id], |row| {
        let status_str: String = row.get(1)?;
        Ok(RunDetail {
            model: row.get(0)?,
            status: ProbeStatus::from_str(&status_str),
            latency_ms: row.get(2)?,
            error: row.get(3)?,
        })
    })?;
    let mut out = vec![];
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub(crate) fn recently_checked(provider: &str, model: &str, hours: u64) -> bool {
    let Ok(conn) = open_db() else {
        return false;
    };
    // find latest run for provider
    let mut stmt = match conn
        .prepare("SELECT id, started_at FROM runs WHERE provider=?1 ORDER BY id DESC LIMIT 1")
    {
        Ok(s) => s,
        Err(_) => return false,
    };
    let row = stmt.query_row(rusqlite::params![provider], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    });
    let Ok((run_id, started_at)) = row else {
        return false;
    };
    let checked_secs: u64 = started_at.parse().unwrap_or(0);
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    if now_secs.saturating_sub(checked_secs) > hours * 3600 {
        return false;
    }
    // check if model present in that run
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM probe_results WHERE run_id=?1 AND model=?2",
            rusqlite::params![run_id, model],
            |r| r.get(0),
        )
        .unwrap_or(0);
    count > 0
}

pub(crate) fn load_alerts() -> rusqlite::Result<Vec<AlertRecord>> {
    let conn = open_db()?;
    let mut stmt = conn.prepare(
        "SELECT ts, model, from_status, to_status FROM alerts ORDER BY id DESC LIMIT 200",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(AlertRecord {
            ts: row.get(0)?,
            model: row.get(1)?,
            from_status: row.get(2)?,
            to_status: row.get(3)?,
        })
    })?;
    let mut out = vec![];
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

pub(crate) fn chrono_now() -> String {
    // simple local timestamp without chrono crate dep (avoid adding)
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    format!("{}", secs)
}
