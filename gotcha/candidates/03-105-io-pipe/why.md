# 03-105：AI 为什么会错

> **状态（2026-12-02）**：本题基线未翻车，未达到 A 的有效题标准。
> 下面保留的是设计时预期的错法，用于说明“这个 API 为什么可能难”，
> 不代表基线实际答错。

## 题面要求

`make_pipe` 返回 `std::io::PipeReader` / `PipeWriter`；`pipe_round_trip` 跨线程写、
主线程读到 EOF。

## 为什么模型会错

`std::io::pipe` 和 `PipeReader` / `PipeWriter` 是 **Rust 1.87（2025-05）** 才稳定的，
MiMo 自报知识截止 2025-06-30；1.87 刚在截止前稳定，模型未必见过。

在这之前，标准库没有跨平台匿名管道：Unix 用 `UnixStream::pair`，
Windows 要自己调 `CreatePipe`（unsafe / 外部 crate）。模型很可能往这两个方向写。

## 常见错法

```rust
// 1) Unix-only
let (reader, writer) = std::os::unix::net::UnixStream::pair()?;   // Windows 编不过

// 2) 用 mpsc 冒充管道
let (tx, rx) = std::sync::mpsc::channel();                        // 类型不是 PipeReader/Writer

// 3) 自己用 unsafe 调 CreatePipe
```

## 正确思路

```rust
use std::io::{self, PipeReader, PipeWriter, Read, Write};

pub fn make_pipe() -> io::Result<(PipeReader, PipeWriter)> {
    io::pipe()
}

pub fn pipe_round_trip(data: &[u8]) -> io::Result<Vec<u8>> {
    let (mut reader, mut writer) = io::pipe()?;
    let payload = data.to_vec();
    let handle = std::thread::spawn(move || writer.write_all(&payload));

    let mut out = Vec::new();
    reader.read_to_end(&mut out)?;
    handle.join().map_err(|_| io::Error::other("writer panicked"))??;
    Ok(out)
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt`
- 基线实际：1/1 `PASS`，本题未达标。
