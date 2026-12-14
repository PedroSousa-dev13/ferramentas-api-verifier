use super::provider::{ModelsResponse, Provider};

/// Busca a lista de modelos do provider (`GET {base_url}/models`).
pub(crate) async fn fetch_models_list(p: &Provider) -> Result<Vec<String>, String> {
    let url = format!("{}/models", p.base_url.trim_end_matches('/'));
    let client = reqwest::Client::new();
    let mut req = client.get(&url);
    if p.kind.is_anthropic() {
        req = req
            .header("x-api-key", &p.api_key)
            .header("anthropic-version", "2023-06-01");
    } else {
        req = req.bearer_auth(&p.api_key);
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let body: ModelsResponse = resp.json().await.map_err(|e| e.to_string())?;
    Ok(body.data.into_iter().map(|m| m.id).collect())
}
