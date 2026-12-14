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

pub(crate) fn tr<'a>(lang: Lang, key: &'a str) -> &'a str {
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
