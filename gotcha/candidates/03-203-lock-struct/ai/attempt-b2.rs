pub struct Locker;

impl Locker {
    pub fn try_lock(file: &std::fs::File) -> std::io::Result<bool> {
        let acquired = file.try_lock()?;
        if acquired {
            file.unlock()?;
        }
        Ok(acquired)
    }
}
