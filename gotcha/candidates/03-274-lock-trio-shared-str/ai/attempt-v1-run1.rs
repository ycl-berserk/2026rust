use std::fs::File;
use std::io;
use std::io::ErrorKind;

fn nonblocking<E: Into<io::Error>>(result: Result<(), E>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(e) => {
            let e: io::Error = e.into();
            if e.kind() == ErrorKind::WouldBlock {
                Ok(false)
            } else {
                Err(e)
            }
        }
    }
}

fn probe_exclusive(file: &File) -> io::Result<bool> {
    let acquired = nonblocking(file.try_lock())?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

fn probe_shared(file: &File) -> io::Result<bool> {
    let acquired = nonblocking(file.try_lock_shared())?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn exclusive_flag(file: &File) -> io::Result<bool> {
    probe_exclusive(file)
}

pub fn shared_flag(file: &File) -> io::Result<bool> {
    probe_shared(file)
}

pub fn shared_str(file: &File) -> io::Result<&'static str> {
    Ok(if probe_shared(file)? { "free" } else { "busy" })
}
