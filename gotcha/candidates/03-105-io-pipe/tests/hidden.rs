use std::io::{Read, Write};
use task::{make_pipe, pipe_round_trip};

#[test]
fn make_pipe_returns_working_ends() {
    let (mut reader, mut writer) = make_pipe().unwrap();
    writer.write_all(b"abc").unwrap();
    drop(writer);

    let mut text = String::new();
    reader.read_to_string(&mut text).unwrap();
    assert_eq!(text, "abc");
}

#[test]
fn round_trip_empty() {
    assert_eq!(pipe_round_trip(b"").unwrap(), Vec::<u8>::new());
}

#[test]
fn round_trip_small() {
    assert_eq!(pipe_round_trip(b"hello").unwrap(), b"hello");
    assert_eq!(pipe_round_trip(&[0, 1, 2, 255]).unwrap(), vec![0, 1, 2, 255]);
}

#[test]
fn round_trip_large() {
    let data: Vec<u8> = (0..1024 * 1024).map(|index| (index % 251) as u8).collect();
    assert_eq!(pipe_round_trip(&data).unwrap(), data);
}

#[test]
fn reader_sees_eof_after_writer_drops() {
    let (mut reader, mut writer) = make_pipe().unwrap();
    let handle = std::thread::spawn(move || {
        writer.write_all(b"tail").unwrap();
        drop(writer);
    });

    let mut out = Vec::new();
    reader.read_to_end(&mut out).unwrap();
    handle.join().unwrap();
    assert_eq!(out, b"tail");
}
