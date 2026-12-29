use crate::core::i18n::{fmt1, fmt2, fmt3, status_label, tr, Lang};
use crate::core::models::fetch_models_list;
use crate::core::probe::{probe_one, RateGate};
use crate::core::provider::{ProbeResult, ProbeStatus, ProbeType, Provider, ProviderKind};
use crate::notify;
use crate::store::db::*;
use crate::store::secrets::{keyring_delete, keyring_get, keyring_set};
use crate::tray::TrayEvent;
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Instant;

pub(crate) enum Msg {
    Models {
        req_id: u64,
        result: Result<Vec<String>, String>,
    },
    Probe {
        run_id: u64,
        result: ProbeResult,
    },
    ProbeDone {
        run_id: u64,
    },
}

/// Estado de um run em curso. `cancel` é um canal `watch` que os workers
/// observam para abortar probes pendentes quando o utilizador para ou troca
/// de provider.
pub(crate) struct ActiveRun {
    pub(crate) id: u64,
    pub(crate) provider: ProviderKind,
    pub(crate) base_url: String,
    pub(crate) cancel: tokio::sync::watch::Sender<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Verify,
    History,
    Compare,
    Alerts,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppStage {
    Splash,
    Main,
}

pub(crate) struct Toast {
    pub text: String,
    pub born: Instant,
}

pub(crate) struct ApiVerifierApp {
    pub(crate) selected_kind: Option<ProviderKind>,
    pub(crate) base_url: String,
    pub(crate) api_key: String,
    pub(crate) show_key: bool,
    pub(crate) models: Vec<String>,
    pub(crate) selected_models: HashSet<String>,
    pub(crate) select_all: bool,
    pub(crate) loading_models: bool,
    pub(crate) model_filter: String,
    pub(crate) probe_results: Vec<ProbeResult>,
    pub(crate) probing: bool,
    pub(crate) status: String,
    pub(crate) rx: Option<Receiver<Msg>>,
    pub(crate) active_run: Option<ActiveRun>,
    pub(crate) run_seq: u64,
    pub(crate) models_req: u64,
    // filter + export
    pub(crate) filter_text: String,
    pub(crate) status_filter: Option<ProbeStatus>,
    // settings
    pub(crate) concurrency: usize,
    /// `true` enquanto o utilizador não mexeu na concorrência: segue o valor
    /// recomendado do provider escolhido (4 cloud / 2 local).
    pub(crate) concurrency_auto: bool,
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
    // theme + apparence
    pub(crate) dark_mode: bool,
    pub(crate) lang: Lang,
    pub(crate) animations: bool,
    pub(crate) show_splash: bool,
    // alerts
    pub(crate) alert_sound: bool,
    // tray
    pub(crate) tray_rx: Option<std::sync::mpsc::Receiver<TrayEvent>>,
    pub(crate) tray_hidden: bool,
    // navigation + toasts + splash
    pub(crate) page: Page,
    pub(crate) toasts: Vec<Toast>,
    pub(crate) stage: AppStage,
    pub(crate) splash_started: Instant,
    pub(crate) last_saved_toast: Option<Instant>,
    // history / compare / alerts data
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
        let saved_concurrency: Option<usize> = load_setting("concurrency")
            .and_then(|v| v.parse().ok())
            .map(|v: usize| v.clamp(1, 10));
        let concurrency_auto = saved_concurrency.is_none();
        let concurrency = saved_concurrency.unwrap_or(4);
        let timeout_secs: u64 = load_setting("timeout_secs")
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        let retries: usize = load_setting("retries")
            .and_then(|v| v.parse().ok())
            .unwrap_or(2);
        let schedule_enabled: bool = load_setting("schedule_enabled")
            .map(|v| v == "1")
            .unwrap_or(false);
        let schedule_interval_min: u64 = load_setting("schedule_interval_min")
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        let cache_enabled: bool = load_setting("cache_enabled")
            .map(|v| v == "1")
            .unwrap_or(false);
        let cache_hours: u64 = load_setting("cache_hours")
            .and_then(|v| v.parse().ok())
            .unwrap_or(24);
        let dark_mode: bool = load_setting("dark_mode").map(|v| v == "1").unwrap_or(true);
        let animations: bool = load_setting("animations").map(|v| v == "1").unwrap_or(true);
        let show_splash: bool = load_setting("show_splash")
            .map(|v| v == "1")
            .unwrap_or(true);
        let alert_sound: bool = load_setting("alert_sound")
            .map(|v| v == "1")
            .unwrap_or(false);
        let lang: Lang = Lang::from_str(&load_setting("lang").unwrap_or_else(|| "pt".to_string()));
        Self {
            selected_kind: None,
            base_url: String::new(),
            api_key: String::new(),
            show_key: false,
            models: vec![],
            selected_models: HashSet::new(),
            select_all: false,
            loading_models: false,
            model_filter: String::new(),
            probe_results: vec![],
            probing: false,
            status: tr(lang, "status_ready").to_string(),
            rx: None,
            active_run: None,
            run_seq: 0,
            models_req: 0,
            filter_text: String::new(),
            status_filter: None,
            concurrency,
            concurrency_auto,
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
            animations,
            show_splash,
            alert_sound,
            tray_rx: None,
            tray_hidden: false,
            page: Page::Verify,
            toasts: Vec::new(),
            stage: if show_splash {
                AppStage::Splash
            } else {
                AppStage::Main
            },
            splash_started: Instant::now(),
            last_saved_toast: None,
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

    /// Mostra um toast (auto-dismiss no shell).
    pub(crate) fn toast(&mut self, text: impl Into<String>) {
        self.toasts.push(Toast {
            text: text.into(),
            born: Instant::now(),
        });
    }

    /// Persiste as definições atuais na tabela `settings`.
    pub(crate) fn save_settings(&mut self) {
        // em modo auto a concorrência segue o provider; não a gravamos para
        // continuar a adaptar-se entre cloud e local
        if !self.concurrency_auto {
            save_setting("concurrency", &self.concurrency.to_string());
        }
        save_setting("timeout_secs", &self.timeout_secs.to_string());
        save_setting("retries", &self.retries.to_string());
        save_setting(
            "schedule_enabled",
            if self.schedule_enabled { "1" } else { "0" },
        );
        save_setting(
            "schedule_interval_min",
            &self.schedule_interval_min.to_string(),
        );
        save_setting("cache_enabled", if self.cache_enabled { "1" } else { "0" });
        save_setting("cache_hours", &self.cache_hours.to_string());
        save_setting("dark_mode", if self.dark_mode { "1" } else { "0" });
        save_setting("lang", self.lang.as_str());
        save_setting("animations", if self.animations { "1" } else { "0" });
        save_setting("show_splash", if self.show_splash { "1" } else { "0" });
        save_setting("alert_sound", if self.alert_sound { "1" } else { "0" });
        self.settings_dirty = false;
    }

    /// Persiste a API key no keyring do SO (o "sítio habitual"), se a opção
    /// "Guardar no SO (keyring)" estiver ativa e houver chave preenchida.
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
        self.status = tr(self.lang, "toast_key_forgotten").to_string();
        self.toast(tr(self.lang, "toast_key_forgotten").to_string());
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

    /// Troca de provider: cancela qualquer run/modelos em curso e limpa o estado
    /// dessa fonte, para que a UI nunca fique bloqueada por probes pendentes.
    pub(crate) fn select_provider(&mut self, k: ProviderKind) {
        if self.selected_kind == Some(k) {
            return;
        }
        self.cancel_probe();
        self.models_req = self.models_req.wrapping_add(1);
        self.loading_models = false;
        self.selected_kind = Some(k);
        if self.concurrency_auto {
            self.concurrency = k.recommended_concurrency();
        }
        self.base_url = k.default_base().to_string();
        self.models.clear();
        self.selected_models.clear();
        self.select_all = false;
        self.model_filter.clear();
        self.probe_results.clear();
        self.filter_text.clear();
        self.status_filter = None;
        self.last_scheduled = Some(Instant::now());
        self.load_saved_key(k);
    }

    /// Pára o run em curso (se existir), abortando os probes ainda pendentes e
    /// mantendo os resultados já concluídos visíveis. Runs parados não são
    /// persistidos no histórico (fica incompleto).
    pub(crate) fn cancel_probe(&mut self) {
        if let Some(active) = self.active_run.take() {
            let _ = active.cancel.send(true);
        }
        if !self.probing {
            return;
        }
        self.probing = false;
        self.rx = None;
        self.probe_results
            .retain(|r| r.status != ProbeStatus::Pending);
        let msg = tr(self.lang, "probe_stopped").to_string();
        self.status = msg.clone();
        self.toast(msg);
    }

    pub(crate) fn fetch_models(&mut self) {
        let Some(p) = self.provider() else {
            self.status = tr(self.lang, "status_select_provider").to_string();
            return;
        };
        if self.api_key.trim().is_empty() {
            self.status = tr(self.lang, "status_enter_key").to_string();
            return;
        }
        if self.loading_models || self.probing {
            return;
        }
        self.persist_key_if_enabled();
        self.loading_models = true;
        self.status = tr(self.lang, "status_loading_models").to_string();
        self.models.clear();
        self.selected_models.clear();
        self.select_all = false;
        self.probe_results.clear();
        let req_id = self.models_req.wrapping_add(1);
        self.models_req = req_id;
        let (tx, rx): (Sender<Msg>, Receiver<Msg>) = channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let result = rt.block_on(fetch_models_list(&p));
            let _ = tx.send(Msg::Models { req_id, result });
        });
    }

    pub(crate) fn run_probes(&mut self) {
        let Some(p) = self.provider() else {
            self.status = tr(self.lang, "status_select_provider").to_string();
            return;
        };
        let to_probe: Vec<String> = self
            .models
            .iter()
            .filter(|m| self.selected_models.contains(*m))
            .cloned()
            .collect();
        if to_probe.is_empty() {
            self.status = tr(self.lang, "status_select_model").to_string();
            return;
        }
        if self.loading_models || self.probing {
            return;
        }
        self.persist_key_if_enabled();
        self.probing = true;
        self.last_scheduled = Some(Instant::now());
        self.probe_results = to_probe
            .iter()
            .map(|m| ProbeResult {
                model: m.clone(),
                status: ProbeStatus::Pending,
                latency_ms: 0,
                error: String::new(),
            })
            .collect();
        self.status = fmt1(self.lang, "status_probing", to_probe.len());
        let run_id = self.run_seq.wrapping_add(1);
        self.run_seq = run_id;
        let (cancel_tx, cancel_rx) = tokio::sync::watch::channel(false);
        self.active_run = Some(ActiveRun {
            id: run_id,
            provider: p.kind,
            base_url: p.base_url.clone(),
            cancel: cancel_tx,
        });
        let (tx, rx): (Sender<Msg>, Receiver<Msg>) = channel();
        self.rx = Some(rx);
        let concurrency = self.concurrency.clamp(1, 10);
        let timeout_secs = self.timeout_secs.clamp(5, 120);
        let retries = self.retries;
        let probe_type = self.probe_type;
        thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                use std::sync::Arc;
                use tokio::sync::Semaphore;
                let sem = Arc::new(Semaphore::new(concurrency));
                let gate = Arc::new(RateGate::new());
                let client = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(timeout_secs))
                    .build()
                    .unwrap();
                let mut handles = vec![];
                for model in to_probe {
                    if *cancel_rx.borrow() {
                        break;
                    }
                    let p = p.clone();
                    let client = client.clone();
                    let sem = sem.clone();
                    let gate = gate.clone();
                    let tx = tx.clone();
                    let mut cancel_rx = cancel_rx.clone();
                    handles.push(tokio::spawn(async move {
                        let outcome = tokio::select! {
                            _ = cancel_rx.changed() => None,
                            res = async {
                                let _permit = sem.acquire().await.unwrap();
                                let start = Instant::now();
                                let (status, err) = probe_one(
                                    &client,
                                    &p,
                                    &model,
                                    retries,
                                    probe_type,
                                    Some(&gate),
                                )
                                .await;
                                let latency = start.elapsed().as_millis();
                                Some(ProbeResult {
                                    model: model.clone(),
                                    status,
                                    latency_ms: latency,
                                    error: err,
                                })
                            } => res,
                        };
                        if let Some(result) = outcome {
                            let _ = tx.send(Msg::Probe { run_id, result });
                        }
                    }));
                }
                for h in handles {
                    let _ = h.await;
                }
                let _ = tx.send(Msg::ProbeDone { run_id });
            });
        });
    }

    /// Lógica de negócio quando um run termina: guardar run, comparar com a anterior,
    /// registar alertas e notificar mudanças.
    pub(crate) fn handle_probe_done(&mut self) {
        self.probing = false;
        self.rx = None;
        let Some(active) = self.active_run.take() else {
            return;
        };
        let total = self.probe_results.len();
        let ok = self
            .probe_results
            .iter()
            .filter(|r| r.status == ProbeStatus::Ok)
            .count();
        let empty = self
            .probe_results
            .iter()
            .filter(|r| r.status == ProbeStatus::Inconclusive && r.error == "resposta vazia")
            .count();
        if empty > 0 {
            self.status = fmt3(self.lang, "status_probe_empty", ok, total, empty);
        } else {
            self.status = fmt2(self.lang, "status_probe_done", ok, total);
        }
        self.toast(fmt2(self.lang, "toast_probe_done", ok, total));
        let provider_key = active.provider.label();
        let prev = load_latest_run(provider_key).ok().flatten();
        let _ = save_run(provider_key, &active.base_url, &self.probe_results);
        self.runs = load_runs().unwrap_or_default();
        if let Some((_prev_id, prev_details)) = prev {
            let mut changes: Vec<String> = vec![];
            for r in &self.probe_results {
                if let Some(p) = prev_details.iter().find(|d| d.model == r.model) {
                    if p.status != r.status {
                        changes.push(fmt3(
                            self.lang,
                            "alert_change",
                            &r.model,
                            status_label(self.lang, p.status),
                            status_label(self.lang, r.status),
                        ));
                        // O alerta guardado mantém os labels PT legados.
                        log_alert(&r.model, p.status.label(), r.status.label());
                    }
                } else {
                    changes.push(fmt2(
                        self.lang,
                        "alert_new",
                        &r.model,
                        status_label(self.lang, r.status),
                    ));
                }
            }
            if !changes.is_empty() {
                self.alerts = load_alerts().unwrap_or_default();
                let body = changes.join("\n");
                notify::notify_changes(tr(self.lang, "alert_notify_title"), &body);
                if notify::should_play(self.alert_sound, changes.len()) {
                    notify::play_alert_sound();
                }
            }
        }
    }
}
