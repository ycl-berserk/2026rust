use std::fs::File;
use std::io;

pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    file.try_lock()
}

pub fn lock_exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}
