use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProbeType {
    Chat,
    Embeddings,
}

impl ProbeType {
    #[allow(dead_code)]
    pub(crate) fn label(&self) -> &'static str {
        match self {
            ProbeType::Chat => "Chat (chat/completions)",
            ProbeType::Embeddings => "Embeddings (/embeddings)",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProviderKind {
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
    pub(crate) fn label(&self) -> &'static str {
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
    pub(crate) fn default_base(&self) -> &'static str {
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
    pub(crate) fn is_anthropic(&self) -> bool {
        matches!(self, ProviderKind::Anthropic)
    }
    /// Providers que correm na própria máquina (fila por GPU, sem RPM da cloud).
    pub(crate) fn is_local(&self) -> bool {
        matches!(self, ProviderKind::Ollama | ProviderKind::LmStudio)
    }
    /// Concorrência recomendada: 4 em APIs cloud (equilíbrio entre rapidez e
    /// 429s) e 2 em providers locais (o servidor faz fila por modelo/GPU e
    /// demasiados pedidos em paralelo só aumentam timeouts).
    pub(crate) fn recommended_concurrency(&self) -> usize {
        if self.is_local() {
            2
        } else {
            4
        }
    }
    pub(crate) fn all() -> [ProviderKind; 10] {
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
pub(crate) struct Provider {
    pub(crate) kind: ProviderKind,
    pub(crate) base_url: String,
    pub(crate) api_key: String,
}

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct ModelEntry {
    pub(crate) id: String,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ModelsResponse {
    pub(crate) data: Vec<ModelEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ProbeStatus {
    Ok,
    Deprecated,
    NoPermission,
    RateLimited,
    ProviderError,
    Inconclusive,
    Pending,
}

impl ProbeStatus {
    pub(crate) fn label(&self) -> &'static str {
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
    pub(crate) fn as_str(&self) -> &'static str {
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
    pub(crate) fn from_str(s: &str) -> Self {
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
    /// Reconhece o label PT guardado nos alertas (ex.: "Deprecado").
    pub(crate) fn from_label(s: &str) -> Option<Self> {
        match s {
            "OK" => Some(ProbeStatus::Ok),
            "Deprecado" => Some(ProbeStatus::Deprecated),
            "Sem permissão" => Some(ProbeStatus::NoPermission),
            "Rate limit" => Some(ProbeStatus::RateLimited),
            "Erro provider" => Some(ProbeStatus::ProviderError),
            "Inconclusivo" => Some(ProbeStatus::Inconclusive),
            "Pendente" => Some(ProbeStatus::Pending),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ProbeResult {
    pub(crate) model: String,
    pub(crate) status: ProbeStatus,
    pub(crate) latency_ms: u128,
    pub(crate) error: String,
}
