use eframe::egui;
use rusqlite::{params, Connection};
use serde::Deserialize;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Pt,
    En,
}

impl Lang {
    fn label(&self) -> &'static str {
        match self {
            Lang::Pt => "Português",
            Lang::En => "English",
        }
    }
    fn from_str(s: &str) -> Self {
        match s {
            "en" => Lang::En,
            _ => Lang::Pt,
        }
    }
    fn as_str(&self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
        }
    }
}

fn tr<'a>(lang: Lang, key: &'a str) -> &'a str {
    match (lang, key) {
        (Lang::Pt, "title") => "API Verifier",
        (Lang::En, "title") => "API Verifier",
        (Lang::Pt, "status_ready") => "Selecione um provider para começar.",
        (Lang::En, "status_ready") => "Select a provider to start.",
        (Lang::Pt, "provider") => "Provider",
        (Lang::En, "provider") => "Provider",
        (Lang::Pt, "base_url") => "Base URL",
        (Lang::En, "base_url") => "Base URL",
        (Lang::Pt, "api_key") => "API Key",
        (Lang::En, "api_key") => "API Key",
        (Lang::Pt, "load_models") => "Carregar modelos",
        (Lang::En, "load_models") => "Load models",
        (Lang::Pt, "select_all") => "Selecionar todos",
        (Lang::En, "select_all") => "Select all",
        (Lang::Pt, "validate") => "Validar selecionados",
        (Lang::En, "validate") => "Validate selected",
        (Lang::Pt, "results") => "Resultados",
        (Lang::En, "results") => "Results",
        (Lang::Pt, "filter") => "Filtro",
        (Lang::En, "filter") => "Filter",
        (Lang::Pt, "clear") => "Limpar",
        (Lang::En, "clear") => "Clear",
        (Lang::Pt, "export_csv") => "Exportar CSV",
        (Lang::En, "export_csv") => "Export CSV",
        (Lang::Pt, "export_json") => "Exportar JSON",
        (Lang::En, "export_json") => "Export JSON",
        (Lang::Pt, "history") => "Histórico",
        (Lang::En, "history") => "History",
        (Lang::Pt, "compare") => "Comparar",
        (Lang::En, "compare") => "Compare",
        (Lang::Pt, "settings") => "Configurações",
        (Lang::En, "settings") => "Settings",
        (Lang::Pt, "concurrency") => "Concorrência",
        (Lang::En, "concurrency") => "Concurrency",
        (Lang::Pt, "timeout") => "Timeout (s)",
        (Lang::En, "timeout") => "Timeout (s)",
        (Lang::Pt, "retries") => "Retries",
        (Lang::En, "retries") => "Retries",
        (Lang::Pt, "schedule") => "Agendamento",
        (Lang::En, "schedule") => "Schedule",
        (Lang::Pt, "auto_validate") => "Validar automaticamente",
        (Lang::En, "auto_validate") => "Auto validate",
        (Lang::Pt, "interval") => "Intervalo (min)",
        (Lang::En, "interval") => "Interval (min)",
        (Lang::Pt, "cache") => "Cache",
        (Lang::En, "cache") => "Cache",
        (Lang::Pt, "skip_recent") => "Pular modelos checados recentemente",
        (Lang::En, "skip_recent") => "Skip recently checked models",
        (Lang::Pt, "hours") => "Horas",
        (Lang::En, "hours") => "Hours",
        (Lang::Pt, "dark_theme") => "Tema escuro",
        (Lang::En, "dark_theme") => "Dark theme",
        (Lang::Pt, "language") => "Idioma",
        (Lang::En, "language") => "Language",
        (Lang::Pt, "probe_type") => "Tipo de probe",
        (Lang::En, "probe_type") => "Probe type",
        (Lang::Pt, "forget_key") => "Esquecer chave",
        (Lang::En, "forget_key") => "Forget key",
        (Lang::Pt, "save_key") => "Salvar no SO (keyring)",
        (Lang::En, "save_key") => "Save to OS (keyring)",
        (Lang::Pt, "no_results") => "Nenhum resultado ainda. Configure um provider e valide modelos.",
        (Lang::En, "no_results") => "No results yet. Configure a provider and validate models.",
        _ => key,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProbeType {
    Chat,
    Embeddings,
}

impl ProbeType {
    fn label(&self) -> &'static str {
        match self {
            ProbeType::Chat => "Chat (chat/completions)",
            ProbeType::Embeddings => "Embeddings (/embeddings)",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProviderKind {
    NvidiaNim,
    OpenRouter,
    OpenAi,
    Anthropic,
    Groq,
    Together,
    Fireworks,
    Ollama,
    LmStudio,
    OpenAiCompatible,
}

impl ProviderKind {
    fn label(&self) -> &'static str {
        match self {
            ProviderKind::NvidiaNim => "NVIDIA NIM",
            ProviderKind::OpenRouter => "OpenRouter",
            ProviderKind::OpenAi => "OpenAI",
            ProviderKind::Anthropic => "Anthropic",
            ProviderKind::Groq => "Groq",
            ProviderKind::Together => "Together AI",
            ProviderKind::Fireworks => "Fireworks AI",
            ProviderKind::Ollama => "Ollama (local)",
            ProviderKind::LmStudio => "LM Studio (local)",
            ProviderKind::OpenAiCompatible => "OpenAI-compatível (genérico)",
        }
    }
    fn default_base(&self) -> &'static str {
        match self {
            ProviderKind::NvidiaNim => "https://integrate.api.nvidia.com/v1",
            ProviderKind::OpenRouter => "https://openrouter.ai/api/v1",
            ProviderKind::OpenAi => "https://api.openai.com/v1",
            ProviderKind::Anthropic => "https://api.anthropic.com/v1",
            ProviderKind::Groq => "https://api.groq.com/openai/v1",
            ProviderKind::Together => "https://api.together.xyz/v1",
            ProviderKind::Fireworks => "https://api.fireworks.ai/inference/v1",
            ProviderKind::Ollama => "http://localhost:11434/v1",
            ProviderKind::LmStudio => "http://localhost:1234/v1",
            ProviderKind::OpenAiCompatible => "http://localhost:11434/v1",
        }
    }
    fn is_anthropic(&self) -> bool {
        matches!(self, ProviderKind::Anthropic)
    }
    fn all() -> [ProviderKind; 10] {
        [
            ProviderKind::NvidiaNim,
            ProviderKind::OpenRouter,
            ProviderKind::OpenAi,
            ProviderKind::Anthropic,
            ProviderKind::Groq,
            ProviderKind::Together,
            ProviderKind::Fireworks,
            ProviderKind::Ollama,
            ProviderKind::LmStudio,
            ProviderKind::OpenAiCompatible,
        ]
    }
}

#[derive(Clone)]
struct Provider {
    kind: ProviderKind,
    base_url: String,
    api_key: String,
}

#[derive(Deserialize, Clone, Debug)]
struct ModelEntry {
    id: String,
}

#[derive(Deserialize, Debug)]
struct ModelsResponse {
    data: Vec<ModelEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ProbeStatus {
    Ok,
    Deprecated,
    NoPermission,
    RateLimited,
    ProviderError,
    Inconclusive,
    Pending,
}

impl ProbeStatus {
    fn label(&self) -> &'static str {
        match self {
            ProbeStatus::Ok => "OK",
            ProbeStatus::Deprecated => "Deprecado",
            ProbeStatus::NoPermission => "Sem permissão",
            ProbeStatus::RateLimited => "Rate limit",
            ProbeStatus::ProviderError => "Erro provider",
            ProbeStatus::Inconclusive => "Inconclusivo",
            ProbeStatus::Pending => "Pendente",
        }
    }
    fn color(&self) -> egui::Color32 {
        match self {
            ProbeStatus::Ok => egui::Color32::from_rgb(40, 180, 90),
            ProbeStatus::Deprecated => egui::Color32::from_rgb(200, 60, 60),
            ProbeStatus::NoPermission => egui::Color32::from_rgb(220, 140, 40),
            ProbeStatus::RateLimited => egui::Color32::from_rgb(200, 180, 40),
            ProbeStatus::ProviderError => egui::Color32::from_rgb(180, 80, 180),
            ProbeStatus::Inconclusive => egui::Color32::from_rgb(120, 120, 120),
            ProbeStatus::Pending => egui::Color32::from_rgb(100, 100, 100),
        }
    }
    fn as_str(&self) -> &'static str {
        match self {
            ProbeStatus::Ok => "ok",
            ProbeStatus::Deprecated => "deprecated",
            ProbeStatus::NoPermission => "noperm",
            ProbeStatus::RateLimited => "ratelimit",
            ProbeStatus::ProviderError => "providererr",
            ProbeStatus::Inconclusive => "inconclusive",
            ProbeStatus::Pending => "pending",
        }
    }
    fn from_str(s: &str) -> Self {
        match s {
            "ok" => ProbeStatus::Ok,
            "deprecated" => ProbeStatus::Deprecated,
            "noperm" => ProbeStatus::NoPermission,
            "ratelimit" => ProbeStatus::RateLimited,
            "providererr" => ProbeStatus::ProviderError,
            "inconclusive" => ProbeStatus::Inconclusive,
            _ => ProbeStatus::Pending,
        }
    }
}

#[derive(Clone, Debug)]
struct ProbeResult {
    model: String,
    status: ProbeStatus,
    latency_ms: u128,
    error: String,
}

#[derive(Clone, Debug)]
struct RunRecord {
    id: i64,
    provider: String,
    started_at: String,
    total: i64,
    ok_count: i64,
}

#[derive(Clone, Debug)]
struct AlertRecord {
    ts: String,
    model: String,
    from_status: String,
    to_status: String,
}

#[derive(Clone, Debug)]
struct RunDetail {
    model: String,
    status: ProbeStatus,
    latency_ms: i64,
    error: String,
}

enum Msg {
    Models(Result<Vec<String>, String>),
    Probe(ProbeResult),
    ProbeDone,
}

struct ApiVerifierApp {
    selected_kind: Option<ProviderKind>,
    base_url: String,
    api_key: String,
    models: Vec<String>,
    selected_models: HashSet<String>,
    select_all: bool,
    loading_models: bool,
    probe_results: Vec<ProbeResult>,
    probing: bool,
    status: String,
    rx: Option<Receiver<Msg>>,
    // filter + export
    filter_text: String,
    status_filter: Option<ProbeStatus>,
    // settings
    concurrency: usize,
    timeout_secs: u64,
    retries: usize,
    probe_type: ProbeType,
    // schedule
    schedule_enabled: bool,
    schedule_interval_min: u64,
    last_scheduled: Option<Instant>,
    // cache
    cache_enabled: bool,
    cache_hours: u64,
    // settings dirty
    settings_dirty: bool,
    // keyring
    save_key: bool,
    // theme
    dark_mode: bool,
    lang: Lang,
    // tray
    tray_rx: Option<std::sync::mpsc::Receiver<TrayEvent>>,
    tray_hidden: bool,
    // history
    show_history: bool,
    show_diff: bool,
    show_alerts: bool,
    alerts: Vec<AlertRecord>,
    diff_run_a: Option<i64>,
    diff_run_b: Option<i64>,
    diff_details_a: Vec<RunDetail>,
    diff_details_b: Vec<RunDetail>,
    runs: Vec<RunRecord>,
    selected_run: Option<i64>,
    run_details: Vec<RunDetail>,
}

impl Default for ApiVerifierApp {
    fn default() -> Self {
        let _ = init_db();
        let concurrency: usize = load_setting("concurrency").and_then(|v| v.parse().ok()).unwrap_or(3);
        let timeout_secs: u64 = load_setting("timeout_secs").and_then(|v| v.parse().ok()).unwrap_or(30);
        let retries: usize = load_setting("retries").and_then(|v| v.parse().ok()).unwrap_or(2);
        let schedule_enabled: bool = load_setting("schedule_enabled").map(|v| v == "1").unwrap_or(false);
        let schedule_interval_min: u64 = load_setting("schedule_interval_min").and_then(|v| v.parse().ok()).unwrap_or(30);
        let cache_enabled: bool = load_setting("cache_enabled").map(|v| v == "1").unwrap_or(false);
        let cache_hours: u64 = load_setting("cache_hours").and_then(|v| v.parse().ok()).unwrap_or(24);
        let dark_mode: bool = load_setting("dark_mode").map(|v| v == "1").unwrap_or(true);
        let lang: Lang = Lang::from_str(&load_setting("lang").unwrap_or_else(|| "pt".to_string()));
        Self {
            selected_kind: None,
            base_url: String::new(),
            api_key: String::new(),
            models: vec![],
            selected_models: HashSet::new(),
            select_all: false,
            loading_models: false,
            probe_results: vec![],
            probing: false,
            status: "Selecione um provider para começar.".to_string(),
            rx: None,
            filter_text: String::new(),
            status_filter: None,
            concurrency,
            timeout_secs,
            retries,
            probe_type: ProbeType::Chat,
            schedule_enabled,
            schedule_interval_min,
            last_scheduled: None,
            cache_enabled,
            cache_hours,
            settings_dirty: false,
            save_key: false,
            dark_mode,
            lang,
            tray_rx: None,
            tray_hidden: false,
            show_history: false,
            show_diff: false,
            show_alerts: false,
            alerts: load_alerts().unwrap_or_default(),
            diff_run_a: None,
            diff_run_b: None,
            diff_details_a: vec![],
            diff_details_b: vec![],
            runs: load_runs().unwrap_or_default(),
            selected_run: None,
            run_details: vec![],
        }
    }
}

fn db_path() -> PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(base).join("ApiVerifier");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("data.db")
}

fn open_db() -> rusqlite::Result<Connection> {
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

fn init_db() -> rusqlite::Result<()> {
    let _ = open_db()?;
    Ok(())
}

fn save_setting(key: &str, value: &str) {
    if let Ok(conn) = open_db() {
        let _ = conn.execute("INSERT INTO settings (key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=?2", rusqlite::params![key, value]);
    }
}

fn load_setting(key: &str) -> Option<String> {
    let conn = open_db().ok()?;
    conn.query_row("SELECT value FROM settings WHERE key=?1", rusqlite::params![key], |r| r.get(0)).ok()
}

fn log_alert(model: &str, from: &str, to: &str) {
    if let Ok(conn) = open_db() {
        let ts = chrono_now();
        let _ = conn.execute("INSERT INTO alerts (ts, model, from_status, to_status) VALUES (?1,?2,?3,?4)", rusqlite::params![ts, model, from, to]);
    }
}

fn save_run(provider: &str, base_url: &str, results: &[ProbeResult]) -> rusqlite::Result<i64> {
    let conn = open_db()?;
    let now = chrono_now();
    let ok_count = results.iter().filter(|r| r.status == ProbeStatus::Ok).count() as i64;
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

fn load_latest_run(provider: &str) -> rusqlite::Result<Option<(i64, Vec<RunDetail>)>> {
    let conn = open_db()?;
    let mut stmt = conn.prepare("SELECT id FROM runs WHERE provider=?1 ORDER BY id DESC LIMIT 1")?;
    let mut rows = stmt.query(params![provider])?;
    if let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let details = load_run_details(id)?;
        return Ok(Some((id, details)));
    }
    Ok(None)
}

fn load_runs() -> rusqlite::Result<Vec<RunRecord>> {
    let conn = open_db()?;
    let mut stmt = conn.prepare("SELECT id, provider, started_at, total, ok_count FROM runs ORDER BY id DESC LIMIT 100")?;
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

fn load_run_details(run_id: i64) -> rusqlite::Result<Vec<RunDetail>> {
    let conn = open_db()?;
    let mut stmt = conn.prepare("SELECT model, status, latency_ms, error FROM probe_results WHERE run_id=?1 ORDER BY id")?;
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

fn recently_checked(provider: &str, model: &str, hours: u64) -> bool {
    let Ok(conn) = open_db() else { return false; };
    // find latest run for provider
    let mut stmt = match conn.prepare("SELECT id, started_at FROM runs WHERE provider=?1 ORDER BY id DESC LIMIT 1") {
        Ok(s) => s,
        Err(_) => return false,
    };
    let row = stmt.query_row(rusqlite::params![provider], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
    });
    let Ok((run_id, started_at)) = row else { return false; };
    let checked_secs: u64 = started_at.parse().unwrap_or(0);
    let now_secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    if now_secs.saturating_sub(checked_secs) > hours * 3600 {
        return false;
    }
    // check if model present in that run
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM probe_results WHERE run_id=?1 AND model=?2", rusqlite::params![run_id, model], |r| r.get(0))
        .unwrap_or(0);
    count > 0
}

fn load_alerts() -> rusqlite::Result<Vec<AlertRecord>> {
    let conn = open_db()?;
    let mut stmt = conn.prepare("SELECT ts, model, from_status, to_status FROM alerts ORDER BY id DESC LIMIT 200")?;
    let rows = stmt.query_map([], |row| {
        Ok(AlertRecord {
            ts: row.get(0)?,
            model: row.get(1)?,
            from_status: row.get(2)?,
            to_status: row.get(3)?,
        })
    })?;
    let mut out = vec![];
    for r in rows { out.push(r?); }
    Ok(out)
}

fn chrono_now() -> String {
    // simple local timestamp without chrono crate dep (avoid adding)
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    format!("{}", secs)
}

impl ApiVerifierApp {
    fn provider(&self) -> Option<Provider> {
        self.selected_kind.map(|k| Provider {
            kind: k,
            base_url: self.base_url.trim().to_string(),
            api_key: self.api_key.trim().to_string(),
        })
    }

    fn fetch_models(&mut self) {
        let Some(p) = self.provider() else {
            self.status = "Selecione um provider.".to_string();
            return;
        };
        if self.api_key.trim().is_empty() {
            self.status = "Introduza a API key primeiro.".to_string();
            return;
        }
        if self.loading_models || self.probing {
            return;
        }
        // persist key if requested
        if self.save_key {
            if let Some(k) = self.selected_kind {
                let _ = keyring_set(k.label(), self.api_key.trim());
            }
        }
        self.loading_models = true;
        self.status = "Buscando modelos...".to_string();
        self.models.clear();
        self.selected_models.clear();
        self.probe_results.clear();
        let (tx, rx): (Sender<Msg>, Receiver<Msg>) = channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let res = rt.block_on(async {
                let url = format!("{}/models", p.base_url.trim_end_matches('/'));
                let client = reqwest::Client::new();
                let mut req = client.get(&url);
                if p.kind.is_anthropic() {
                    req = req.header("x-api-key", &p.api_key).header("anthropic-version", "2023-06-01");
                } else {
                    req = req.bearer_auth(&p.api_key);
                }
                let resp = req.send().await.map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}", resp.status()));
                }
                let body: ModelsResponse = resp.json().await.map_err(|e| e.to_string())?;
                Ok(body.data.into_iter().map(|m| m.id).collect::<Vec<_>>())
            });
            let _ = tx.send(Msg::Models(res));
        });
    }

    fn run_probes(&mut self) {
        let Some(p) = self.provider() else {
            self.status = "Selecione um provider.".to_string();
            return;
        };
        let to_probe: Vec<String> = self.models.iter().filter(|m| self.selected_models.contains(*m)).cloned().collect();
        if to_probe.is_empty() {
            self.status = "Selecione ao menos um modelo.".to_string();
            return;
        }
        if self.loading_models || self.probing {
            return;
        }
        self.probing = true;
        self.probe_results = to_probe
            .iter()
            .map(|m| ProbeResult {
                model: m.clone(),
                status: ProbeStatus::Pending,
                latency_ms: 0,
                error: String::new(),
            })
            .collect();
        self.status = format!("Probing {} modelos...", to_probe.len());
        let (tx, rx): (Sender<Msg>, Receiver<Msg>) = channel();
        self.rx = Some(rx);
        let kind_label = p.kind.label().to_string();
        let base_url = p.base_url.clone();
        let concurrency = self.concurrency.max(1).min(10);
        let timeout_secs = self.timeout_secs.max(5).min(120);
        let retries = self.retries;
        let probe_type = self.probe_type;
        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                use tokio::sync::Semaphore;
                use std::sync::Arc;
                let sem = Arc::new(Semaphore::new(concurrency));
                let client = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(timeout_secs))
                    .build()
                    .unwrap();
                let mut handles = vec![];
                for model in to_probe.clone() {
                    let p = p.clone();
                    let client = client.clone();
                    let sem = sem.clone();
                    let tx = tx.clone();
                    handles.push(tokio::spawn(async move {
                        let _permit = sem.acquire().await.unwrap();
                        let start = Instant::now();
                        let (status, err) = probe_one(&client, &p, &model, retries, probe_type).await;
                        let latency = start.elapsed().as_millis();
                        let _ = tx.send(Msg::Probe(ProbeResult {
                            model,
                            status,
                            latency_ms: latency,
                            error: err,
                        }));
                    }));
                }
                for h in handles {
                    let _ = h.await;
                }
                let _ = tx.send(Msg::ProbeDone);
            });
            // save run after done - done in UI on ProbeDone with results
            let _ = (kind_label, base_url);
        });
    }
}

async fn probe_one(
    client: &reqwest::Client,
    p: &Provider,
    model: &str,
    retries: usize,
    probe_type: ProbeType,
) -> (ProbeStatus, String) {
    let mut last = (ProbeStatus::Inconclusive, "no attempt".to_string());
    for attempt in 0..=retries {
        if attempt > 0 {
            let delay = std::time::Duration::from_secs(1 << (attempt - 1).min(3));
            tokio::time::sleep(delay).await;
        }
        let res = match probe_type {
            ProbeType::Embeddings => {
                let url = format!("{}/embeddings", p.base_url.trim_end_matches('/'));
                let body = serde_json::json!({
                    "model": model,
                    "input": "hi"
                });
                let mut req = client.post(&url).header("content-type", "application/json").json(&body);
                if p.kind.is_anthropic() {
                    req = req.header("x-api-key", &p.api_key).header("anthropic-version", "2023-06-01");
                } else {
                    req = req.bearer_auth(&p.api_key);
                }
                let resp = req.send().await;
                match resp {
                    Err(e) => {
                        if e.is_timeout() { (ProbeStatus::Inconclusive, "timeout".to_string()) }
                        else { (ProbeStatus::Inconclusive, e.to_string()) }
                    }
                    Ok(r) => {
                        let status = r.status();
                        let code = status.as_u16();
                        let body_text = r.text().await.unwrap_or_default();
                        if status.is_success() {
                            if body_text.contains("embedding") || body_text.contains("data") {
                                (ProbeStatus::Ok, String::new())
                            } else {
                                (ProbeStatus::Inconclusive, "resposta vazia".to_string())
                            }
                        } else {
                            let msg = extract_error(&body_text);
                            match code {
                                401 | 403 => (ProbeStatus::NoPermission, msg),
                                404 | 410 => (ProbeStatus::Deprecated, msg),
                                429 => (ProbeStatus::RateLimited, msg),
                                500..=599 => (ProbeStatus::ProviderError, msg),
                                _ => (ProbeStatus::ProviderError, format!("HTTP {code}: {msg}")),
                            }
                        }
                    }
                }
            }
            ProbeType::Chat => {
                if p.kind.is_anthropic() {
                    let url = format!("{}/messages", p.base_url.trim_end_matches('/'));
                    let body = serde_json::json!({
                        "model": model,
                        "max_tokens": 1,
                        "messages": [{"role": "user", "content": "hi"}]
                    });
                    let resp = client
                        .post(&url)
                        .header("x-api-key", &p.api_key)
                        .header("anthropic-version", "2023-06-01")
                        .header("content-type", "application/json")
                        .json(&body)
                        .send()
                        .await;
                    classify(resp).await
                } else {
                    let url = format!("{}/chat/completions", p.base_url.trim_end_matches('/'));
                    let body = serde_json::json!({
                        "model": model,
                        "messages": [{"role": "user", "content": "hi"}],
                        "max_tokens": 1
                    });
                    let resp = client
                        .post(&url)
                        .bearer_auth(&p.api_key)
                        .header("content-type", "application/json")
                        .json(&body)
                        .send()
                        .await;
                    classify(resp).await
                }
            }
        };
        last = res.clone();
        // retry only on rate limit or timeout (inconclusive)
        match res.0 {
            ProbeStatus::RateLimited | ProbeStatus::Inconclusive => {
                if attempt < retries {
                    continue;
                }
            }
            _ => return res,
        }
    }
    last
}

async fn classify(resp: Result<reqwest::Response, reqwest::Error>) -> (ProbeStatus, String) {
    match resp {
        Err(e) => {
            if e.is_timeout() {
                (ProbeStatus::Inconclusive, "timeout".to_string())
            } else {
                (ProbeStatus::Inconclusive, e.to_string())
            }
        }
        Ok(r) => {
            let status = r.status();
            let code = status.as_u16();
            let body_text = r.text().await.unwrap_or_default();
            if status.is_success() {
                // validate: 200 with choices/message counts as OK.
                // Models (e.g. reasoning) may return empty/null content or use
                // reasoning/reasoning_content fields, so we don't require
                // non-empty content — only that the response is well-formed.
                let well_formed = if body_text.contains("\"choices\"") {
                    serde_json::from_str::<serde_json::Value>(&body_text)
                        .ok()
                        .and_then(|v| {
                            let choices = v.get("choices")?.as_array()?;
                            let first = choices.first()?;
                            Some(first.get("message").is_some())
                        })
                        .unwrap_or(false)
                } else if body_text.contains("\"content\"") {
                    serde_json::from_str::<serde_json::Value>(&body_text)
                        .ok()
                        .and_then(|v| {
                            Some(v.get("content")?.as_array().is_some())
                        })
                        .unwrap_or(false)
                } else {
                    // fallback: any 200 with a body
                    !body_text.trim().is_empty()
                };
                if well_formed {
                    (ProbeStatus::Ok, String::new())
                } else {
                    (ProbeStatus::Inconclusive, "resposta vazia".to_string())
                }
            } else {
                let msg = extract_error(&body_text);
                match code {
                    401 | 403 => (ProbeStatus::NoPermission, msg),
                    404 | 410 => (ProbeStatus::Deprecated, msg),
                    429 => (ProbeStatus::RateLimited, msg),
                    500..=599 => (ProbeStatus::ProviderError, msg),
                    _ => (ProbeStatus::ProviderError, format!("HTTP {code}: {msg}")),
                }
            }
        }
    }
}

fn extract_openai_content(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let choices = v.get("choices")?.as_array()?;
    let first = choices.first()?;
    let msg = first.get("message")?;
    let content = msg.get("content")?;
    if let Some(s) = content.as_str() {
        return Some(s.to_string());
    }
    // content may be array of parts
    if let Some(arr) = content.as_array() {
        let mut out = String::new();
        for part in arr {
            if let Some(t) = part.get("text").and_then(|x| x.as_str()) {
                out.push_str(t);
            }
        }
        return Some(out);
    }
    None
}

fn extract_anthropic_content(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let content = v.get("content")?.as_array()?;
    let mut out = String::new();
    for part in content {
        if let Some(t) = part.get("text").and_then(|x| x.as_str()) {
            out.push_str(t);
        }
    }
    Some(out)
}

fn extract_error(body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(m) = v.get("error").and_then(|e| e.get("message")).and_then(|x| x.as_str()) {
            return m.to_string();
        }
        if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
            return m.to_string();
        }
    }
    body.chars().take(120).collect()
}

impl eframe::App for ApiVerifierApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // scheduled run check
        if self.schedule_enabled && !self.probing && !self.loading_models && !self.models.is_empty() && !self.selected_models.is_empty() {
            let interval = std::time::Duration::from_secs(self.schedule_interval_min.max(1) * 60);
            let should_run = match self.last_scheduled {
                None => true,
                Some(t) => t.elapsed() >= interval,
            };
            if should_run {
                self.last_scheduled = Some(Instant::now());
                self.run_probes();
            }
        }

        // process tray events
        if let Some(rx) = &self.tray_rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    TrayEvent::Show => {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
                        self.tray_hidden = false;
                    }
                    TrayEvent::Quit => {
                        std::process::exit(0);
                    }
                }
            }
        }

        // apply theme
        if self.dark_mode {
            ui.ctx().set_visuals(egui::Visuals::dark());
        } else {
            ui.ctx().set_visuals(egui::Visuals::light());
        }

        // poll channel
        let mut pending = Vec::new();
        if let Some(rx) = self.rx.as_mut() {
            while let Ok(m) = rx.try_recv() {
                pending.push(m);
            }
        }
        for msg in pending {
            match msg {
                Msg::Models(Ok(list)) => {
                    self.models = list;
                    self.selected_models.clear();
                    self.select_all = false;
                    self.status = format!("{} modelos encontrados. Selecione quais testar.", self.models.len());
                    self.loading_models = false;
                }
                Msg::Models(Err(e)) => {
                    self.status = format!("Erro: {e}");
                    self.loading_models = false;
                }
                Msg::Probe(r) => {
                    if let Some(slot) = self.probe_results.iter_mut().find(|x| x.model == r.model) {
                        *slot = r;
                    }
                }
                Msg::ProbeDone => {
                    self.probing = false;
                    self.rx = None;
                    let ok = self.probe_results.iter().filter(|r| r.status == ProbeStatus::Ok).count();
                    let empty = self.probe_results.iter().filter(|r| r.status == ProbeStatus::Inconclusive && r.error == "resposta vazia").count();
                    if empty > 0 {
                        self.status = format!("Probe concluído: {}/{} OK. ⚠ {} responderam vazio.", ok, self.probe_results.len(), empty);
                    } else {
                        self.status = format!("Probe concluído: {}/{} OK.", ok, self.probe_results.len());
                    }
                    if let Some(k) = self.selected_kind {
                        let prev = load_latest_run(k.label()).ok().flatten();
                        let _ = save_run(k.label(), &self.base_url, &self.probe_results);
                        self.runs = load_runs().unwrap_or_default();
                        if let Some((_prev_id, prev_details)) = prev {
                            let mut changes: Vec<String> = vec![];
                            for r in &self.probe_results {
                                if let Some(p) = prev_details.iter().find(|d| d.model == r.model) {
                                    if p.status != r.status {
                                        changes.push(format!("{}: {} → {}", r.model, p.status.label(), r.status.label()));
                                        log_alert(&r.model, p.status.label(), r.status.label());
                                    }
                                } else {
                                    changes.push(format!("{}: novo ({})", r.model, r.status.label()));
                                }
                            }
                            if !changes.is_empty() {
                                let body = changes.join("\n");
                                let _ = notify_rust::Notification::new()
                                    .summary("API Verifier — mudanças de status")
                                    .body(&body)
                                    .show();
                            }
                        }
                    }
                }
            }
        }

        // Top bar
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("API Verifier");
                ui.separator();
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.checkbox(&mut self.dark_mode, tr(self.lang, "dark_theme")).changed() { self.settings_dirty = true; }
                    ui.horizontal(|ui| {
                        ui.label(tr(self.lang, "language"));
                        egui::ComboBox::from_id_salt("lang")
                            .selected_text(self.lang.label())
                            .show_ui(ui, |ui| {
                                for l in [Lang::Pt, Lang::En] {
                                    if ui.selectable_value(&mut self.lang, l, l.label()).changed() {
                                        self.settings_dirty = true;
                                    }
                                }
                            });
                    });
                    if ui.button(tr(self.lang, "compare")).clicked() {
                        self.show_diff = !self.show_diff;
                        self.runs = load_runs().unwrap_or_default();
                    }
                    if ui.button("Alertas").clicked() {
                        self.show_alerts = !self.show_alerts;
                        self.alerts = load_alerts().unwrap_or_default();
                    }
                    if ui.button(tr(self.lang, "history")).clicked() {
                        self.show_history = !self.show_history;
                        self.runs = load_runs().unwrap_or_default();
                    }
                });
            });
            ui.add_space(4.0);
        });

        // Left panel: configuração
        egui::Panel::left("config_panel")
            .resizable(true)
            .default_size(360.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("config_scroll").show(ui, |ui| {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("1. Provider").strong());
                    ui.separator();
                    egui::ComboBox::from_id_salt("provider_kind")
                        .selected_text(self.selected_kind.map(|k| k.label()).unwrap_or("— escolha —"))
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for k in ProviderKind::all() {
                                if ui
                                    .selectable_value(&mut self.selected_kind, Some(k), k.label())
                                    .changed()
                                {
                                    self.base_url = k.default_base().to_string();
                                    self.models.clear();
                                    self.selected_models.clear();
                                    self.probe_results.clear();
                                    // try load key from keyring
                                    if let Some(saved) = keyring_get(k.label()) {
                                        self.api_key = saved;
                                        self.save_key = true;
                                    } else {
                                        self.api_key.clear();
                                        self.save_key = false;
                                    }
                                }
                            }
                        });

                    if self.selected_kind.is_some() {
                        ui.add_space(6.0);
                        ui.label("Base URL");
                        ui.text_edit_singleline(&mut self.base_url);
                        ui.add_space(6.0);
                        ui.label("API Key");
                        ui.add(egui::TextEdit::singleline(&mut self.api_key).password(true));
                        ui.add_space(4.0);
                        ui.label("Tipo de probe");
                        egui::ComboBox::from_id_salt("probe_type")
                            .selected_text(self.probe_type.label())
                            .show_ui(ui, |ui| {
                                for pt in [ProbeType::Chat, ProbeType::Embeddings] {
                                    ui.selectable_value(&mut self.probe_type, pt, pt.label());
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.save_key, tr(self.lang, "save_key"));
                            if ui.button(tr(self.lang, "forget_key")).clicked() {
                                if let Some(k) = self.selected_kind {
                                    keyring_delete(k.label());
                                }
                                self.api_key.clear();
                                self.save_key = false;
                                self.status = "Chave removida do SO.".to_string();
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(!self.loading_models && !self.probing && !self.api_key.trim().is_empty(), egui::Button::new(tr(self.lang, "load_models")))
                                .clicked()
                            {
                                self.fetch_models();
                            }
                            if self.loading_models {
                                ui.spinner();
                            }
                        });
                    }

                    if !self.models.is_empty() {
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new("2. Modelos").strong());
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut self.select_all, tr(self.lang, "select_all")).changed() {
                                if self.select_all {
                                    self.selected_models = self.models.iter().cloned().collect();
                                    if self.cache_enabled {
                                        if let Some(k) = self.selected_kind {
                                            self.selected_models.retain(|m| !recently_checked(k.label(), m, self.cache_hours));
                                        }
                                    }
                                } else {
                                    self.selected_models.clear();
                                }
                            }
                            ui.label(format!("{}/{}", self.selected_models.len(), self.models.len()));
                        });
                        egui::ScrollArea::vertical().id_salt("models_scroll").max_height(220.0).show(ui, |ui| {
                            for m in &self.models {
                                let mut checked = self.selected_models.contains(m);
                                let recent = self.cache_enabled && self.selected_kind.map(|k| recently_checked(k.label(), m, self.cache_hours)).unwrap_or(false);
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut checked, m).changed() {
                                        if checked {
                                            self.selected_models.insert(m.clone());
                                        } else {
                                            self.selected_models.remove(m);
                                        }
                                    }
                                    if recent {
                                        ui.colored_label(egui::Color32::from_rgb(100, 180, 220), "✓ recente");
                                    }
                                });
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(!self.probing && !self.selected_models.is_empty(), egui::Button::new(tr(self.lang, "validate")))
                                .clicked()
                            {
                                self.run_probes();
                            }
                            if self.probing {
                                ui.spinner();
                            }
                        });
                    }

                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(tr(self.lang, "settings")).strong());
                    ui.separator();
                    if ui.add(egui::Slider::new(&mut self.concurrency, 1..=10)).changed() { self.settings_dirty = true; }
                    ui.label("Concorrência");
                    if ui.add(egui::Slider::new(&mut self.timeout_secs, 5..=120)).changed() { self.settings_dirty = true; }
                    ui.label("Timeout (s)");
                    if ui.add(egui::Slider::new(&mut self.retries, 0..=5)).changed() { self.settings_dirty = true; }
                    ui.label("Retries");
                    ui.separator();
                    ui.label(egui::RichText::new("Agendamento").strong());
                    if ui.checkbox(&mut self.schedule_enabled, "Validar automaticamente").changed() { self.settings_dirty = true; }
                    if self.schedule_enabled {
                        if ui.add(egui::Slider::new(&mut self.schedule_interval_min, 1..=240)).changed() { self.settings_dirty = true; }
                        ui.label("Intervalo (min)");
                        if let Some(t) = self.last_scheduled {
                            ui.label(format!("Última run: há {}s", t.elapsed().as_secs()));
                        }
                    }
                    ui.separator();
                    ui.label(egui::RichText::new("Cache").strong());
                    if ui.checkbox(&mut self.cache_enabled, "Pular modelos checados recentemente").changed() { self.settings_dirty = true; }
                    if self.cache_enabled {
                        if ui.add(egui::Slider::new(&mut self.cache_hours, 1..=168)).changed() { self.settings_dirty = true; }
                        ui.label("Horas");
                    }

                    // Aviso de falsos negativos
                    let rl = self.probe_results.iter().filter(|r| r.status == ProbeStatus::RateLimited).count();
                    if rl > 0 {
                        ui.add_space(6.0);
                        ui.colored_label(egui::Color32::from_rgb(200, 180, 40), format!("⚠ {} em rate limit — não são necessariamente mortos.", rl));
                    }
                    ui.add_space(8.0);
                });
            });

        // Central panel: resultados
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(tr(self.lang, "results")).strong().size(16.0));
            ui.separator();
            if self.probe_results.is_empty() {
                ui.add_space(20.0);
                ui.label(egui::RichText::new(tr(self.lang, "no_results")).italics().color(egui::Color32::GRAY));
            } else {
                ui.horizontal(|ui| {
                    ui.label(format!("{}:", tr(self.lang, "filter")));
                    ui.text_edit_singleline(&mut self.filter_text);
                    if ui.button(tr(self.lang, "clear")).clicked() {
                        self.filter_text.clear();
                    }
                    ui.label("Status:");
                    egui::ComboBox::from_id_salt("status_filter")
                        .selected_text(self.status_filter.map(|s| s.label()).unwrap_or("Todos"))
                        .show_ui(ui, |ui| {
                            if ui.selectable_value(&mut self.status_filter, None, "Todos").clicked() {}
                            for s in [ProbeStatus::Ok, ProbeStatus::RateLimited, ProbeStatus::Deprecated, ProbeStatus::NoPermission, ProbeStatus::Inconclusive, ProbeStatus::ProviderError] {
                                ui.selectable_value(&mut self.status_filter, Some(s), s.label());
                            }
                        });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(tr(self.lang, "export_json")).clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("results.json")
                                .add_filter("JSON", &["json"])
                                .save_file()
                            {
                                let mut arr = String::from("[\n");
                                for (i, r) in self.probe_results.iter().enumerate() {
                                    arr.push_str(&format!(
                                        "  {{\"model\":\"{}\",\"status\":\"{}\",\"latency_ms\":{},\"error\":\"{}\"}}",
                                        json_escape(&r.model),
                                        r.status.label(),
                                        r.latency_ms,
                                        json_escape(&r.error)
                                    ));
                                    if i + 1 < self.probe_results.len() {
                                        arr.push(',');
                                    }
                                    arr.push('\n');
                                }
                                arr.push(']');
                                match std::fs::write(&path, arr) {
                                    Ok(_) => self.status = format!("Exportado: {}", path.display()),
                                    Err(e) => self.status = format!("Erro ao exportar: {e}"),
                                }
                            }
                        }
                        if ui.button(tr(self.lang, "export_csv")).clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name("results.csv")
                                .add_filter("CSV", &["csv"])
                                .save_file()
                            {
                                let mut w = String::from("model,status,latency_ms,error\n");
                                for r in &self.probe_results {
                                    w.push_str(&format!("{},{},{},{}\n", csv_escape(&r.model), r.status.label(), r.latency_ms, csv_escape(&r.error)));
                                }
                                match std::fs::write(&path, w) {
                                    Ok(_) => self.status = format!("Exportado: {}", path.display()),
                                    Err(e) => self.status = format!("Erro ao exportar: {e}"),
                                }
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                let filter = self.filter_text.to_lowercase();
                let status_filter = self.status_filter;
                let filtered: Vec<&ProbeResult> = self
                    .probe_results
                    .iter()
                    .filter(|r| (filter.is_empty() || r.model.to_lowercase().contains(&filter) || r.status.label().to_lowercase().contains(&filter))
                        && status_filter.map(|s| r.status == s).unwrap_or(true))
                    .collect();
                egui::ScrollArea::vertical().id_salt("results_scroll").show(ui, |ui| {
                    egui::Grid::new("results_grid")
                        .num_columns(4)
                        .striped(true)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Modelo").strong());
                            ui.label(egui::RichText::new("Status").strong());
                            ui.label(egui::RichText::new("Latência (ms)").strong());
                            ui.label(egui::RichText::new("Erro").strong());
                            ui.end_row();
                            for r in &filtered {
                                ui.label(&r.model);
                                ui.colored_label(r.status.color(), r.status.label());
                                ui.label(r.latency_ms.to_string());
                                ui.label(&r.error);
                                ui.end_row();
                            }
                        });
                });
            }
            ui.add_space(8.0);
        });

        // persist settings if dirty
        if self.settings_dirty {
            save_setting("concurrency", &self.concurrency.to_string());
            save_setting("timeout_secs", &self.timeout_secs.to_string());
            save_setting("retries", &self.retries.to_string());
            save_setting("schedule_enabled", if self.schedule_enabled { "1" } else { "0" });
            save_setting("schedule_interval_min", &self.schedule_interval_min.to_string());
            save_setting("cache_enabled", if self.cache_enabled { "1" } else { "0" });
            save_setting("cache_hours", &self.cache_hours.to_string());
            save_setting("dark_mode", if self.dark_mode { "1" } else { "0" });
            save_setting("lang", self.lang.as_str());
            self.settings_dirty = false;
        }

        if self.show_diff {
            egui::Window::new("Comparar runs")
                .open(&mut self.show_diff)
                .default_size([800.0, 450.0])
                .show(ui.ctx(), |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Run A:");
                        egui::ComboBox::from_id_salt("diff_a")
                            .selected_text(self.diff_run_a.map(|id| format!("#{}", id)).unwrap_or("—".to_string()))
                            .show_ui(ui, |ui| {
                                for r in &self.runs {
                                    if ui.selectable_value(&mut self.diff_run_a, Some(r.id), format!("#{} {} {}", r.id, r.provider, r.started_at)).changed() {
                                        self.diff_details_a = load_run_details(r.id).unwrap_or_default();
                                    }
                                }
                            });
                        ui.label("Run B:");
                        egui::ComboBox::from_id_salt("diff_b")
                            .selected_text(self.diff_run_b.map(|id| format!("#{}", id)).unwrap_or("—".to_string()))
                            .show_ui(ui, |ui| {
                                for r in &self.runs {
                                    if ui.selectable_value(&mut self.diff_run_b, Some(r.id), format!("#{} {} {}", r.id, r.provider, r.started_at)).changed() {
                                        self.diff_details_b = load_run_details(r.id).unwrap_or_default();
                                    }
                                }
                            });
                    });
                    if !self.diff_details_a.is_empty() && !self.diff_details_b.is_empty() {
                        ui.separator();
                        egui::ScrollArea::vertical().id_salt("diff_scroll").show(ui, |ui| {
                            egui::Grid::new("diff_grid")
                                .num_columns(5)
                                .striped(true)
                                .spacing([12.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new("Modelo").strong());
                                    ui.label(egui::RichText::new("Status A").strong());
                                    ui.label(egui::RichText::new("Status B").strong());
                                    ui.label(egui::RichText::new("Lat A").strong());
                                    ui.label(egui::RichText::new("Lat B").strong());
                                    ui.end_row();
                                    // union of models
                                    let mut models: Vec<String> = self.diff_details_a.iter().map(|d| d.model.clone()).collect();
                                    for d in &self.diff_details_b {
                                        if !models.contains(&d.model) {
                                            models.push(d.model.clone());
                                        }
                                    }
                                    for m in &models {
                                        let a = self.diff_details_a.iter().find(|d| d.model == *m);
                                        let b = self.diff_details_b.iter().find(|d| d.model == *m);
                                        ui.label(m);
                                        if let Some(x) = a {
                                            ui.colored_label(x.status.color(), x.status.label());
                                        } else {
                                            ui.label("—");
                                        }
                                        if let Some(x) = b {
                                            let color = if a.map(|y| y.status != x.status).unwrap_or(true) {
                                                egui::Color32::from_rgb(220, 180, 40)
                                            } else {
                                                x.status.color()
                                            };
                                            ui.colored_label(color, x.status.label());
                                        } else {
                                            ui.label("—");
                                        }
                                        ui.label(a.map(|x| x.latency_ms.to_string()).unwrap_or_else(|| "—".to_string()));
                                        ui.label(b.map(|x| x.latency_ms.to_string()).unwrap_or_else(|| "—".to_string()));
                                        ui.end_row();
                                    }
                                });
                        });
                    } else {
                        ui.label("Selecione dois runs para comparar.");
                    }
                });
        }

        if self.show_alerts {
            egui::Window::new("Alertas")
                .open(&mut self.show_alerts)
                .default_size([600.0, 350.0])
                .show(ui.ctx(), |ui| {
                    ui.label("Mudanças de status registradas:");
                    egui::ScrollArea::vertical().id_salt("alerts_scroll").show(ui, |ui| {
                        egui::Grid::new("alerts_grid")
                            .num_columns(4)
                            .striped(true)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Quando").strong());
                                ui.label(egui::RichText::new("Modelo").strong());
                                ui.label(egui::RichText::new("De").strong());
                                ui.label(egui::RichText::new("Para").strong());
                                ui.end_row();
                                for a in &self.alerts {
                                    ui.label(&a.ts);
                                    ui.label(&a.model);
                                    ui.label(&a.from_status);
                                    ui.label(&a.to_status);
                                    ui.end_row();
                                }
                            });
                    });
                    if self.alerts.is_empty() {
                        ui.label("Nenhum alerta registrado.");
                    }
                });
        }

        if self.show_history {
            egui::Window::new("Histórico de runs")
                .open(&mut self.show_history)
                .default_size([700.0, 400.0])
                .show(ui, |ui| {
                    ui.label("Runs anteriores (clique para ver detalhes):");
                    egui::ScrollArea::vertical().id_salt("hist_runs_scroll").max_height(180.0).show(ui, |ui| {
                        for r in &self.runs.clone() {
                            if ui
                                .selectable_label(self.selected_run == Some(r.id), format!("#{} {} — {}/{} OK — {}", r.id, r.provider, r.ok_count, r.total, r.started_at))
                                .clicked()
                            {
                                self.selected_run = Some(r.id);
                                self.run_details = load_run_details(r.id).unwrap_or_default();
                            }
                        }
                    });
                    if !self.run_details.is_empty() {
                        ui.separator();
                        ui.label("Detalhes do run selecionado:");
                        egui::ScrollArea::vertical().id_salt("hist_details_scroll").max_height(200.0).show(ui, |ui| {
                            egui::Grid::new("hist_grid")
                                .num_columns(4)
                                .striped(true)
                                .spacing([12.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new("Modelo").strong());
                                    ui.label(egui::RichText::new("Status").strong());
                                    ui.label(egui::RichText::new("Latência (ms)").strong());
                                    ui.label(egui::RichText::new("Erro").strong());
                                    ui.end_row();
                                    for d in &self.run_details {
                                        ui.label(&d.model);
                                        ui.colored_label(d.status.color(), d.status.label());
                                        ui.label(d.latency_ms.to_string());
                                        ui.label(&d.error);
                                        ui.end_row();
                                    }
                                });
                        });
                    }
                });
        }
    }
}

fn keyring_get(provider_label: &str) -> Option<String> {
    let entry = keyring::Entry::new("ApiVerifier", provider_label).ok()?;
    entry.get_password().ok()
}

fn keyring_set(provider_label: &str, key: &str) -> bool {
    if let Ok(entry) = keyring::Entry::new("ApiVerifier", provider_label) {
        entry.set_password(key).is_ok()
    } else {
        false
    }
}

fn keyring_delete(provider_label: &str) -> bool {
    if let Ok(entry) = keyring::Entry::new("ApiVerifier", provider_label) {
        entry.delete_credential().is_ok()
    } else {
        false
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r")
}

#[derive(Clone, Copy)]
enum TrayEvent {
    Show,
    Quit,
}

fn main() -> eframe::Result<()> {
    let (tx, rx) = std::sync::mpsc::channel::<TrayEvent>();
    // create tray icon in a separate thread
    std::thread::spawn(move || {
        use tray_icon::menu::{Menu, MenuItem, MenuEvent};
        use tray_icon::TrayIconBuilder;
        let menu = Menu::new();
        let show_item = MenuItem::new("Mostrar", true, None);
        let quit_item = MenuItem::new("Sair", true, None);
        let show_id = show_item.id().clone();
        let quit_id = quit_item.id().clone();
        let _ = menu.append(&show_item);
        let _ = menu.append(&quit_item);
        // icon do tray: carregado de image.png (fonte) — o .ico é para o .exe
                let icon_png = eframe::icon_data::from_png_bytes(include_bytes!("../image.png"))
                    .expect("falha ao carregar image.png");
                let tray_icon = tray_icon::Icon::from_rgba(
                    icon_png.rgba.clone(),
                    icon_png.width,
                    icon_png.height,
                )
                .expect("falha ao criar o icon do tray");
                let _tray = TrayIconBuilder::new()
                    .with_icon(tray_icon)
                    .with_menu(Box::new(menu))
                    .with_tooltip("API Verifier")
                    .build();
        let rx_menu = MenuEvent::receiver();
        loop {
            if let Ok(ev) = rx_menu.try_recv() {
                if ev.id == show_id { let _ = tx.send(TrayEvent::Show); }
                if ev.id == quit_id { let _ = tx.send(TrayEvent::Quit); break; }
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    });

    // icon da janela (barra de titulo/taskbar da app): image.png
        let icon = eframe::icon_data::from_png_bytes(include_bytes!("../image.png"))
            .expect("falha ao carregar image.png");
        let viewport = egui::ViewportBuilder::default().with_icon(icon);
        let options = eframe::NativeOptions {
            viewport: Some(viewport),
            ..Default::default()
        };
        eframe::run_native(
        "API Verifier",
        options,
        Box::new(move |_cc| {
            let mut app = ApiVerifierApp::default();
            app.tray_rx = Some(rx);
            Ok(Box::new(app))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_error_openai() {
        let body = r#"{"error":{"message":"model not found"}}"#;
        assert_eq!(extract_error(body), "model not found");
    }

    #[test]
    fn extract_error_anthropic() {
        let body = r#"{"message":"invalid x-api-key"}"#;
        assert_eq!(extract_error(body), "invalid x-api-key");
    }

    #[test]
    fn extract_error_fallback() {
        let body = "some raw error";
        assert_eq!(extract_error(body), "some raw error");
    }

    #[test]
    fn extract_openai_content_nonempty() {
        let body = r#"{"choices":[{"message":{"content":"hi there"}}]}"#;
        assert_eq!(extract_openai_content(body), Some("hi there".to_string()));
    }

    #[test]
    fn extract_openai_content_empty() {
        let body = r#"{"choices":[{"message":{"content":""}}]}"#;
        assert_eq!(extract_openai_content(body), Some("".to_string()));
    }

    #[test]
    fn extract_anthropic_content_nonempty() {
        let body = r#"{"content":[{"type":"text","text":"hello"}]}"#;
        assert_eq!(extract_anthropic_content(body), Some("hello".to_string()));
    }

    #[test]
    fn probe_status_roundtrip() {
        assert_eq!(ProbeStatus::from_str(ProbeStatus::Ok.as_str()), ProbeStatus::Ok);
        assert_eq!(ProbeStatus::from_str(ProbeStatus::RateLimited.as_str()), ProbeStatus::RateLimited);
    }

    #[tokio::test]
    async fn probe_chat_ok() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "choices": [{"message": {"content": "hi"}}]
            })))
            .mount(&server)
            .await;
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: server.uri(),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::new();
        let (status, _) = probe_one(&client, &p, "m", 0, ProbeType::Chat).await;
        assert_eq!(status, ProbeStatus::Ok);
    }

    #[tokio::test]
    async fn probe_chat_404() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({"error":{"message":"not found"}})))
            .mount(&server)
            .await;
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: server.uri(),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::new();
        let (status, _) = probe_one(&client, &p, "m", 0, ProbeType::Chat).await;
        assert_eq!(status, ProbeStatus::Deprecated);
    }
}
