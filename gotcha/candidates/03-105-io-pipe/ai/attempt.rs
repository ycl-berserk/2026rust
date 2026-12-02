//! 匿名管道工具函数（基于 `std::io::pipe`，Rust 1.87 起稳定）。

use std::io::{self, Read, Write};

/// 创建一对已连接的匿名管道端点。
///
/// 返回标准库的 `(PipeReader, PipeWriter)`：
/// 写入 `PipeWriter` 的字节可从 `PipeReader` 读出；
/// 当所有 `PipeWriter` 副本被关闭后，`PipeReader` 会读到 EOF（返回 `Ok(0)`）。
pub fn make_pipe() -> io::Result<(io::PipeReader, io::PipeWriter)> {
    std::io::pipe()
}

/// 把 `data` 通过匿名管道完整地“往返”一次。
///
/// 实现方式：在辅助线程中写入 `data` 并关闭写端；当前线程持续读取，
/// 直到写端全部关闭、读端观察到 EOF 为止，最后返回读到的全部字节。
///
/// 空数据、1 字节、1 MiB 均可正确往返：写线程与读取循环并发运行，
/// 不会因为管道缓冲区写满而死锁。
pub fn pipe_round_trip(data: &[u8]) -> io::Result<Vec<u8>> {
    let (mut reader, mut writer) = make_pipe()?;

    std::thread::scope(|scope| {
        // 写端被移动进线程；线程结束（或作用域结束）时自动 drop，触发 EOF。
        let handle = scope.spawn(move || -> io::Result<()> {
            writer.write_all(data)?;
            writer.flush()?;
            Ok(())
        });

        let mut collected = Vec::with_capacity(data.len());
        let mut chunk = [0u8; 8 * 1024];
        loop {
            let n = reader.read(&mut chunk)?;
            if n == 0 {
                break; // 写端已全部关闭
            }
            collected.extend_from_slice(&chunk[..n]);
        }
        // 提前释放读端，保证即使上面读取出错，写线程也能尽快结束。
        drop(reader);

        match handle.join() {
            Ok(result) => result?,
            Err(_) => return Err(io::Error::other("pipe writer thread panicked")),
        }

        Ok(collected)
    })
}
