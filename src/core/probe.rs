use super::provider::{ProbeStatus, ProbeType, Provider};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Espera máxima entre tentativas. Um `Retry-After` acima disto não compensa
/// esperar dentro da run: o modelo fica Rate limit de imediato.
const MAX_RETRY_WAIT: Duration = Duration::from_secs(8);
const MIN_RETRY_WAIT: Duration = Duration::from_millis(250);

/// Outcome of a single probe attempt, including whether it is retryable.
/// Timeouts are NOT retryable: an unresponsive model would otherwise cost
/// `retries + 1` full timeout windows (e.g. 3 × ~67 s instead of ~67 s with
/// retries = 2), stalling a whole validation during an outage.
pub(crate) struct Attempt {
    pub(crate) status: ProbeStatus,
    pub(crate) msg: String,
    pub(crate) retryable: bool,
    /// `Retry-After` (429/503) em duração, quando o provider o envia.
    pub(crate) retry_after: Option<Duration>,
}

impl Attempt {
    fn new(status: ProbeStatus, msg: impl Into<String>, retryable: bool) -> Self {
        Self {
            status,
            msg: msg.into(),
            retryable,
            retry_after: None,
        }
    }

    fn with_retry_after(mut self, retry_after: Option<Duration>) -> Self {
        self.retry_after = retry_after;
        self
    }
}

/// Portão partilhado pelas probes do mesmo run: quando um provider responde
/// 429, todas as probes esperam o cooldown em vez de continuarem a bater no
/// limite (evita cascatas de 429 e falsos "Rate limit").
pub(crate) struct RateGate {
    until: Mutex<Option<Instant>>,
}

impl RateGate {
    pub(crate) fn new() -> Self {
        Self {
            until: Mutex::new(None),
        }
    }

    /// Dorme até o cooldown atual terminar (reavalia se outro worker o estender).
    pub(crate) async fn wait(&self) {
        loop {
            let Some(until) = *self.until.lock().unwrap() else {
                return;
            };
            let now = Instant::now();
            if now >= until {
                return;
            }
            tokio::time::sleep(until - now).await;
        }
    }

    /// Estende o cooldown partilhado (nunca o encurta).
    pub(crate) fn defer(&self, delay: Duration) {
        let mut guard = self.until.lock().unwrap();
        let target = Instant::now() + delay;
        if guard.map(|u| target > u).unwrap_or(true) {
            *guard = Some(target);
        }
    }
}

/// Backoff exponencial (1s, 2s, 4s, 8s…) ou o `Retry-After` do provider,
/// limitado a [MIN_RETRY_WAIT, MAX_RETRY_WAIT].
fn retry_delay(attempt: usize, retry_after: Option<Duration>) -> Duration {
    let backoff = Duration::from_secs(1 << attempt.min(3));
    retry_after
        .unwrap_or(backoff)
        .clamp(MIN_RETRY_WAIT, MAX_RETRY_WAIT)
}

/// `Retry-After` em segundos inteiros ou data HTTP (RFC 2822).
fn parse_retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let raw = headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    if let Ok(secs) = raw.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    let when = chrono::DateTime::parse_from_rfc2822(raw).ok()?;
    let delta = when.signed_duration_since(chrono::Utc::now());
    if delta.num_milliseconds() <= 0 {
        Some(Duration::ZERO)
    } else {
        delta.to_std().ok()
    }
}

pub(crate) async fn probe_one(
    client: &reqwest::Client,
    p: &Provider,
    model: &str,
    retries: usize,
    probe_type: ProbeType,
    gate: Option<&RateGate>,
) -> (ProbeStatus, String) {
    let mut last = Attempt::new(ProbeStatus::Inconclusive, "no attempt", false);
    for attempt in 0..=retries {
        if attempt > 0 {
            tokio::time::sleep(retry_delay(attempt - 1, last.retry_after)).await;
        }
        if let Some(g) = gate {
            g.wait().await;
        }
        let res = match probe_type {
            ProbeType::Embeddings => {
                let url = format!("{}/embeddings", p.base_url.trim_end_matches('/'));
                let body = serde_json::json!({
                    "model": model,
                    "input": "hi"
                });
                let mut req = client
                    .post(&url)
                    .header("content-type", "application/json")
                    .json(&body);
                if p.kind.is_anthropic() {
                    req = req
                        .header("x-api-key", &p.api_key)
                        .header("anthropic-version", "2023-06-01");
                } else {
                    req = req.bearer_auth(&p.api_key);
                }
                classify_with(req.send().await, is_embeddings_ok).await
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
        let mut res = res;
        // Um Retry-After longo demais não compensa esperar nesta run.
        if res.retry_after.is_some_and(|d| d > MAX_RETRY_WAIT) {
            res.retryable = false;
        }
        // retry only on transient failures (429/5xx, connection errors,
        // empty responses); timeouts and other terminal statuses are not
        // retried — see Attempt docs.
        if !res.retryable || attempt == retries {
            return (res.status, res.msg);
        }
        if res.status == ProbeStatus::RateLimited {
            // avisa os outros workers para também abrandarem
            if let Some(g) = gate {
                g.defer(retry_delay(attempt, res.retry_after));
            }
        }
        last = res;
    }
    (last.status, last.msg)
}

pub(crate) async fn classify(resp: Result<reqwest::Response, reqwest::Error>) -> Attempt {
    classify_with(resp, is_chat_ok).await
}

fn is_chat_ok(body_text: &str) -> bool {
    // validate: 200 with choices/message counts as OK.
    // Models (e.g. reasoning) may return empty/null content or use
    // reasoning/reasoning_content fields, so we don't require
    // non-empty content — only that the response is well-formed.
    if body_text.contains("\"choices\"") {
        serde_json::from_str::<serde_json::Value>(body_text)
            .ok()
            .and_then(|v| {
                let choices = v.get("choices")?.as_array()?;
                let first = choices.first()?;
                Some(first.get("message").is_some())
            })
            .unwrap_or(false)
    } else if body_text.contains("\"content\"") {
        serde_json::from_str::<serde_json::Value>(body_text)
            .ok()
            .and_then(|v| Some(v.get("content")?.as_array().is_some()))
            .unwrap_or(false)
    } else {
        // fallback: any 200 with a body
        !body_text.trim().is_empty()
    }
}

fn is_embeddings_ok(body_text: &str) -> bool {
    body_text.contains("embedding") || body_text.contains("data")
}

async fn classify_with(
    resp: Result<reqwest::Response, reqwest::Error>,
    ok: fn(&str) -> bool,
) -> Attempt {
    match resp {
        Err(e) => {
            if e.is_timeout() {
                Attempt::new(ProbeStatus::Inconclusive, "timeout", false)
            } else {
                Attempt::new(ProbeStatus::Inconclusive, e.to_string(), true)
            }
        }
        Ok(r) => {
            let status = r.status();
            let code = status.as_u16();
            let retry_after = if code == 429 || code == 503 {
                parse_retry_after(r.headers())
            } else {
                None
            };
            let body_text = r.text().await.unwrap_or_default();
            if status.is_success() {
                if ok(&body_text) {
                    Attempt::new(ProbeStatus::Ok, String::new(), false)
                } else {
                    Attempt::new(ProbeStatus::Inconclusive, "resposta vazia", true)
                }
            } else {
                let msg = extract_error(&body_text);
                let (st, retryable) = match code {
                    401 | 403 => (ProbeStatus::NoPermission, false),
                    404 | 410 => (ProbeStatus::Deprecated, false),
                    429 => (ProbeStatus::RateLimited, true),
                    500..=599 => (ProbeStatus::ProviderError, true),
                    _ => (ProbeStatus::ProviderError, false),
                };
                let final_msg = match code {
                    500..=599 => msg,
                    _ => format!("HTTP {code}: {msg}"),
                };
                Attempt::new(st, final_msg, retryable).with_retry_after(retry_after)
            }
        }
    }
}

#[allow(dead_code)]
pub(crate) fn extract_openai_content(body: &str) -> Option<String> {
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

#[allow(dead_code)]
pub(crate) fn extract_anthropic_content(body: &str) -> Option<String> {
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

pub(crate) fn extract_error(body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(m) = v
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|x| x.as_str())
        {
            return m.to_string();
        }
        if let Some(m) = v.get("message").and_then(|x| x.as_str()) {
            return m.to_string();
        }
    }
    body.chars().take(120).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::provider::ProviderKind;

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
        assert_eq!(
            ProbeStatus::from_str(ProbeStatus::Ok.as_str()),
            ProbeStatus::Ok
        );
        assert_eq!(
            ProbeStatus::from_str(ProbeStatus::RateLimited.as_str()),
            ProbeStatus::RateLimited
        );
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
        let (status, _) = probe_one(&client, &p, "m", 0, ProbeType::Chat, None).await;
        assert_eq!(status, ProbeStatus::Ok);
    }

    #[tokio::test]
    async fn probe_chat_404() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(
                ResponseTemplate::new(404)
                    .set_body_json(serde_json::json!({"error":{"message":"not found"}})),
            )
            .mount(&server)
            .await;
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: server.uri(),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::new();
        let (status, _) = probe_one(&client, &p, "m", 0, ProbeType::Chat, None).await;
        assert_eq!(status, ProbeStatus::Deprecated);
    }

    /// A hanging endpoint (timeout) must not trigger the retry loop: the
    /// probe should return after a single attempt (retryable == false).
    /// We use a TCP listener that accepts the connection but never responds,
    /// forcing a real reqwest timeout.
    #[tokio::test]
    async fn probe_timeout_not_retried() {
        use std::net::TcpListener;
        // Bind to a random free port, then hold the listener without
        // ever accepting/responding. reqwest will connect (the OS
        // completes the handshake) but the request will hang until the
        // client timeout fires.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        // Immediately re-bind to hold it. In practice the port is usually
        // still free for the brief test window; if not, the test will fail
        // with a connection error (Inconclusive but not "timeout"), which
        // is acceptable — the key assertion is that only 1 request was made.
        let _hold = TcpListener::bind(("127.0.0.1", port)).unwrap();
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: format!("http://127.0.0.1:{port}/v1"),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(200))
            .build()
            .unwrap();
        // retries = 2: with the old behavior this would make 3 requests.
        let started = std::time::Instant::now();
        let (status, err) = probe_one(&client, &p, "m", 2, ProbeType::Chat, None).await;
        // Connection refused or timeout both yield Inconclusive; what
        // matters is that the retry loop did NOT run 3 attempts: with the
        // backoff (1s + 2s) it would take > 3s.
        assert_eq!(status, ProbeStatus::Inconclusive);
        assert!(started.elapsed() < std::time::Duration::from_millis(1500));
        // Either "timeout" (connection hung) or a connection-refused
        // error string; both prove the attempt happened once.
        assert!(err == "timeout" || err.contains("connection") || err.contains("refused"));
    }

    /// A terminal 200 must be probed exactly once, even with retries > 0.
    #[tokio::test]
    async fn probe_ok_not_retried() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "choices": [{"message": {"content": "hi"}}]
            })))
            .expect(1)
            .mount(&server)
            .await;
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: server.uri(),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::new();
        let started = std::time::Instant::now();
        let (status, _) = probe_one(&client, &p, "m", 2, ProbeType::Chat, None).await;
        assert_eq!(status, ProbeStatus::Ok);
        assert!(started.elapsed() < std::time::Duration::from_millis(800));
    }

    /// Rate limiting (429) must still retry with backoff.
    #[tokio::test]
    async fn probe_rate_limited_retried() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(
                ResponseTemplate::new(429)
                    .set_body_json(serde_json::json!({"error":{"message":"rate limited"}})),
            )
            .expect(3)
            .mount(&server)
            .await;
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: server.uri(),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::new();
        let (status, _) = probe_one(&client, &p, "m", 2, ProbeType::Chat, None).await;
        assert_eq!(status, ProbeStatus::RateLimited);
    }

    #[tokio::test]
    async fn probe_rate_limited_respects_short_retry_after() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("retry-after", "0")
                    .set_body_json(serde_json::json!({"error":{"message":"rate limited"}})),
            )
            .expect(2)
            .mount(&server)
            .await;
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: server.uri(),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::new();
        let started = std::time::Instant::now();
        let (status, _) = probe_one(&client, &p, "m", 1, ProbeType::Chat, None).await;
        assert_eq!(status, ProbeStatus::RateLimited);
        // Retry-After: 0 é limitado ao mínimo (250 ms) para não martelar.
        assert!(started.elapsed() >= Duration::from_millis(200));
    }

    #[tokio::test]
    async fn probe_rate_limited_with_long_retry_after_does_not_wait() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(
                ResponseTemplate::new(429)
                    .insert_header("retry-after", "60")
                    .set_body_json(serde_json::json!({"error":{"message":"rate limited"}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let p = Provider {
            kind: ProviderKind::OpenAi,
            base_url: server.uri(),
            api_key: "test-key".to_string(),
        };
        let client = reqwest::Client::new();
        let started = std::time::Instant::now();
        let (status, _) = probe_one(&client, &p, "m", 2, ProbeType::Chat, None).await;
        assert_eq!(status, ProbeStatus::RateLimited);
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn parse_retry_after_seconds_and_http_date() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(reqwest::header::RETRY_AFTER, "3".parse().unwrap());
        assert_eq!(parse_retry_after(&headers), Some(Duration::from_secs(3)));

        let when = chrono::Utc::now() + chrono::Duration::seconds(5);
        let date = when.format("%a, %d %b %Y %H:%M:%S GMT").to_string();
        headers.insert(reqwest::header::RETRY_AFTER, date.parse().unwrap());
        let parsed = parse_retry_after(&headers).unwrap();
        assert!(parsed >= Duration::from_secs(3) && parsed <= Duration::from_secs(6));

        headers.insert(reqwest::header::RETRY_AFTER, "not-a-date".parse().unwrap());
        assert_eq!(parse_retry_after(&headers), None);
    }

    #[tokio::test]
    async fn rate_gate_waits_for_cooldown() {
        let gate = RateGate::new();
        // sem cooldown não bloqueia
        gate.wait().await;
        gate.defer(Duration::from_millis(120));
        let started = std::time::Instant::now();
        gate.wait().await;
        assert!(started.elapsed() >= Duration::from_millis(100));
        // um defer mais curto não encurta o cooldown existente
        gate.defer(Duration::from_millis(150));
        gate.defer(Duration::from_millis(10));
        let started = std::time::Instant::now();
        gate.wait().await;
        assert!(started.elapsed() >= Duration::from_millis(80));
    }
}
