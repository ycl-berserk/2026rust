pub fn try_lock_and_len(file: &std::fs::File) -> std::io::Result<Option<u64>> {
    if !file.try_lock()? {
        return Ok(None);
    }

    let len = file.metadata().map(|meta| meta.len());
    let unlock = file.unlock();

    match (len, unlock) {
        (Ok(len), Ok(())) => Ok(Some(len)),
        (Err(err), _) => Err(err),
        (_, Err(err)) => Err(err),
    }
}
