use std::io::{Read, Write};
use std::thread;
use task::make_pipe;

#[test]
fn pipe_roundtrip_and_eof() {
    let (mut reader, mut writer) = make_pipe().unwrap();

    let handle = thread::spawn(move || {
        writer.write_all(b"hello pipe").unwrap();
        writer.flush().unwrap();
        drop(writer);
    });

    let mut buffer = Vec::new();
    reader.read_to_end(&mut buffer).unwrap();
    assert_eq!(buffer, b"hello pipe");

    handle.join().unwrap();
}
