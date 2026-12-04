pub fn try_lock_and_len(file: &std::fs::File) -> std::io::Result<Option<u64>> {
    if !file.try_lock()? {
        return Ok(None);
    }

    let len = file.metadata().map(|metadata| metadata.len());
    let unlocked = file.unlock();

    match len {
        Ok(len) => {
            unlocked?;
            Ok(Some(len))
        }
        Err(err) => {
            let _ = unlocked;
            Err(err)
        }
    }
}
