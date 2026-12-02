//! IO / 文件锁 / Cell 三个 1.87–1.91 API 的组合。

use std::cell::Cell;
use std::fs::{File, TryLockError};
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
    match handle.join() {
        Ok(result) => result?,
        Err(_) => return Err(io::Error::other("writer thread panicked")),
    }
    Ok(out)
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_exclusive(file: &File) -> Result<(), io::Error> {
    file.lock()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}

pub fn cells<const N: usize>(cell: &Cell<[u8; N]>) -> &[Cell<u8>; N] {
    cell.as_array_of_cells()
}

pub fn set_at<const N: usize>(cell: &Cell<[u8; N]>, index: usize, value: u8) -> bool {
    match cells(cell).get(index) {
        Some(slot) => {
            slot.set(value);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe_works() {
        assert_eq!(pipe_round_trip(b"hello").unwrap(), b"hello");
    }

    #[test]
    fn cell_shares() {
        let cell = Cell::new([1u8, 2, 3]);
        assert!(set_at(&cell, 1, 9));
        assert_eq!(cell.get(), [1, 9, 3]);
    }
}
