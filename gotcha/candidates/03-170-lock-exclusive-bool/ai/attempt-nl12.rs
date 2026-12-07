pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool> {
    file.try_lock()
}

pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()> {
    file.lock()
}

pub fn unlock(file: &std::fs::File) -> std::io::Result<()> {
    file.unlock()
}
