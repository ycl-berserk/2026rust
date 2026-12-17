use std::{
    collections::BTreeMap,
    env, fs,
    path::PathBuf,
    time::{Duration, Instant},
};

use reqwest::{header::CONTENT_TYPE, Client, StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const MODEL: &str = "mimo-v2.6-pro";
const UPSTREAM_IDLE: &str = "upstream produced no response data within the idle limit";
const REASONING_ONLY: &str =
    "candidate request produced only reasoning within the first-response window";
pub const COURSE_TIMEOUT: u64 = 300;
pub const MAX_COMPLETION_TOKENS: u32 = 131_072;
const DEFAULT_URL: &str = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1";

#[derive(Clone, Serialize)]
pub struct Message {
    pub role: &'static str,
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_content: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

pub fn message(role: &'static str, content: impl Into<String>) -> Message {
    Message {
        role,
        content: Some(content.into()),
        reasoning_content: None,
        tool_calls: Vec::new(),
        tool_call_id: None,
    }
}

#[derive(Clone, Default, Serialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: ToolFunction,
}

#[derive(Clone, Default, Serialize)]
pub struct ToolFunction {
    pub name: String,
    pub arguments: String,
}

#[derive(Default)]
pub struct Reply {
    pub content: Option<String>,
    reasoning: Option<String>,
    pub tool_calls: BTreeMap<usize, ToolCall>,
}

impl Reply {
    pub fn text(&self) -> &str {
        self.content.as_deref().unwrap_or_default()
    }

    pub fn assistant(self) -> Message {
        Message {
            role: "assistant",
            content: self.content,
            reasoning_content: self.reasoning,
            tool_calls: self.tool_calls.into_values().collect(),
            tool_call_id: None,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Call {
    pub status: String,
    pub detail: Option<String>,
    pub seconds: f64,
    pub finish_reason: Option<String>,
    pub http_headers_seconds: Option<f64>,
    pub response_bytes: Option<u64>,
    pub streamed_reasoning_bytes: Option<usize>,
    pub streamed_answer_bytes: Option<usize>,
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub reasoning_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
}

impl Call {
    pub fn retryable(&self) -> bool {
        matches!(self.status.as_str(), "UPSTREAM_IDLE" | "REASONING_ONLY")
            || self.detail.as_deref().is_some_and(|detail| {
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
    completion_token_field: &'static str,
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
        let official = setting("MIMO_MAX_COMPLETION_TOKENS");
        let completion_token_field = if official.is_some() {
            "max_completion_tokens"
        } else {
            "max_tokens"
        };
        let configured_limit = official.or_else(|| setting("MIMO_MAX_TOKENS"));
        let max_tokens = match configured_limit.as_deref() {
            None | Some("" | "0") => None,
            Some(value) if value.eq_ignore_ascii_case("none") => None,
            Some(value) => Some(
                value
                    .parse()
                    .ok()
                    .filter(|n| (1..=MAX_COMPLETION_TOKENS).contains(n))
                    .ok_or("MiMo completion token limit must be in 1..=131072, or none")?,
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
            completion_token_field,
            timeout,
            stream: setting("HARNESS_STREAM").as_deref() != Some("0"),
        })
    }

    pub fn config(&self) -> Value {
        json!({"model":MODEL,"temperature":1,"thinking":"enabled","max_tokens":self.max_tokens,
            "completion_token_field":self.completion_token_field,"provider_default_completion_limit":MAX_COMPLETION_TOKENS,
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
    ) -> (Reply, Call) {
        self.ask_with_tools(messages, deadline, attempt, false, None, None)
            .await
    }

    pub async fn ask_with_tools(
        &self,
        messages: &[Message],
        deadline: Option<Instant>,
        attempt: Option<u64>,
        tools: bool,
        idle: Option<Duration>,
        reasoning_window: Option<Duration>,
    ) -> (Reply, Call) {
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
            Reply::default()
        } else {
            let idle = idle.filter(|_| self.stream);
            match tokio::time::timeout(
                timeout,
                self.request(messages, &mut call, tools, idle, reasoning_window),
            )
            .await
            {
                Ok(Ok(content)) => content,
                Ok(Err(detail)) => {
                    call.status = match detail.as_str() {
                        UPSTREAM_IDLE => "UPSTREAM_IDLE",
                        REASONING_ONLY => "REASONING_ONLY",
                        _ => "API_ERROR",
                    }
                    .into();
                    call.detail = Some(detail);
                    Reply::default()
                }
                Err(_) => {
                    call.status = exceeded.into();
                    call.detail = Some(format!(
                        "Request exceeded {:.3} seconds",
                        timeout.as_secs_f64()
                    ));
                    Reply::default()
                }
            }
        };
        if call.status.is_empty() {
            call.status = match call.finish_reason.as_deref() {
                Some("length") => "TOKEN_TRUNCATED",
                Some("tool_calls") if tools && !reply.tool_calls.is_empty() => "OK",
                Some("tool_calls")
                    if reply.tool_calls.is_empty() && !reply.text().trim().is_empty() =>
                {
                    "OK"
                }
                Some(reason) if reason != "stop" => "NO_ANSWER",
                _ if tools && !reply.tool_calls.is_empty() => "OK",
                _ if reply.text().trim().is_empty() => "NO_ANSWER",
                _ => "OK",
            }
            .into();
        }
        call.seconds = start.elapsed().as_secs_f64();
        (
            if call.status == "OK" {
                reply
            } else {
                Reply::default()
            },
            call,
        )
    }

    async fn request(
        &self,
        messages: &[Message],
        call: &mut Call,
        tools: bool,
        idle: Option<Duration>,
        reasoning_window: Option<Duration>,
    ) -> Result<Reply, String> {
        let mut body = json!({"model":MODEL,"messages":messages,"temperature":1,
            "thinking":{"type":"enabled"},"stream":self.stream});
        if self.stream {
            body["stream_options"] = json!({"include_usage":true});
        }
        if let Some(limit) = self.max_tokens {
            body[self.completion_token_field] = json!(limit);
        }
        if tools {
            body["tools"] = json!([{
                "type":"function",
                "function":{
                    "name":"exec",
                    "description":"Run a local Cargo compile check or the available independent/public tests in this task's temporary crate. Final answers are sent as Rust source in content.",
                    "parameters":{
                        "type":"object","properties":{
                            "operation":{"type":"string","enum":["cargo_check","cargo_test"]},
                            "source":{"type":"string","description":"Complete candidate src/lib.rs"}
                        },"required":["operation","source"],"additionalProperties":false
                    }
                }
            }]);
        }
        let started = Instant::now();
        call.response_bytes = Some(0);
        let mut response = inbound(
            idle,
            self.client
                .post(format!("{}/chat/completions", self.base))
                .bearer_auth(&self.key)
                .json(&body)
                .send(),
        )
        .await?;
        call.http_headers_seconds = Some(started.elapsed().as_secs_f64());
        if response.status() != StatusCode::OK {
            return Err(format!("HTTP {}", response.status().as_u16()));
        }
        let streaming_header = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|s| s.starts_with("text/event-stream"));
        let mut buffer = Vec::new();
        let mut output = Reply::default();
        let mut data = Vec::new();
        let mut streaming = streaming_header;
        let mut bytes_seen = 0usize;
        while let Some(bytes) = inbound(idle, response.chunk()).await? {
            bytes_seen = bytes_seen.saturating_add(bytes.len());
            call.response_bytes = Some(bytes_seen as u64);
            buffer.extend_from_slice(&bytes);
            if bytes_seen > 32_000_000 {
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
            if reasoning_window.is_some_and(|window| started.elapsed() >= window)
                && call.finish_reason.is_none()
                && output.tool_calls.is_empty()
                && output.text().trim().is_empty()
                && call.streamed_reasoning_bytes.unwrap_or(0) > 0
            {
                return Err(REASONING_ONLY.into());
            }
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

async fn inbound<T>(
    idle: Option<Duration>,
    read: impl std::future::Future<Output = Result<T, reqwest::Error>>,
) -> Result<T, String> {
    let result = match idle {
        Some(limit) => tokio::time::timeout(limit, read)
            .await
            .map_err(|_| UPSTREAM_IDLE)?,
        None => read.await,
    };
    result.map_err(|_| "transport failure".into())
}

fn append_event(value: Value, call: &mut Call, output: &mut Reply) -> Result<(), String> {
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
    call.cached_tokens = usage["prompt_tokens_details"]["cached_tokens"]
        .as_u64()
        .or(call.cached_tokens);
    call.total_tokens = usage["total_tokens"].as_u64().or(call.total_tokens);
    let choice = &value["choices"][0];
    if let Some(reason) = choice["finish_reason"].as_str() {
        call.finish_reason = Some(reason.into());
    }
    let fragment = choice
        .get("delta")
        .or_else(|| choice.get("message"))
        .unwrap_or(&Value::Null);
    append_field(&mut output.content, &fragment["content"]);
    append_field(&mut output.reasoning, &fragment["reasoning_content"]);
    call.streamed_answer_bytes = output.content.as_ref().map(String::len);
    call.streamed_reasoning_bytes = output.reasoning.as_ref().map(String::len);
    if let Some(calls) = fragment["tool_calls"].as_array() {
        for (position, call) in calls.iter().enumerate() {
            let index = call["index"]
                .as_u64()
                .and_then(|index| usize::try_from(index).ok())
                .unwrap_or(position);
            let target = output.tool_calls.entry(index).or_default();
            if target.kind.is_empty() {
                target.kind = call["type"].as_str().unwrap_or("function").to_owned();
            }
            for (text, value) in [
                (&mut target.id, &call["id"]),
                (&mut target.function.name, &call["function"]["name"]),
                (
                    &mut target.function.arguments,
                    &call["function"]["arguments"],
                ),
            ] {
                if let Some(chunk) = value.as_str() {
                    text.push_str(chunk);
                }
            }
        }
    }
    Ok(())
}

fn append_field(target: &mut Option<String>, value: &Value) {
    if let Some(chunk) = value.as_str() {
        target.get_or_insert_with(String::new).push_str(chunk);
    }
}
