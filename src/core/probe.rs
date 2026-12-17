use super::provider::{ProbeStatus, ProbeType, Provider};

pub(crate) async fn probe_one(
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

pub(crate) async fn classify(
    resp: Result<reqwest::Response, reqwest::Error>,
) -> (ProbeStatus, String) {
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
                        .and_then(|v| Some(v.get("content")?.as_array().is_some()))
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
}
