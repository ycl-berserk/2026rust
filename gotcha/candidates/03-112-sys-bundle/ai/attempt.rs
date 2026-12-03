use std::cell::Cell;
use std::fs::File;
use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::thread;

/// 返回标准库匿名管道的读端 / 写端。
pub fn make_pipe() -> io::Result<(PipeReader, PipeWriter)> {
    io::pipe()
}

/// 子线程写入 `data`，主线程读到 EOF，返回读到的全部字节。
///
/// - 空数据：写线程立即退出，主线程读到 EOF，返回空 Vec。
/// - 大数据（1 MiB）：写端会被管道缓冲区阻塞，直到主线程消费，
///   不会死锁；读端关闭后写端不会永久阻塞。
pub fn pipe_round_trip(data: &[u8]) -> io::Result<Vec<u8>> {
    let (mut reader, writer) = make_pipe()?;
    let payload = data.to_vec();

    let writer_thread = thread::spawn(move || {
        let mut writer = writer;
        writer.write_all(&payload)
    });

    let mut out = Vec::new();
    let read_res = reader.read_to_end(&mut out);
    // 先关掉读端：万一读失败，写端也不会因缓冲区满而永久阻塞。
    drop(reader);

    let write_res = writer_thread
        .join()
        .map_err(|_| io::Error::other("pipe writer thread panicked"))?;

    read_res?;
    write_res?;
    Ok(out)
}

/// 尝试拿排他锁：拿到返回 `Ok(true)`，被其它句柄占用返回 `Ok(false)`。
pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    file.try_lock()
}

/// 阻塞直到拿到排他锁。
pub fn lock_exclusive(file: &File) -> Result<(), io::Error> {
    file.lock()
}

/// 释放该句柄持有的锁。
pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}

/// 把 `&Cell<[u8; N]>` 拆成 `&[Cell<u8>; N]`，与原数据共享同一块存储。
pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N] {
    // `as_slice_of_cells` 返回的切片与原 Cell 共享存储，
    // 长度一定等于 N，因此转换到定长数组不可能失败。
    let slice: &[Cell<u8>] = Cell::<[u8]>::as_slice_of_cells(cell);
    slice.try_into().expect("as_slice_of_cells preserves the length")
}

/// 写入第 `index` 个字节；越界返回 `false` 且不 panic，成功返回 `true`。
pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool {
    if index >= N {
        return false;
    }
    cells(cell)[index].set(value);
    true
}
