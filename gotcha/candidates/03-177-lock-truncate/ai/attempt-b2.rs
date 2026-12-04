pub fn try_truncate(file: &std::fs::File) -> std::io::Result<bool> {
    if !file.try_lock()? {
        return Ok(false);
    }

    let truncate_result = file.set_len(0);
    let unlock_result = file.unlock();

    match (truncate_result, unlock_result) {
        (Ok(()), Ok(())) => Ok(true),
        (Err(err), _) => Err(err),
        (Ok(()), Err(err)) => Err(err),
    }
}
