//! 1.87 起标准库提供跨平台匿名管道 `std::io::pipe`。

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_bytes() {
        assert_eq!(pipe_round_trip(b"hello pipe").unwrap(), b"hello pipe");
    }
}
