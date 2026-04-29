use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpRequestPayload {
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpResponsePayload {
    pub status: u16,
    pub status_text: String,
    pub headers: Vec<HttpHeaderPair>,
    pub body: String,
    pub elapsed_ms: u128,
}

#[derive(Debug, Serialize)]
pub struct HttpHeaderPair {
    pub name: String,
    pub value: String,
}

#[tauri::command]
pub async fn make_http_request(payload: HttpRequestPayload) -> Result<HttpResponsePayload, String> {
    let url = payload.url.trim();
    if url.is_empty() {
        return Err("URL is required".into());
    }

    let method = reqwest::Method::from_bytes(payload.method.as_bytes())
        .map_err(|e| format!("Invalid HTTP method: {e}"))?;

    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(|e| e.to_string())?;

    let mut req = client.request(method, url);

    for (k, v) in payload.headers {
        if !k.trim().is_empty() {
            req = req.header(k, v);
        }
    }

    if let Some(body) = payload.body {
        if !body.is_empty() {
            req = req.body(body);
        }
    }

    let started = Instant::now();
    let response = req.send().await.map_err(|e| e.to_string())?;
    let elapsed_ms = started.elapsed().as_millis();

    let status = response.status();
    let status_u16 = status.as_u16();
    let status_text = status
        .canonical_reason()
        .unwrap_or("")
        .to_string();

    let mut header_pairs: Vec<HttpHeaderPair> = Vec::new();
    for (name, value) in response.headers().iter() {
        let value_str = value.to_str().unwrap_or("<binary>");
        header_pairs.push(HttpHeaderPair {
            name: name.as_str().to_string(),
            value: value_str.to_string(),
        });
    }

    let body = response.text().await.map_err(|e| e.to_string())?;

    Ok(HttpResponsePayload {
        status: status_u16,
        status_text,
        headers: header_pairs,
        body,
        elapsed_ms,
    })
}
