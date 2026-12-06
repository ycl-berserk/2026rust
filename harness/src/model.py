"""Shared MiMo transport and per-request accounting for B and its V0 control."""

import json
import os
import re
import socket
import subprocess
import sys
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
COURSE_TIMEOUT = 300


class ModelError(Exception):
    pass


class RequestTimeout(ModelError):
    pass


class SolveTimeout(ModelError):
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
    reasoning_tokens: int | None = None
    total_tokens: int | None = None
    seconds: float = 0.0
    detail: str | None = None


def retryable_call(call):
    if call.status != "API_ERROR" or not call.detail:
        return False
    return (call.detail.startswith("transport failure")
            or re.fullmatch(r"HTTP 5\d\d", call.detail) is not None)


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
        cap = setting("MIMO_MAX_TOKENS")
        self.max_tokens = None if cap.lower() in {"", "none", "0"} else int(cap)
        self.timeout = min(int(setting("MIMO_HTTP_TIMEOUT_SECS", str(COURSE_TIMEOUT))), COURSE_TIMEOUT)
        if self.timeout < 1 or (self.max_tokens is not None and not 0 < self.max_tokens <= 2**32 - 1):
            raise ValueError("Token budget and HTTP timeout must be positive")
        self.stream = setting("HARNESS_STREAM", "1") != "0"
        self.proxy = setting("MIMO_PROXY")
        self.calls = []
        self.deadline = None

    def branch(self):
        worker = copy(self)
        worker.calls = []
        return worker

    def with_deadline(self, deadline):
        worker = copy(self)
        worker.deadline = deadline
        return worker

    def ask(self, messages, *, attempt_timeout=None):
        started = time.monotonic()
        remaining = self.deadline - started if self.deadline is not None else self.timeout
        if remaining <= 0:
            raise SolveTimeout("Solve time budget exhausted before sending a request")
        timeout = min(self.timeout, remaining)
        if timeout < self.timeout:
            deadline_status = "SOLVE_TIMEOUT"
        else:
            deadline_status = "TIMEOUT" if self.timeout == COURSE_TIMEOUT else "CLIENT_TIMEOUT"
        if attempt_timeout is not None and attempt_timeout < timeout:
            timeout, deadline_status = attempt_timeout, "ATTEMPT_TIMEOUT"
        body = {
            "model": MODEL, "messages": messages, "temperature": 1,
            "thinking": {"type": "enabled"},
            "stream": self.stream,
        }
        if self.stream:
            body["stream_options"] = {"include_usage": True}
        if self.max_tokens is not None:
            body["max_tokens"] = self.max_tokens
        payload = json.dumps({"url": self.url, "key": self.key, "proxy": self.proxy,
                              "timeout": timeout, "body": body}).encode()
        env = {name: value for name, value in os.environ.items()
               if not name.upper().startswith("MIMO_") and name.upper() != "HARNESS_CONFIG"}
        call = Call()
        try:
            # A socket inactivity timeout cannot enforce a wall-clock limit on
            # redirects, DNS, headers or an SSE stream that keeps sending bytes.
            worker = subprocess.run([sys.executable, str(Path(__file__).resolve()), "--request-worker"],
                                    input=payload, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                    env=env, check=True, timeout=max(0, timeout - (time.monotonic() - started)))
            response = json.loads(worker.stdout)
            call = Call(**response["call"])
            if time.monotonic() - started >= timeout:
                raise RequestTimeout
        except (subprocess.TimeoutExpired, RequestTimeout):
            call = Call(status="REQUEST_DEADLINE", detail=f"Request exceeded {timeout:.3f} seconds")
        except (OSError, subprocess.CalledProcessError, ValueError, TypeError, KeyError):
            call.detail = "request worker failed"
        finally:
            call.seconds = round(time.monotonic() - started, 3)
            if call.status == "REQUEST_DEADLINE":
                call.status = deadline_status
            self.calls.append(call)
        if call.status == "OK":
            return response["content"]
        raise ModelError(call.detail)

    def config(self):
        return {"model": MODEL, "temperature": 1, "thinking": "enabled",
                "max_tokens": self.max_tokens, "stream": self.stream, "http_timeout": self.timeout,
                "course_timeout": COURSE_TIMEOUT}


def perform_request(url, key, proxy, timeout, body):
    proxies = {"http": proxy, "https": proxy} if proxy else {}
    opener = build_opener(ProxyHandler(proxies), NoRedirect())
    request = Request(url, data=json.dumps(body).encode(), method="POST",
                      headers={"Authorization": f"Bearer {key}", "Content-Type": "application/json"})
    call = Call()
    deadline = time.monotonic() + timeout
    content = ""
    media_type = None
    try:
        with opener.open(request, timeout=timeout) as response:
            media_type = response.headers.get_content_type()
            first = response.peek(32).lstrip() if media_type != "text/event-stream" else b""
            if media_type == "text/event-stream" or first.startswith((b"data:", b":", b"event:")):
                content = read_stream(response, call, deadline)
            else:
                content = read_event(json.load(response), call)
        if call.finish_reason == "length":
            call.status = "TOKEN_TRUNCATED"
            call.detail = "finish_reason=length"
        elif call.finish_reason not in {None, "stop"}:
            call.status = "NO_ANSWER"
            call.detail = f"finish_reason={call.finish_reason}"
        elif not content.strip():
            call.status = "NO_ANSWER"
            call.detail = "empty final content"
        else:
            call.status = "OK"
    except HTTPError as error:
        error.close()
        call.detail = f"HTTP {error.code}"
    except (RequestTimeout, socket.timeout):
        call.status = "REQUEST_DEADLINE"
        call.detail = f"Request exceeded {timeout} seconds"
    except (URLError, OSError, HTTPException) as error:
        call.detail = f"transport failure ({type(error).__name__})"
    except (UnicodeError, ValueError, TypeError, AttributeError, KeyError, IndexError) as error:
        call.detail = f"invalid provider response ({media_type or 'unknown media type'}, {type(error).__name__})"
    except ModelError as error:
        call.detail = str(error)
    return {"content": content if call.status == "OK" else "", "call": asdict(call)}


def read_event(event, call):
    if event.get("error"):
        raise ModelError("provider returned an error event")
    usage = event.get("usage") or {}
    for name in ("prompt_tokens", "completion_tokens", "total_tokens"):
        value = usage.get(name)
        if isinstance(value, int) and not isinstance(value, bool) and value >= 0:
            setattr(call, name, value)
    details = usage.get("completion_tokens_details") or {}
    if isinstance(details, dict):
        reasoning = details.get("reasoning_tokens")
        if isinstance(reasoning, int) and not isinstance(reasoning, bool) and reasoning >= 0:
            call.reasoning_tokens = reasoning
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
            raise RequestTimeout("SSE deadline exceeded")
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
    return {"requests": len(calls), "request_timeouts": sum(call.status == "TIMEOUT" for call in calls),
            **totals, "calls": [asdict(call) for call in calls]}


if __name__ == "__main__" and sys.argv[1:] == ["--request-worker"]:
    result = perform_request(**json.load(sys.stdin.buffer))
    sys.stdout.buffer.write(json.dumps(result).encode())
