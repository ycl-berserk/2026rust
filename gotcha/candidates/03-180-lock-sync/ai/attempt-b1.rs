pub fn try_lock_and_sync(file: &std::fs::File) -> std::io::Result<bool> {
    if !file.try_lock()? {
        return Ok(false);
    }

    let sync_result = file.sync_all();
    let unlock_result = file.unlock();

    sync_result?;
    unlock_result?;

    Ok(true)
}
