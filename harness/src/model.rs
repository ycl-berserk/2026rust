use std::{
    env, fs,
    path::PathBuf,
    time::{Duration, Instant},
};

use reqwest::{header::CONTENT_TYPE, Client, StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const MODEL: &str = "mimo-v2.6-pro";
pub const COURSE_TIMEOUT: u64 = 300;
const DEFAULT_URL: &str = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1";

#[derive(Clone, Serialize)]
pub struct Message {
    pub role: &'static str,
    pub content: String,
}

pub fn message(role: &'static str, content: impl Into<String>) -> Message {
    Message {
        role,
        content: content.into(),
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Call {
    pub status: String,
    pub detail: Option<String>,
    pub seconds: f64,
    pub finish_reason: Option<String>,
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub reasoning_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
}

impl Call {
    pub fn retryable(&self) -> bool {
        self.detail.as_deref().is_some_and(|detail| {
            self.status == "API_ERROR"
                && (detail.starts_with("HTTP 5") || detail == "transport failure")
        })
    }
}

#[derive(Clone)]
pub struct Model {
    client: Client,
    key: String,
    base: String,
    max_tokens: Option<u32>,
    timeout: u64,
    stream: bool,
}

impl Model {
    pub fn from_env() -> Result<Self, String> {
        let file = env::var_os("HARNESS_CONFIG").filter(|value| !value.is_empty());
        let config = if let Some(file) = file {
            let source = fs::read_to_string(PathBuf::from(file))
                .map_err(|_| "Cannot read HARNESS_CONFIG")?;
            let value: Value = serde_json::from_str(source.trim_start_matches('\u{feff}'))
                .map_err(|_| "Invalid HARNESS_CONFIG JSON")?;
            if !value.is_object() {
                return Err("HARNESS_CONFIG must contain an object".into());
            }
            value
        } else {
            json!({})
        };
        let setting = |name: &str| {
            env::var(name)
                .ok()
                .filter(|text| !text.trim().is_empty())
                .or_else(|| {
                    config.get(name).and_then(|v| match v {
                        Value::String(s) => Some(s.clone()),
                        Value::Number(n) => Some(n.to_string()),
                        _ => None,
                    })
                })
                .map(|s| s.trim().to_owned())
        };
        let mut key = setting("MIMO_API_KEY").unwrap_or_default();
        if key.is_empty() {
            if let Some(file) = setting("MIMO_API_KEY_FILE") {
                key = fs::read_to_string(file)
                    .map_err(|_| "Cannot read MIMO_API_KEY_FILE")?
                    .trim_start_matches('\u{feff}')
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_owned();
            }
        }
        if key.is_empty() {
            return Err("Set MIMO_API_KEY, MIMO_API_KEY_FILE or HARNESS_CONFIG".into());
        }
        let configured = setting("MIMO_BASE_URL").unwrap_or_else(|| DEFAULT_URL.to_owned());
        let base = configured.trim_end_matches('/');
        let base = if Some(base) == DEFAULT_URL.strip_suffix("/v1") {
            DEFAULT_URL
        } else {
            base
        };
        let url = Url::parse(base).map_err(|_| "Invalid MIMO_BASE_URL")?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err("MIMO_BASE_URL must be an HTTP(S) API base URL".into());
        }
        let max_tokens = match setting("MIMO_MAX_TOKENS").as_deref() {
            None | Some("" | "0") => None,
            Some(value) if value.eq_ignore_ascii_case("none") => None,
            Some(value) => Some(
                value
                    .parse()
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or("Invalid MIMO_MAX_TOKENS")?,
            ),
        };
        let timeout = setting("MIMO_HTTP_TIMEOUT_SECS")
            .map_or(Ok(COURSE_TIMEOUT), |s| {
                s.parse::<u64>()
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or("Invalid MIMO_HTTP_TIMEOUT_SECS")
            })?
            .min(COURSE_TIMEOUT);
        let proxy = setting("MIMO_PROXY").filter(|s| !s.is_empty());
        let mut client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy();
        if let Some(proxy) = &proxy {
            client = client.proxy(reqwest::Proxy::all(proxy).map_err(|_| "Invalid MIMO_PROXY")?);
        }
        Ok(Self {
            client: client
                .build()
                .map_err(|_| "Cannot initialize HTTP client")?,
            key,
            base: base.to_owned(),
            max_tokens,
            timeout,
            stream: setting("HARNESS_STREAM").as_deref() != Some("0"),
        })
    }

    pub fn config(&self) -> Value {
        json!({"model":MODEL,"temperature":1,"thinking":"enabled","max_tokens":self.max_tokens,
            "http_timeout":self.timeout,"course_timeout":COURSE_TIMEOUT,"stream":self.stream})
    }

    pub fn timeout_seconds(&self) -> u64 {
        self.timeout
    }

    pub fn max_tokens(&self) -> Option<u32> {
        self.max_tokens
    }

    pub async fn ask(
        &self,
        messages: &[Message],
        deadline: Option<Instant>,
        attempt: Option<u64>,
    ) -> (String, Call) {
        let start = Instant::now();
        let mut timeout = Duration::from_secs(self.timeout);
        let mut exceeded = if self.timeout == COURSE_TIMEOUT {
            "TIMEOUT"
        } else {
            "CLIENT_TIMEOUT"
        };
        if let Some(deadline) = deadline {
            let remaining = deadline.saturating_duration_since(start);
            if remaining < timeout {
                timeout = remaining;
                exceeded = "SOLVE_TIMEOUT";
            }
        }
        if let Some(attempt) = attempt.map(Duration::from_secs) {
            if attempt < timeout {
                timeout = attempt;
                exceeded = "ATTEMPT_TIMEOUT";
            }
        }
        let mut call = Call::default();
        let reply = if timeout.is_zero() {
            call.status = exceeded.into();
            String::new()
        } else {
            match tokio::time::timeout(timeout, self.request(messages, &mut call)).await {
                Ok(Ok(content)) => content,
                Ok(Err(detail)) => {
                    call.status = "API_ERROR".into();
                    call.detail = Some(detail);
                    String::new()
                }
                Err(_) => {
                    call.status = exceeded.into();
                    call.detail = Some(format!(
                        "Request exceeded {:.3} seconds",
                        timeout.as_secs_f64()
                    ));
                    String::new()
                }
            }
        };
        if call.status.is_empty() {
            call.status = match call.finish_reason.as_deref() {
                Some("length") => "TOKEN_TRUNCATED",
                Some(reason) if reason != "stop" => "NO_ANSWER",
                _ if reply.trim().is_empty() => "NO_ANSWER",
                _ => "OK",
            }
            .into();
        }
        call.seconds = start.elapsed().as_secs_f64();
        (
            if call.status == "OK" {
                reply
            } else {
                String::new()
            },
            call,
        )
    }

    async fn request(&self, messages: &[Message], call: &mut Call) -> Result<String, String> {
        let mut body = json!({"model":MODEL,"messages":messages,"temperature":1,
            "thinking":{"type":"enabled"},"stream":self.stream});
        if self.stream {
            body["stream_options"] = json!({"include_usage":true});
        }
        if let Some(limit) = self.max_tokens {
            body["max_tokens"] = json!(limit);
        }
        let mut response = self
            .client
            .post(format!("{}/chat/completions", self.base))
            .bearer_auth(&self.key)
            .json(&body)
            .send()
            .await
            .map_err(|_| "transport failure")?;
        if response.status() != StatusCode::OK {
            return Err(format!("HTTP {}", response.status().as_u16()));
        }
        let streaming_header = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|s| s.starts_with("text/event-stream"));
        let mut buffer = Vec::new();
        let mut output = String::new();
        let mut data = Vec::new();
        let mut streaming = streaming_header;
        while let Some(bytes) = response.chunk().await.map_err(|_| "transport failure")? {
            buffer.extend_from_slice(&bytes);
            if buffer.len() > 8_000_000 || output.len() > 8_000_000 {
                return Err("provider response too large".into());
            }
            streaming |= buffer.starts_with(b"data:")
                || buffer.starts_with(b":")
                || buffer.starts_with(b"event:");
            if !streaming {
                continue;
            }
            let mut consumed = 0;
            while let Some(offset) = buffer[consumed..].iter().position(|b| *b == b'\n') {
                let end = consumed + offset;
                let line = std::str::from_utf8(&buffer[consumed..end])
                    .map_err(|_| "invalid SSE encoding")?
                    .trim_end_matches('\r');
                consumed = end + 1;
                if let Some(value) = line.strip_prefix("data:") {
                    data.push(value.trim_start().to_owned());
                } else if line.is_empty() && !data.is_empty() {
                    let event = data.join("\n");
                    data.clear();
                    if event == "[DONE]" {
                        return Ok(output);
                    }
                    append_event(
                        serde_json::from_str(&event).map_err(|_| "invalid SSE JSON")?,
                        call,
                        &mut output,
                    )?;
                }
            }
            buffer.drain(..consumed);
        }
        if !streaming {
            append_event(
                serde_json::from_slice(&buffer).map_err(|_| "invalid provider JSON")?,
                call,
                &mut output,
            )?;
        } else {
            if let Ok(tail) = std::str::from_utf8(&buffer) {
                if let Some(value) = tail.trim_end_matches('\r').strip_prefix("data:") {
                    data.push(value.trim_start().to_owned());
                }
            }
            if !data.is_empty() {
                let event = data.join("\n");
                if event == "[DONE]" {
                    return Ok(output);
                }
                append_event(
                    serde_json::from_str(&event).map_err(|_| "invalid SSE JSON")?,
                    call,
                    &mut output,
                )?;
            }
            if call.finish_reason.is_none() {
                return Err("SSE ended without a completion marker".into());
            }
        }
        Ok(output)
    }
}

fn append_event(value: Value, call: &mut Call, output: &mut String) -> Result<(), String> {
    if !value["error"].is_null() {
        return Err("provider returned an error event".into());
    }
    let usage = &value["usage"];
    call.prompt_tokens = usage["prompt_tokens"].as_u64().or(call.prompt_tokens);
    call.completion_tokens = usage["completion_tokens"]
        .as_u64()
        .or(call.completion_tokens);
    call.reasoning_tokens = usage["completion_tokens_details"]["reasoning_tokens"]
        .as_u64()
        .or(call.reasoning_tokens);
    call.total_tokens = usage["total_tokens"].as_u64().or(call.total_tokens);
    let choice = &value["choices"][0];
    if let Some(reason) = choice["finish_reason"].as_str() {
        call.finish_reason = Some(reason.into());
    }
    if let Some(content) = choice["delta"]["content"]
        .as_str()
        .or_else(|| choice["message"]["content"].as_str())
    {
        output.push_str(content);
    }
    Ok(())
}
