//! Runtime drives an OpenAI-compatible local inference server directly. No
//! agent executable, vendor session, ambient proxy or hosted fallback.

use super::{Action, DEFINITIONS, INSTRUCTIONS, MAX_INPUT, MAX_OUTPUT};
use crate::client::types::EndSession;
use anyhow::{Context, Result, ensure};
use reqwest::{Client, RequestBuilder, Url, header, redirect};
use serde_json::{Value, json};
use std::{net::IpAddr, time::Duration};

pub(super) struct Native {
    http: Client,
    endpoint: String,
}

fn endpoint(url: &str) -> Result<String> {
    let base = Url::parse(url).map_err(|_| anyhow::anyhow!("Invalid local inference URL"))?;
    let host = base.host_str().unwrap_or("").trim_matches(['[', ']']);
    ensure!(
        matches!(base.scheme(), "http" | "https")
            && host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
            && base.username().is_empty()
            && base.password().is_none()
            && base.query().is_none()
            && base.fragment().is_none(),
        "Use an HTTP(S) loopback IP for AWF808 Native, without credentials, query or fragment"
    );
    Ok(base.as_str().trim_end_matches('/').to_owned())
}

async fn response(request: RequestBuilder) -> Result<Value> {
    let mut reply = request.send().await.map_err(|_| anyhow::anyhow!("Cannot reach the local model server"))?;
    ensure!(reply.status().is_success(), "Local model server returned HTTP {}", reply.status().as_u16());
    let mut bytes = Vec::new();
    while let Some(chunk) = reply.chunk().await.context("Read the model response")? {
        ensure!(bytes.len() + chunk.len() <= MAX_OUTPUT, "Local model response too large");
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| anyhow::anyhow!("Invalid local model response"))
}

impl Native {
    pub(super) async fn connect(url: &str, model: &str, key: Option<&str>) -> Result<Self> {
        let endpoint = endpoint(url)?;
        let mut headers = header::HeaderMap::new();
        if let Some(key) = key {
            let mut value = header::HeaderValue::from_str(&format!("Bearer {key}"))?;
            value.set_sensitive(true);
            headers.insert(header::AUTHORIZATION, value);
        }
        let http =
            Client::builder().no_proxy().redirect(redirect::Policy::none()).timeout(Duration::from_secs(120)).default_headers(headers).build()?;
        let models = response(http.get(format!("{endpoint}/models"))).await?;
        ensure!(
            models["data"].as_array().is_some_and(|rows| rows.iter().any(|row| row["id"] == model)),
            "The local server does not list the configured model"
        );
        Ok(Self { http, endpoint })
    }

    pub(super) async fn next(&self, model: &str, conversation: &Value, end: &mut EndSession) -> Result<Action> {
        let tools: Vec<_> = DEFINITIONS
            .iter()
            .map(|d| {
                json!({"type":"function", "function":{
                    "name":d["name"], "description":d["description"], "parameters":d["inputSchema"]
                }})
            })
            .collect();
        let request = json!({"model":model, "stream":false, "tools":tools, "tool_choice":"required", "parallel_tool_calls":false,
            "messages":[{"role":"system","content":INSTRUCTIONS},{"role":"user","content":conversation.to_string()}]});
        ensure!(request.to_string().len() <= MAX_INPUT, "Native request too large");
        let result = response(self.http.post(format!("{}/chat/completions", self.endpoint)).json(&request)).await?;
        let action = action(&result, model)?;
        if let Some(usage) = result["usage"].as_object() {
            let totals = end.usage.get_or_insert_with(|| json!({}));
            for name in ["prompt_tokens", "completion_tokens", "total_tokens"] {
                if let Some(value) = usage.get(name).and_then(Value::as_u64) {
                    totals[name] = json!(totals[name].as_u64().unwrap_or_default().saturating_add(value));
                }
            }
        }
        Ok(action)
    }
}

fn action(result: &Value, model: &str) -> Result<Action> {
    ensure!(result["model"] == model, "Local inference returned a different model");
    ensure!(result["choices"].as_array().is_some_and(|c| c.len() == 1), "Expected one model choice");
    let choice = &result["choices"][0];
    let calls = &choice["message"]["tool_calls"];
    ensure!(
        choice["finish_reason"] == "tool_calls" && calls.as_array().is_some_and(|c| c.len() == 1) && calls[0]["type"] == "function",
        "Expected one complete native tool call"
    );
    let call = &calls[0]["function"];
    Ok(Action {
        tool: call["name"].as_str().context("Missing function name")?.into(),
        arguments: serde_json::from_str(call["arguments"].as_str().context("Missing arguments")?)
            .map_err(|_| anyhow::anyhow!("Invalid function arguments"))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_loopback_endpoints() {
        for url in ["http://127.0.0.1:11434/v1", "http://[::1]:9090/v1/"] {
            assert!(endpoint(url).is_ok());
        }
        for url in ["http://localhost:8080", "https://example.test", "http://user@127.0.0.1", "http://127.0.0.1/?token=x", "file:///tmp"] {
            assert!(endpoint(url).is_err());
        }
    }

    #[test]
    fn no_fallback_parallel_or_incomplete_call() {
        let call = json!({"type":"function","function":{"name":"get_tasks","arguments":"{}"}});
        let mut result = json!({"model":"local","choices":[{"finish_reason":"tool_calls","message":{"tool_calls":[call]}}]});
        assert_eq!(action(&result, "local").unwrap().tool, "get_tasks");
        assert!(action(&result, "other").is_err());
        result["choices"][0]["finish_reason"] = json!("length");
        assert!(action(&result, "local").is_err());
        result["choices"][0]["finish_reason"] = json!("tool_calls");
        result["choices"][0]["message"]["tool_calls"] = json!([call, call]);
        assert!(action(&result, "local").is_err());
    }
}
