use crate::core::provider::{ProbeStatus, ProviderKind};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lang {
    Pt,
    En,
}

impl Lang {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Lang::Pt => "Português",
            Lang::En => "English",
        }
    }
    pub(crate) fn short(&self) -> &'static str {
        match self {
            Lang::Pt => "PT",
            Lang::En => "EN",
        }
    }
    pub(crate) fn from_str(s: &str) -> Self {
        match s {
            "en" => Lang::En,
            _ => Lang::Pt,
        }
    }
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
        }
    }
}

/// Substitui um `{}` no template traduzido.
pub(crate) fn fmt1(lang: Lang, key: &str, a: impl std::fmt::Display) -> String {
    tr(lang, key).replacen("{}", &a.to_string(), 1)
}

/// Substitui dois `{}` no template traduzido.
pub(crate) fn fmt2(
    lang: Lang,
    key: &str,
    a: impl std::fmt::Display,
    b: impl std::fmt::Display,
) -> String {
    tr(lang, key)
        .replacen("{}", &a.to_string(), 1)
        .replacen("{}", &b.to_string(), 1)
}

/// Substitui três `{}` no template traduzido.
pub(crate) fn fmt3(
    lang: Lang,
    key: &str,
    a: impl std::fmt::Display,
    b: impl std::fmt::Display,
    c: impl std::fmt::Display,
) -> String {
    tr(lang, key)
        .replacen("{}", &a.to_string(), 1)
        .replacen("{}", &b.to_string(), 1)
        .replacen("{}", &c.to_string(), 1)
}

pub(crate) fn status_label(lang: Lang, s: ProbeStatus) -> &'static str {
    let key = match s {
        ProbeStatus::Ok => "status_ok",
        ProbeStatus::Deprecated => "status_deprecated",
        ProbeStatus::NoPermission => "status_noperm",
        ProbeStatus::RateLimited => "status_ratelimit",
        ProbeStatus::ProviderError => "status_providererr",
        ProbeStatus::Inconclusive => "status_inconclusive",
        ProbeStatus::Pending => "status_pending",
    };
    tr(lang, key)
}

/// Nome visível do provider. `ProviderKind::label()` continua a ser a chave
/// estável usada pelo keyring/SQLite e não deve ser traduzida.
pub(crate) fn provider_label(lang: Lang, kind: ProviderKind) -> &'static str {
    let key = match kind {
        ProviderKind::NvidiaNim => "provider_nvidia_nim",
        ProviderKind::OpenRouter => "provider_openrouter",
        ProviderKind::OpenAi => "provider_openai",
        ProviderKind::Anthropic => "provider_anthropic",
        ProviderKind::Groq => "provider_groq",
        ProviderKind::Together => "provider_together",
        ProviderKind::Fireworks => "provider_fireworks",
        ProviderKind::Ollama => "provider_ollama_local",
        ProviderKind::LmStudio => "provider_lm_studio_local",
        ProviderKind::OpenAiCompatible => "provider_openai_compatible",
    };
    tr(lang, key)
}

pub(crate) fn tr(lang: Lang, key: &str) -> &str {
    use Lang::{En, Pt};
    match (lang, key) {
        (_, "title") => crate::core::brand::APP_NAME,
        // Navegação
        (Pt, "nav_verify") => "Verificar",
        (En, "nav_verify") => "Verify",
        (Pt, "nav_history") => "Histórico",
        (En, "nav_history") => "History",
        (Pt, "nav_compare") => "Comparar",
        (En, "nav_compare") => "Compare",
        (Pt, "nav_alerts") => "Alertas",
        (En, "nav_alerts") => "Alerts",
        (Pt, "nav_settings") => "Definições",
        (En, "nav_settings") => "Settings",
        // Verificar
        (Pt, "kicker_verify") => "o que é que ainda responde?",
        (En, "kicker_verify") => "what still answers?",
        (Pt, "heading_config") => "Configuração",
        (En, "heading_config") => "Setup",
        (Pt, "heading_models") => "Modelos",
        (En, "heading_models") => "Models",
        (Pt, "heading_results") => "Resultados",
        (En, "heading_results") => "Results",
        (Pt, "provider") => "Provider",
        (En, "provider") => "Provider",
        (Pt, "base_url") => "Base URL",
        (En, "base_url") => "Base URL",
        (Pt, "api_key") => "API Key",
        (En, "api_key") => "API Key",
        (Pt, "api_key_hint") => "cola aqui a tua chave…",
        (En, "api_key_hint") => "paste your key here…",
        (Pt, "show_key") => "Mostrar chave",
        (En, "show_key") => "Show key",
        (Pt, "hide_key") => "Ocultar chave",
        (En, "hide_key") => "Hide key",
        (Pt, "probe_type") => "Tipo de probe",
        (En, "probe_type") => "Probe type",
        (Pt, "probe_chat") => "Chat",
        (En, "probe_chat") => "Chat",
        (Pt, "probe_embeddings") => "Embeddings",
        (En, "probe_embeddings") => "Embeddings",
        // Nomes de provider (a chave de storage mantém-se em ProviderKind::label)
        (_, "provider_nvidia_nim") => "NVIDIA NIM",
        (_, "provider_openrouter") => "OpenRouter",
        (_, "provider_openai") => "OpenAI",
        (_, "provider_anthropic") => "Anthropic",
        (_, "provider_groq") => "Groq",
        (_, "provider_together") => "Together AI",
        (_, "provider_fireworks") => "Fireworks AI",
        (_, "provider_ollama_local") => "Ollama (local)",
        (_, "provider_lm_studio_local") => "LM Studio (local)",
        (Pt, "provider_openai_compatible") => "OpenAI-compatível (genérico)",
        (En, "provider_openai_compatible") => "OpenAI-compatible (generic)",
        (Pt, "save_key") => "Guardar no SO (keyring)",
        (En, "save_key") => "Save to OS (keyring)",
        (Pt, "forget_key") => "Esquecer chave",
        (En, "forget_key") => "Forget key",
        (Pt, "load_models") => "Carregar modelos",
        (En, "load_models") => "Load models",
        (Pt, "loading_models") => "A carregar modelos…",
        (En, "loading_models") => "Loading models…",
        (Pt, "select_all") => "Selecionar todos",
        (En, "select_all") => "Select all",
        (Pt, "validate") => "Validar selecionados",
        (En, "validate") => "Validate selected",
        (Pt, "validating") => "A validar…",
        (En, "validating") => "Validating…",
        (Pt, "stop") => "Parar",
        (En, "stop") => "Stop",
        (Pt, "probe_stopped") => "Validação parada — resultados parciais mantidos.",
        (En, "probe_stopped") => "Validation stopped — partial results kept.",
        (Pt, "model_filter_hint") => "Filtrar modelos…",
        (En, "model_filter_hint") => "Filter models…",
        (Pt, "recent") => "recente",
        (En, "recent") => "recent",
        (Pt, "stat_total") => "Total",
        (En, "stat_total") => "Total",
        (Pt, "stat_ok") => "OK",
        (En, "stat_ok") => "OK",
        (Pt, "stat_fail") => "Falhas",
        (En, "stat_fail") => "Failures",
        (Pt, "stat_ratelimit") => "Rate limit",
        (En, "stat_ratelimit") => "Rate limit",
        (Pt, "stat_latency") => "Latência média",
        (En, "stat_latency") => "Avg latency",
        (Pt, "progress_label") => "{} de {} verificados",
        (En, "progress_label") => "{} of {} verified",
        (Pt, "rate_limit_note") => "{} em rate limit — não são necessariamente mortos.",
        (En, "rate_limit_note") => "{} rate limited — not necessarily dead.",
        (Pt, "filter_hint") => "Filtrar por modelo ou estado…",
        (En, "filter_hint") => "Filter by model or status…",
        (Pt, "filter_all") => "Todos",
        (En, "filter_all") => "All",
        (Pt, "clear") => "Limpar",
        (En, "clear") => "Clear",
        (Pt, "export_csv") => "Exportar CSV",
        (En, "export_csv") => "Export CSV",
        (Pt, "export_json") => "Exportar JSON",
        (En, "export_json") => "Export JSON",
        (Pt, "exported") => "Exportado: {}",
        (En, "exported") => "Exported: {}",
        (Pt, "export_error") => "Erro ao exportar: {}",
        (En, "export_error") => "Export error: {}",
        (Pt, "col_model") => "Modelo",
        (En, "col_model") => "Model",
        (Pt, "col_status") => "Estado",
        (En, "col_status") => "Status",
        (Pt, "empty_title") => "Ainda sem resultados",
        (En, "empty_title") => "No results yet",
        (Pt, "empty_body") => {
            "escolhe um provider, cola a chave e carrega os modelos — o resto é contigo"
        }
        (En, "empty_body") => {
            "pick a provider, paste your key and load the models — the rest is up to you"
        }
        (Pt, "no_results") => "Nenhum resultado ainda. Configura um provider e valida modelos.",
        (En, "no_results") => "No results yet. Configure a provider and validate models.",
        // Estados
        (Pt, "status_ok") => "OK",
        (En, "status_ok") => "OK",
        (Pt, "status_deprecated") => "Deprecado",
        (En, "status_deprecated") => "Deprecated",
        (Pt, "status_noperm") => "Sem permissão",
        (En, "status_noperm") => "No permission",
        (Pt, "status_ratelimit") => "Rate limit",
        (En, "status_ratelimit") => "Rate limit",
        (Pt, "status_providererr") => "Erro provider",
        (En, "status_providererr") => "Provider error",
        (Pt, "status_inconclusive") => "Inconclusivo",
        (En, "status_inconclusive") => "Inconclusive",
        (Pt, "status_pending") => "Pendente",
        (En, "status_pending") => "Pending",
        // Histórico
        (Pt, "kicker_history") => "o que já foi verificado",
        (En, "kicker_history") => "what has been checked",
        (Pt, "history_detail") => "Detalhe do run",
        (En, "history_detail") => "Run detail",
        (Pt, "history_select_hint") => "Escolhe um run à esquerda para ver os modelos.",
        (En, "history_select_hint") => "Pick a run on the left to see its models.",
        (Pt, "history_empty_title") => "Ainda não há runs",
        (En, "history_empty_title") => "No runs yet",
        (Pt, "history_empty_body") => "valida modelos uma vez e o histórico fica guardado aqui",
        (En, "history_empty_body") => "validate models once and the history is kept here",
        // Comparar
        (Pt, "kicker_compare") => "lado a lado",
        (En, "kicker_compare") => "side by side",
        (Pt, "run_a") => "Run A",
        (En, "run_a") => "Run A",
        (Pt, "run_b") => "Run B",
        (En, "run_b") => "Run B",
        (Pt, "compare_empty_title") => "Precisas de pelo menos 2 runs",
        (En, "compare_empty_title") => "You need at least 2 runs",
        (Pt, "compare_empty_body") => "valida modelos mais do que uma vez para ver o que mudou",
        (En, "compare_empty_body") => "validate models more than once to see what changed",
        (Pt, "compare_pick") => "Seleciona dois runs para comparar.",
        (En, "compare_pick") => "Select two runs to compare.",
        (Pt, "compare_changed") => "mudou",
        (En, "compare_changed") => "changed",
        (Pt, "compare_added") => "novo",
        (En, "compare_added") => "new",
        (Pt, "compare_removed") => "removido",
        (En, "compare_removed") => "removed",
        (Pt, "compare_changes") => "{} mudanças",
        (En, "compare_changes") => "{} changes",
        (Pt, "latency_a") => "Lat A",
        (En, "latency_a") => "Lat A",
        (Pt, "latency_b") => "Lat B",
        (En, "latency_b") => "Lat B",
        // Alertas
        (Pt, "kicker_alerts") => "o que mudou",
        (En, "kicker_alerts") => "what changed",
        (Pt, "alerts_empty_title") => "Sem alertas",
        (En, "alerts_empty_title") => "No alerts",
        (Pt, "alerts_empty_body") => "quando um modelo mudar de estado entre runs, aparece aqui",
        (En, "alerts_empty_body") => "when a model changes state between runs, it shows up here",
        (Pt, "from") => "de",
        (En, "from") => "from",
        (Pt, "to") => "para",
        (En, "to") => "to",
        (Pt, "alert_notify_title") => "Farol — mudanças de estado",
        (En, "alert_notify_title") => "Farol — status changes",
        (Pt, "alert_change") => "{}: {} → {}",
        (En, "alert_change") => "{}: {} → {}",
        (Pt, "alert_new") => "{}: novo ({})",
        (En, "alert_new") => "{}: new ({})",
        // Definições
        (Pt, "kicker_settings") => "afina o teu jeito",
        (En, "kicker_settings") => "tune it your way",
        (Pt, "group_probe") => "Probe",
        (En, "group_probe") => "Probe",
        (Pt, "group_network") => "Rede",
        (En, "group_network") => "Network",
        (Pt, "group_schedule") => "Agendamento",
        (En, "group_schedule") => "Schedule",
        (Pt, "group_cache") => "Cache",
        (En, "group_cache") => "Cache",
        (Pt, "group_appearance") => "Aparência",
        (En, "group_appearance") => "Appearance",
        (Pt, "group_alerts") => "Alertas",
        (En, "group_alerts") => "Alerts",
        (Pt, "concurrency") => "Concorrência",
        (En, "concurrency") => "Concurrency",
        (Pt, "concurrency_hint") => {
            "Ponto ideal: 4 em APIs cloud, 2 em providers locais (rápido sem bater no rate limit)."
        }
        (En, "concurrency_hint") => {
            "Sweet spot: 4 for cloud APIs, 2 for local providers (fast without hitting rate limits)."
        }
        (Pt, "timeout") => "Timeout",
        (En, "timeout") => "Timeout",
        (Pt, "retries") => "Retries",
        (En, "retries") => "Retries",
        (Pt, "auto_validate") => "Validar automaticamente",
        (En, "auto_validate") => "Auto validate",
        (Pt, "interval") => "Intervalo",
        (En, "interval") => "Interval",
        (Pt, "last_run") => "Última run",
        (En, "last_run") => "Last run",
        (Pt, "schedule_never") => "Ainda sem runs agendadas.",
        (En, "schedule_never") => "No scheduled runs yet.",
        (Pt, "skip_recent") => "Pular modelos checados recentemente",
        (En, "skip_recent") => "Skip recently checked models",
        (Pt, "hours") => "Horas",
        (En, "hours") => "Hours",
        (Pt, "theme") => "Tema",
        (En, "theme") => "Theme",
        (Pt, "theme_night") => "Night",
        (En, "theme_night") => "Night",
        (Pt, "theme_papel") => "Papel",
        (En, "theme_papel") => "Paper",
        (Pt, "language") => "Idioma",
        (En, "language") => "Language",
        (Pt, "animations") => "Animações",
        (En, "animations") => "Animations",
        (Pt, "animations_hint") => "Hover, toasts e transições",
        (En, "animations_hint") => "Hover, toasts and transitions",
        (Pt, "show_splash") => "Mostrar splash ao arrancar",
        (En, "show_splash") => "Show splash on startup",
        (Pt, "show_splash_hint") => "Ecrã rápido com o logo enquanto arranca",
        (En, "show_splash_hint") => "Quick logo screen while starting up",
        (Pt, "alert_sound") => "Som ao alertar",
        (En, "alert_sound") => "Alert sound",
        (Pt, "alert_sound_hint") => "Toca um bipe quando um modelo muda de estado",
        (En, "alert_sound_hint") => "Beep when a model changes state",
        (Pt, "saved") => "Definições guardadas",
        (En, "saved") => "Settings saved",
        // Toasts e mensagens
        (Pt, "toast_models") => "{} modelos carregados",
        (En, "toast_models") => "{} models loaded",
        (Pt, "toast_probe_done") => "Probe concluído: {}/{} OK",
        (En, "toast_probe_done") => "Probe done: {}/{} OK",
        (Pt, "toast_key_forgotten") => "Chave removida do SO",
        (En, "toast_key_forgotten") => "Key removed from OS",
        (Pt, "status_ready") => "Selecione um provider para começar.",
        (En, "status_ready") => "Select a provider to start.",
        (Pt, "status_select_provider") => "Selecione um provider.",
        (En, "status_select_provider") => "Select a provider.",
        (Pt, "status_enter_key") => "Introduza a API key primeiro.",
        (En, "status_enter_key") => "Enter the API key first.",
        (Pt, "status_loading_models") => "A carregar modelos…",
        (En, "status_loading_models") => "Loading models…",
        (Pt, "status_select_model") => "Selecione ao menos um modelo.",
        (En, "status_select_model") => "Select at least one model.",
        (Pt, "status_probing") => "A validar {} modelos…",
        (En, "status_probing") => "Probing {} models…",
        (Pt, "status_models_found") => "{} modelos encontrados. Escolhe quais testar.",
        (En, "status_models_found") => "{} models found. Pick which to test.",
        (Pt, "status_error") => "Erro: {}",
        (En, "status_error") => "Error: {}",
        (Pt, "status_probe_done") => "Probe concluído: {}/{} OK.",
        (En, "status_probe_done") => "Probe done: {}/{} OK.",
        (Pt, "status_probe_empty") => "Probe concluído: {}/{} OK — {} responderam vazio.",
        (En, "status_probe_empty") => "Probe done: {}/{} OK — {} answered empty.",
        (Pt, "splash_tagline") => "a validar o que respira…",
        (En, "splash_tagline") => "checking what still breathes…",
        _ => key,
    }
}
