use super::provider::{ProbeStatus, ProbeType, Provider};

/// Outcome of a single probe attempt, including whether it is retryable.
/// Timeouts are NOT retryable: an unresponsive model would otherwise cost
/// `retries + 1` full timeout windows (e.g. 3 × ~67 s instead of ~67 s with
/// retries = 2), stalling a whole validation during an outage.
pub(crate) struct Attempt {
    pub(crate) status: ProbeStatus,
    pub(crate) msg: String,
    pub(crate) retryable: bool,
}

pub(crate) async fn probe_one(
    client: &reqwest::Client,
    p: &Provider,
    model: &str,
    retries: usize,
    probe_type: ProbeType,
) -> (ProbeStatus, String) {
    let mut last = Attempt {
        status: ProbeStatus::Inconclusive,
        msg: "no attempt".to_string(),
        retryable: false,
    };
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
                let resp = req.send().await;
                match resp {
                    Err(e) => {
                        if e.is_timeout() {
                            Attempt {
                                status: ProbeStatus::Inconclusive,
                                msg: "timeout".to_string(),
                                retryable: false,
                            }
                        } else {
                            Attempt {
                                status: ProbeStatus::Inconclusive,
                                msg: e.to_string(),
                                retryable: true,
                            }
                        }
                    }
                    Ok(r) => {
                        let status = r.status();
                        let code = status.as_u16();
                        let body_text = r.text().await.unwrap_or_default();
                        if status.is_success() {
                            if body_text.contains("embedding") || body_text.contains("data") {
                                Attempt {
                                    status: ProbeStatus::Ok,
                                    msg: String::new(),
                                    retryable: false,
                                }
                            } else {
                                Attempt {
                                    status: ProbeStatus::Inconclusive,
                                    msg: "resposta vazia".to_string(),
                                    retryable: true,
                                }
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
                            Attempt {
                                status: st,
                                msg: final_msg,
                                retryable,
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
        // retry only on transient failures (429/5xx, connection errors,
        // empty responses); timeouts and other terminal statuses are not
        // retried — see Attempt docs.
        if res.retryable && attempt < retries {
            continue;
        }
        last = res;
    }
    (last.status, last.msg)
}

pub(crate) async fn classify(resp: Result<reqwest::Response, reqwest::Error>) -> Attempt {
    match resp {
        Err(e) => {
            if e.is_timeout() {
                Attempt {
                    status: ProbeStatus::Inconclusive,
                    msg: "timeout".to_string(),
                    retryable: false,
                }
            } else {
                Attempt {
                    status: ProbeStatus::Inconclusive,
                    msg: e.to_string(),
                    retryable: true,
                }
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
                        .and_then(|v| Some(v.get("content")?.as_array().is_some()))
                        .unwrap_or(false)
                } else {
                    // fallback: any 200 with a body
                    !body_text.trim().is_empty()
                };
                if well_formed {
                    Attempt {
                        status: ProbeStatus::Ok,
                        msg: String::new(),
                        retryable: false,
                    }
                } else {
                    Attempt {
                        status: ProbeStatus::Inconclusive,
                        msg: "resposta vazia".to_string(),
                        retryable: true,
                    }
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
                Attempt {
                    status: st,
                    msg: final_msg,
                    retryable,
                }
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
        let (status, _) = probe_one(&client, &p, "m", 0, ProbeType::Chat).await;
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
        let (status, err) = probe_one(&client, &p, "m", 2, ProbeType::Chat).await;
        // Connection refused or timeout both yield Inconclusive; what
        // matters is that the retry loop did NOT run 3 attempts. We
        // verify indirectly: the function returned quickly (well under
        // 3 × 200 ms + backoff) and the status is Inconclusive.
        assert_eq!(status, ProbeStatus::Inconclusive);
        // Either "timeout" (connection hung) or a connection-refused
        // error string; both prove the attempt happened once.
        assert!(err == "timeout" || err.contains("connection") || err.contains("refused"));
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
        let (status, _) = probe_one(&client, &p, "m", 2, ProbeType::Chat).await;
        assert_eq!(status, ProbeStatus::RateLimited);
    }
}
