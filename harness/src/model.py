"""Shared MiMo transport and per-request accounting for B and its V0 control."""

import json
import os
import socket
import time
from copy import copy
from dataclasses import asdict, dataclass
from http.client import HTTPException
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, ProxyHandler, Request, build_opener


MODEL = "mimo-v2.6-pro"
DEFAULT_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"


class ModelError(Exception):
    pass


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


@dataclass
class Call:
    status: str = "API_ERROR"
    finish_reason: str | None = None
    prompt_tokens: int | None = None
    completion_tokens: int | None = None
    total_tokens: int | None = None
    seconds: float = 0.0
    detail: str | None = None


class Model:
    def __init__(self):
        config_path = os.environ.get("HARNESS_CONFIG")
        config = json.loads(Path(config_path).read_text(encoding="utf-8-sig")) if config_path else {}
        if not isinstance(config, dict):
            raise ValueError("HARNESS_CONFIG must contain a JSON object")

        def setting(name, default=""):
            return str(os.environ.get(name) or config.get(name) or default).strip()

        self.key = setting("MIMO_API_KEY")
        if not self.key and setting("MIMO_API_KEY_FILE"):
            self.key = Path(setting("MIMO_API_KEY_FILE")).read_text(encoding="utf-8-sig").partition("\n")[0].strip()
        if not self.key:
            raise ValueError("Set MIMO_API_KEY, MIMO_API_KEY_FILE or HARNESS_CONFIG")
        base = setting("MIMO_BASE_URL", DEFAULT_URL).rstrip("/")
        # Accept the course gateway prefix used in the team's existing local JSON.
        if base == DEFAULT_URL.removesuffix("/v1"):
            base = DEFAULT_URL
        url = urlsplit(base)
        if url.scheme not in {"http", "https"} or not url.hostname or url.username or url.query or url.fragment:
            raise ValueError("MIMO_BASE_URL must be an HTTP(S) API base URL")
        self.url = f"{base}/chat/completions"
        self.max_tokens = int(setting("MIMO_MAX_TOKENS", "32768"))
        self.timeout = int(setting("MIMO_HTTP_TIMEOUT_SECS", "600"))
        if min(self.max_tokens, self.timeout) < 1:
            raise ValueError("Token budget and HTTP timeout must be positive")
        self.stream = setting("HARNESS_STREAM", "1") != "0"
        self.proxy = setting("MIMO_PROXY")
        self.opener = self.make_opener()
        self.calls = []

    def make_opener(self):
        proxies = {"http": self.proxy, "https": self.proxy} if self.proxy else {}
        return build_opener(ProxyHandler(proxies), NoRedirect())

    def branch(self):
        worker = copy(self)
        worker.opener = worker.make_opener()
        worker.calls = []
        return worker

    def ask(self, messages):
        body = {
            "model": MODEL, "messages": messages, "temperature": 1,
            "thinking": {"type": "enabled"}, "max_tokens": self.max_tokens,
            "stream": self.stream,
        }
        if self.stream:
            body["stream_options"] = {"include_usage": True}
        request = Request(
            self.url, data=json.dumps(body).encode(), method="POST",
            headers={"Authorization": f"Bearer {self.key}", "Content-Type": "application/json"},
        )
        call = Call()
        self.calls.append(call)
        started = time.monotonic()
        media_type = None
        try:
            with self.opener.open(request, timeout=self.timeout) as response:
                media_type = response.headers.get_content_type()
                first = response.peek(32).lstrip() if media_type != "text/event-stream" else b""
                if media_type == "text/event-stream" or first.startswith((b"data:", b":", b"event:")):
                    content = read_stream(response, call, started + self.timeout)
                else:
                    content = read_event(json.load(response), call)
            if call.finish_reason not in {None, "stop"}:
                call.status = "NO_ANSWER"
                raise ModelError(f"finish_reason={call.finish_reason}")
            if not content.strip():
                call.status = "NO_ANSWER"
                raise ModelError("empty final content")
            call.status = "OK"
            return content
        except HTTPError as error:
            error.close()
            call.detail = f"HTTP {error.code}"
        except (URLError, socket.timeout, OSError, HTTPException) as error:
            call.detail = f"transport failure ({type(error).__name__})"
        except (UnicodeError, ValueError, TypeError, AttributeError, KeyError, IndexError) as error:
            call.detail = f"invalid provider response ({media_type or 'unknown media type'}, {type(error).__name__})"
        except ModelError as error:
            call.detail = str(error)
        finally:
            call.seconds = round(time.monotonic() - started, 3)
        raise ModelError(call.detail)

    def config(self):
        return {"model": MODEL, "temperature": 1, "thinking": "enabled",
                "max_tokens": self.max_tokens, "stream": self.stream, "http_timeout": self.timeout}


def read_event(event, call):
    if event.get("error"):
        raise ModelError("provider returned an error event")
    usage = event.get("usage") or {}
    for name in ("prompt_tokens", "completion_tokens", "total_tokens"):
        value = usage.get(name)
        if isinstance(value, int) and not isinstance(value, bool) and value >= 0:
            setattr(call, name, value)
    choices = event.get("choices") or []
    if not choices:
        return ""
    choice = choices[0]
    if choice.get("finish_reason"):
        call.finish_reason = choice["finish_reason"]
    message = choice.get("delta") or choice.get("message") or {}
    content = message.get("content")
    return content if isinstance(content, str) else ""


def read_stream(response, call, deadline):
    chunks = []
    data = []
    done = False
    for raw in response:
        if time.monotonic() > deadline:
            raise ModelError("SSE deadline exceeded")
        line = raw.decode("utf-8").rstrip("\r\n")
        if line.startswith("data:"):
            data.append(line[5:].lstrip(" "))
        elif not line and data:
            event = "\n".join(data)
            data.clear()
            if event == "[DONE]":
                done = True
                break
            chunks.append(read_event(json.loads(event), call))
    if data and not done:
        event = "\n".join(data)
        if event != "[DONE]":
            chunks.append(read_event(json.loads(event), call))
    if not done and call.finish_reason is None:
        raise ModelError("SSE ended without a completion marker")
    return "".join(chunks)


def metrics(calls):
    totals = {}
    for name in ("prompt_tokens", "completion_tokens", "total_tokens"):
        known = [getattr(call, name) for call in calls if getattr(call, name) is not None]
        totals[name] = sum(known) if known else None
        totals[f"{name}_reported_calls"] = len(known)
    return {"requests": len(calls), **totals, "calls": [asdict(call) for call in calls]}
