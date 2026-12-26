use reqwest::{redirect::Policy, Client, Url};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

const ALL_EFFORTS: &[&str] = &["none", "minimal", "low", "medium", "high", "xhigh", "max"];
const EFFORTS_WITH_MAX: &[&str] = &["low", "medium", "high", "xhigh", "max"];
const EFFORTS_WITH_NONE_AND_MAX: &[&str] = &["none", "low", "medium", "high", "xhigh", "max"];
const EFFORTS_WITH_NONE: &[&str] = &["none", "low", "medium", "high", "xhigh"];
const DEEPSEEK_EFFORTS: &[&str] = &["none", "low", "high", "max"];

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelCapabilities {
    effort_levels: Vec<String>,
    default_effort: Option<String>,
    temperature_max: Option<f32>,
    temperature_without_reasoning: bool,
}

impl ModelCapabilities {
    fn from_levels(levels: &[&str], default: &str) -> Self {
        Self {
            effort_levels: levels.iter().map(|level| (*level).to_string()).collect(),
            default_effort: Some(default.to_string()),
            ..Self::default()
        }
    }

    fn with_temperature(mut self, max: f32, without_reasoning: bool) -> Self {
        self.temperature_max = Some(max);
        self.temperature_without_reasoning = without_reasoning;
        self
    }

    fn allows_temperature(&self, effort: Option<&str>) -> bool {
        self.temperature_max.is_some()
            && (!self.temperature_without_reasoning
                || effort.or(self.default_effort.as_deref()) == Some("none"))
    }
}

fn api_url(base_url: &str, endpoint: &str) -> Result<Url, String> {
    let mut url = Url::parse(base_url.trim()).map_err(|_| "Некорректный URL API.".to_string())?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err("Некорректный URL API.".into());
    }
    let path = url.path().trim_end_matches('/');
    let path = path.strip_suffix("/chat/completions").unwrap_or(path);
    let path = match (url.host_str(), path) {
        (Some("api.openai.com" | "api.anthropic.com"), "") => "/v1",
        (Some("openrouter.ai"), "") => "/api/v1",
        _ => path,
    };
    url.set_path(&format!("{path}/{endpoint}"));
    Ok(url)
}

fn model_family(model: &str) -> &str {
    // OpenAI snapshots ending in a date share their documented family settings.
    if let Some(split) = model.len().checked_sub(11) {
        let suffix = &model.as_bytes()[split..];
        if suffix.iter().enumerate().all(|(index, byte)| match index {
            0 | 5 | 8 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        }) {
            return &model[..split];
        }
    }
    model
}

fn documented_capabilities(host: &str, model: &str) -> Option<ModelCapabilities> {
    let levels = ModelCapabilities::from_levels;
    let capabilities = match host {
        // OpenAI's /models does not expose per-model parameter metadata.
        // https://developers.openai.com/api/docs/models
        // https://developers.openai.com/api/docs/guides/deployment-checklist
        "api.openai.com" => match model_family(model) {
            "gpt-6.2-astra" | "gpt-6.2-sol" | "gpt-6.1-sol" | "gpt-6-astra" => {
                levels(EFFORTS_WITH_MAX, "medium")
            }
            "gpt-6.1-terra" | "gpt-6-sol" | "gpt-6-luna" | "gpt-5.6" | "gpt-5.6-sol"
            | "gpt-5.6-terra" | "gpt-5.6-luna" => {
                levels(EFFORTS_WITH_NONE_AND_MAX, "medium").with_temperature(2.0, true)
            }
            "gpt-5.5" => levels(EFFORTS_WITH_NONE, "medium").with_temperature(2.0, true),
            "gpt-5.4" | "gpt-5.4-mini" | "gpt-5.4-nano" | "gpt-5.2" => {
                levels(EFFORTS_WITH_NONE, "none").with_temperature(2.0, true)
            }
            "gpt-5.1" => {
                levels(&["none", "low", "medium", "high"], "none").with_temperature(2.0, true)
            }
            "gpt-5" | "gpt-5-mini" | "gpt-5-nano" => {
                levels(&["minimal", "low", "medium", "high"], "medium")
            }
            "gpt-4o" | "gpt-4o-mini" | "gpt-4.1" | "gpt-4.1-mini" | "gpt-4.1-nano"
            | "gpt-4-turbo" | "gpt-4" | "gpt-3.5-turbo" => {
                ModelCapabilities::default().with_temperature(2.0, false)
            }
            _ => return None,
        },
        // https://api-docs.deepseek.com/api/create-chat-completion/
        "api.deepseek.com" => match model {
            "deepseek-flash" => levels(DEEPSEEK_EFFORTS, "high"),
            "deepseek-v4-pro" => levels(DEEPSEEK_EFFORTS, "high").with_temperature(2.0, true),
            _ => return None,
        },
        // Native Claude capability flags do not apply to its OpenAI-compatible endpoint.
        // https://platform.claude.com/docs/en/cli-sdks-libraries/libraries/openai-sdk
        "api.anthropic.com" => match model_family(model) {
            "claude-opus-4-6" | "claude-sonnet-4-6" | "claude-opus-4-5" | "claude-sonnet-4-5"
            | "claude-haiku-4-5" => ModelCapabilities::default().with_temperature(1.0, false),
            _ => ModelCapabilities::default(),
        },
        _ => return None,
    };
    Some(capabilities)
}

fn advertised_capabilities(model: &Value, openrouter: bool) -> Option<ModelCapabilities> {
    let parameters = model.get("supported_parameters").and_then(Value::as_array);
    let reasoning = model.get("reasoning").and_then(Value::as_object);
    if parameters.is_none() && reasoning.is_none() {
        return None;
    }
    let model_id = model.get("id").and_then(Value::as_str).unwrap_or_default();
    let mut capabilities = ModelCapabilities::default();
    if let Some(reasoning) = reasoning {
        let mandatory = reasoning
            .get("mandatory")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let mut add_level = |level: &str| {
            if !level.is_empty()
                && !(mandatory && level == "none")
                && !capabilities
                    .effort_levels
                    .iter()
                    .any(|saved| saved == level)
            {
                capabilities.effort_levels.push(level.to_string());
            }
        };
        match reasoning.get("supported_efforts") {
            Some(Value::Array(levels)) => {
                levels.iter().filter_map(Value::as_str).for_each(add_level)
            }
            Some(Value::Null) if openrouter => {
                ALL_EFFORTS.iter().for_each(|level| add_level(level))
            }
            _ => {}
        }
        capabilities.default_effort =
            if reasoning.get("default_enabled") == Some(&Value::Bool(false)) && !mandatory {
                Some("none".to_string())
            } else {
                reasoning
                    .get("default_effort")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            };
    }
    if parameters.is_some_and(|params| {
        params
            .iter()
            .any(|param| param.as_str() == Some("temperature"))
    }) {
        let depends_on_effort = openrouter
            && !capabilities.effort_levels.is_empty()
            && (model_id.starts_with("openai/") || model_id.starts_with("deepseek/"));
        capabilities = capabilities.with_temperature(2.0, depends_on_effort);
    }
    Some(capabilities)
}

#[tauri::command]
pub(crate) async fn llm_api_capabilities(
    base_url: String,
    model: String,
    authenticate: bool,
) -> Result<Option<ModelCapabilities>, String> {
    let mut url = api_url(&base_url, "models")?;
    let host = url.host_str().unwrap_or_default();
    let model = model.trim();
    if model.is_empty() {
        return Ok(None);
    }
    if let Some(capabilities) = documented_capabilities(host, model) {
        return Ok(Some(capabilities));
    }

    let openrouter = host == "openrouter.ai";
    if openrouter {
        // Routing aliases have no single model whose settings we can advertise.
        if model.starts_with("openrouter/") {
            return Ok(None);
        }
        url.query_pairs_mut().append_pair("q", model);
    }
    let client = Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(Policy::none())
        .build()
        .map_err(|_| "Не удалось создать HTTP-клиент.".to_string())?;
    let mut request = client.get(url.clone());
    if authenticate && !openrouter {
        if let Some(key) = crate::api_keys::for_request(&url)? {
            request = request.bearer_auth(key);
        }
    }
    let catalog: Value = request
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .map_err(|_| "Не удалось получить настройки модели.".to_string())?
        .json()
        .await
        .map_err(|_| "Некорректный ответ API моделей.".to_string())?;
    let settings = catalog
        .get("data")
        .and_then(Value::as_array)
        .and_then(|models| {
            models
                .iter()
                .find(|entry| entry.get("id").and_then(Value::as_str) == Some(model))
        })
        .and_then(|entry| advertised_capabilities(entry, openrouter));
    Ok(settings)
}

fn chat_body(
    url: &Url,
    model: &str,
    system: &str,
    user: &str,
    mut temperature: Option<f32>,
    mut reasoning_effort: Option<&str>,
) -> Value {
    let host = url.host_str().unwrap_or_default();
    if let Some(capabilities) = documented_capabilities(host, model) {
        reasoning_effort = reasoning_effort.filter(|level| {
            capabilities
                .effort_levels
                .iter()
                .any(|allowed| allowed == level)
        });
        temperature = temperature.filter(|value| {
            capabilities.allows_temperature(reasoning_effort)
                && capabilities
                    .temperature_max
                    .is_some_and(|max| (0.0..=max).contains(value))
        });
    }

    let mut body = json!({
        "model": model,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ]
    });
    if let Some(temperature) = temperature.filter(|value| (0.0..=2.0).contains(value)) {
        body["temperature"] = json!(temperature);
    }
    if host == "openrouter.ai" {
        if let Some(effort) = reasoning_effort {
            body["reasoning"] = json!({"effort": effort});
        }
        if body.get("temperature").is_some() || reasoning_effort.is_some() {
            body["provider"] = json!({"require_parameters": true});
        }
    } else if let Some(effort) = reasoning_effort {
        body["reasoning_effort"] = json!(effort);
    }
    body
}

fn ollama_url(base: &str) -> Result<Url, String> {
    let mut url = Url::parse(base.trim()).map_err(|_| "Invalid Ollama URL")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Invalid Ollama URL".into());
    }
    let path = url.path().trim_end_matches('/');
    url.set_path(&format!("{path}/api/generate"));
    Ok(url)
}

#[tauri::command]
pub(crate) async fn ollama_generate(
    base_url: String,
    model: String,
    system: String,
    prompt: String,
    temperature: f64,
) -> Result<String, String> {
    let url = ollama_url(&base_url)?;
    let response = Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?
        .post(url)
        .json(&json!({
            "model": model, "system": system, "prompt": prompt, "stream": false,
            "options": { "num_predict": -1, "num_ctx": 8192, "temperature": temperature }
        }))
        .send()
        .await
        .map_err(|e| e.without_url().to_string())?;
    if !response.status().is_success() {
        return Err(format!("Ollama HTTP {}", response.status()));
    }
    let data: Value = response.json().await.map_err(|e| e.without_url().to_string())?;
    data["response"].as_str().map(str::to_owned).ok_or_else(|| "Invalid Ollama response".into())
}

#[tauri::command]
pub(crate) async fn llm_chat_request(
    base_url: String,
    model: String,
    system: String,
    user: String,
    temperature: Option<f32>,
    reasoning_effort: Option<String>,
) -> Result<String, String> {
    let url = api_url(&base_url, "chat/completions")?;
    let body = chat_body(
        &url,
        model.trim(),
        &system,
        &user,
        temperature,
        reasoning_effort.as_deref(),
    );
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;
    let mut request = client.post(url.clone()).json(&body);
    if let Some(key) = crate::api_keys::for_request(&url)? {
        request = request.bearer_auth(key);
    }
    let response = request
        .send()
        .await
        .map_err(|e| format!("Сетевая ошибка: {e}"))?;
    let status = response.status();
    let text = response.text().await.map_err(|e| e.to_string())?;
    let response: Value = serde_json::from_str(&text).map_err(|_| {
        let preview: String = text.chars().take(300).collect();
        format!("Некорректный ответ API (HTTP {status}): {preview}")
    })?;
    if let Some(error) = response.get("error") {
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("неизвестная ошибка API");
        return Err(format!("API: {message}"));
    }
    response
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("Ответ без choices[0].message.content (HTTP {status})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ollama_endpoint_preserves_server_and_path() {
        for base in ["http://localhost:11434", "https://example.org/ollama"] {
            let url = ollama_url(&format!("{base}/")).unwrap();
            assert_eq!(url.as_str(), format!("{base}/api/generate"));
        }
        for invalid in ["file:///tmp", "http://user:pass@localhost", "http://localhost/?q=1"] {
            assert!(ollama_url(invalid).is_err());
        }
    }

    #[test]
    fn openai_temperature_follows_effective_effort() {
        let url = api_url("https://api.openai.com/v1/", "chat/completions").unwrap();
        let model = "gpt-5.4-2026-03-05";
        let default = chat_body(&url, model, "system", "user", Some(0.0), None);
        assert_eq!(default["temperature"], json!(0.0));
        assert!(default.get("reasoning_effort").is_none());

        let high = chat_body(&url, model, "system", "user", Some(0.5), Some("high"));
        assert!(high.get("temperature").is_none());
        assert_eq!(high["reasoning_effort"], "high");

        let mandatory = chat_body(
            &url,
            "gpt-6.2-astra",
            "system",
            "user",
            Some(0.5),
            Some("none"),
        );
        assert!(mandatory.get("temperature").is_none());
        assert!(mandatory.get("reasoning_effort").is_none());
    }

    #[test]
    fn deepseek_pro_only_accepts_temperature_without_thinking() {
        let url = api_url("https://api.deepseek.com", "chat/completions").unwrap();
        let enabled = chat_body(&url, "deepseek-v4-pro", "system", "user", Some(0.5), None);
        assert!(enabled.get("temperature").is_none());

        let disabled = chat_body(
            &url,
            "deepseek-v4-pro",
            "system",
            "user",
            Some(0.5),
            Some("none"),
        );
        assert_eq!(disabled["temperature"], json!(0.5));
        assert_eq!(disabled["reasoning_effort"], "none");

        let flash = chat_body(
            &url,
            "deepseek-flash",
            "system",
            "user",
            Some(0.5),
            Some("none"),
        );
        assert!(flash.get("temperature").is_none());
        assert_eq!(flash["reasoning_effort"], "none");
    }

    #[test]
    fn router_requires_support_for_parameters_the_user_sends() {
        let url = api_url(
            "https://openrouter.ai/api/v1/chat/completions/",
            "chat/completions",
        )
        .unwrap();
        assert_eq!(url.path(), "/api/v1/chat/completions");
        let defaults = chat_body(&url, "fixture/model", "system", "user", None, None);
        assert!(defaults.get("provider").is_none());
        assert!(defaults.get("reasoning").is_none());
        assert!(defaults.get("temperature").is_none());

        let explicit = chat_body(
            &url,
            "fixture/model",
            "system",
            "user",
            Some(0.5),
            Some("high"),
        );
        assert_eq!(explicit["provider"]["require_parameters"], true);
        assert_eq!(explicit["reasoning"]["effort"], "high");
        assert!(explicit.get("reasoning_effort").is_none());
    }

    #[test]
    fn catalog_distinguishes_missing_and_all_effort_levels() {
        let catalog = json!({
            "id": "google/fixture",
            "supported_parameters": ["temperature"],
            "reasoning": {"supported_efforts": null, "default_effort": "high", "mandatory": true}
        });
        let router = advertised_capabilities(&catalog, true).unwrap();
        assert!(!router.effort_levels.iter().any(|level| level == "none"));
        assert!(router.effort_levels.iter().any(|level| level == "max"));
        assert!(router.allows_temperature(Some("high")));
        assert!(advertised_capabilities(&catalog, false)
            .unwrap()
            .effort_levels
            .is_empty());
        assert!(advertised_capabilities(&json!({"id": "fixture"}), false).is_none());
    }
}
