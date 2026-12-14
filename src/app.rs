use crate::core::models::fetch_models_list;
use crate::core::probe::probe_one;
use crate::core::provider::{ProbeResult, ProbeStatus, ProbeType, Provider, ProviderKind};
use crate::core::i18n::Lang;
use crate::notify;
use crate::store::db::*;
use crate::store::secrets::{keyring_get, keyring_delete, keyring_set};
use crate::tray::TrayEvent;
use crate::ui;
use eframe::egui;
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Instant;

pub(crate) enum Msg {
    Models(Result<Vec<String>, String>),
    Probe(ProbeResult),
    ProbeDone,
}

pub(crate) struct ApiVerifierApp {
    pub(crate) selected_kind: Option<ProviderKind>,
    pub(crate) base_url: String,
    pub(crate) api_key: String,
    pub(crate) models: Vec<String>,
    pub(crate) selected_models: HashSet<String>,
    pub(crate) select_all: bool,
    pub(crate) loading_models: bool,
    pub(crate) probe_results: Vec<ProbeResult>,
    pub(crate) probing: bool,
    pub(crate) status: String,
    pub(crate) rx: Option<Receiver<Msg>>,
    // filter + export
    pub(crate) filter_text: String,
    pub(crate) status_filter: Option<ProbeStatus>,
    // settings
    pub(crate) concurrency: usize,
    pub(crate) timeout_secs: u64,
    pub(crate) retries: usize,
    pub(crate) probe_type: ProbeType,
    // schedule
    pub(crate) schedule_enabled: bool,
    pub(crate) schedule_interval_min: u64,
    pub(crate) last_scheduled: Option<Instant>,
    // cache
    pub(crate) cache_enabled: bool,
    pub(crate) cache_hours: u64,
    // settings dirty
    pub(crate) settings_dirty: bool,
    // keyring
    pub(crate) save_key: bool,
    // theme
    pub(crate) dark_mode: bool,
    pub(crate) lang: Lang,
    // tray
    pub(crate) tray_rx: Option<std::sync::mpsc::Receiver<TrayEvent>>,
    pub(crate) tray_hidden: bool,
    // history
    pub(crate) show_history: bool,
    pub(crate) show_diff: bool,
    pub(crate) show_alerts: bool,
    pub(crate) alerts: Vec<AlertRecord>,
    pub(crate) diff_run_a: Option<i64>,
    pub(crate) diff_run_b: Option<i64>,
    pub(crate) diff_details_a: Vec<RunDetail>,
    pub(crate) diff_details_b: Vec<RunDetail>,
    pub(crate) runs: Vec<RunRecord>,
    pub(crate) selected_run: Option<i64>,
    pub(crate) run_details: Vec<RunDetail>,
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

impl ApiVerifierApp {
    pub(crate) fn provider(&self) -> Option<Provider> {
        self.selected_kind.map(|k| Provider {
            kind: k,
            base_url: self.base_url.trim().to_string(),
            api_key: self.api_key.trim().to_string(),
        })
    }

    /// Persiste a API key no keyring do SO (o "sítio habitual"), se a opção
    /// "Salvar no SO (keyring)" estiver ativa e houver chave preenchida.
    pub(crate) fn persist_key_if_enabled(&self) {
        if !self.save_key {
            return;
        }
        let key = self.api_key.trim();
        if key.is_empty() {
            return;
        }
        if let Some(k) = self.selected_kind {
            let _ = keyring_set(k.label(), key);
        }
    }

    /// Apaga a chave do keyring e limpa o campo na UI.
    pub(crate) fn forget_key(&mut self) {
        if let Some(k) = self.selected_kind {
            keyring_delete(k.label());
        }
        self.api_key.clear();
        self.save_key = false;
        self.status = "Chave removida do SO.".to_string();
    }

    /// Carrega do keyring a chave guardada para o provider (se existir).
    pub(crate) fn load_saved_key(&mut self, k: ProviderKind) {
        if let Some(saved) = keyring_get(k.label()) {
            self.api_key = saved;
            self.save_key = true;
        } else {
            self.api_key.clear();
            self.save_key = false;
        }
    }

    pub(crate) fn fetch_models(&mut self) {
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
        self.persist_key_if_enabled();
        self.loading_models = true;
        self.status = "Buscando modelos...".to_string();
        self.models.clear();
        self.selected_models.clear();
        self.probe_results.clear();
        let (tx, rx): (Sender<Msg>, Receiver<Msg>) = channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let res = rt.block_on(fetch_models_list(&p));
            let _ = tx.send(Msg::Models(res));
        });
    }

    pub(crate) fn run_probes(&mut self) {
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
        // garantir que a chave fica guardada no keyring se o utilizador pediu
        self.persist_key_if_enabled();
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
        let concurrency = self.concurrency.max(1).min(10);
        let timeout_secs = self.timeout_secs.max(5).min(120);
        let retries = self.retries;
        let probe_type = self.probe_type;
        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                use std::sync::Arc;
                use tokio::sync::Semaphore;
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
        });
    }

    /// Lógica de negócio quando um run termina: guardar run, comparar com a anterior,
    /// registar alertas e notificar mudanças.
    pub(crate) fn handle_probe_done(&mut self) {
        self.probing = false;
        self.rx = None;
        let ok = self.probe_results.iter().filter(|r| r.status == ProbeStatus::Ok).count();
        let empty = self
            .probe_results
            .iter()
            .filter(|r| r.status == ProbeStatus::Inconclusive && r.error == "resposta vazia")
            .count();
        if empty > 0 {
            self.status = format!(
                "Probe concluído: {}/{} OK. ⚠ {} responderam vazio.",
                ok,
                self.probe_results.len(),
                empty
            );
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
                    notify::notify_changes("API Verifier — mudanças de status", &body);
                }
            }
        }
    }
}

impl eframe::App for ApiVerifierApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // scheduled run check
        if self.schedule_enabled
            && !self.probing
            && !self.loading_models
            && !self.models.is_empty()
            && !self.selected_models.is_empty()
        {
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
        ui::theme::apply(ui.ctx(), self.dark_mode);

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
                Msg::ProbeDone => self.handle_probe_done(),
            }
        }

        ui::top_bar::show(self, ui);
        ui::config::show(self, ui);
        ui::results::show(self, ui);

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

        ui::diff::show(self, ui.ctx());
        ui::alerts::show(self, ui.ctx());
        ui::history::show(self, ui.ctx());
    }
}
