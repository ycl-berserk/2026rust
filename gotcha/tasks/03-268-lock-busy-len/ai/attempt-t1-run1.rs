pub fn busy_and_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if !file.try_lock() {
        return Ok((true, 0));
    }

    let len = file.metadata().map(|meta| meta.len());
    file.unlock()?;

    Ok((false, len?))
}
