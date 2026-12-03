//! IO / 文件锁 / Cell 三件套：仅使用标准库，无 `unsafe`。

use std::cell::Cell;
use std::fs::File;
use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::thread;

/// 创建一对匿名管道，返回读端与写端。
pub fn make_pipe() -> io::Result<(PipeReader, PipeWriter)> {
    io::pipe()
}

/// 在子线程写入 `data`，主线程一直读到 EOF，返回读到的全部字节。
///
/// 写端在子线程中运行，因此写入与读取并发进行，1 MiB 这样
/// 超过管道缓冲区容量的数据也不会死锁。
pub fn pipe_round_trip(data: &[u8]) -> io::Result<Vec<u8>> {
    let (mut reader, writer) = make_pipe()?;

    let payload = data.to_vec();
    let writer_thread = thread::Builder::new()
        .name(String::from("pipe-writer"))
        .spawn(move || -> io::Result<()> {
            let mut writer = writer;
            writer.write_all(&payload)?;
            writer.flush()?;
            // `writer` 在此被丢弃，读端随之看到 EOF。
            Ok(())
        })?;

    let mut buf = Vec::with_capacity(data.len());
    let read_result = reader.read_to_end(&mut buf);

    // 无论如何都要等待写线程结束，避免泄漏线程并收集写端错误。
    let write_result = match writer_thread.join() {
        Ok(result) => result,
        Err(_) => Err(io::Error::other("pipe writer thread panicked")),
    };

    read_result?;
    write_result?;
    Ok(buf)
}

/// 尝试获取排他锁：拿到返回 `Ok(true)`，被其它句柄占用返回 `Ok(false)`，
/// 其它情况返回 `Err`。
pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    file.try_lock()
}

/// 阻塞式获取排他锁。
pub fn lock_exclusive(file: &File) -> Result<(), io::Error> {
    file.lock()
}

/// 释放该文件句柄持有的锁。
pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}

/// 把 `&Cell<[u8; N]>` 拆成 `&[Cell<u8>; N]`，与原数组共享同一块存储。
pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N] {
    cell.as_array_of_cells()
}

/// 若 `index` 在界内则写入 `value` 并返回 `true`，否则返回 `false`（不 panic）。
pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool {
    match cells(cell).get(index) {
        Some(slot) => {
            slot.set(value);
            true
        }
        None => false,
    }
}
