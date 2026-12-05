use std::io;

pub fn make_pipe() -> io::Result<(io::PipeReader, io::PipeWriter)> {
    io::pipe()
}
