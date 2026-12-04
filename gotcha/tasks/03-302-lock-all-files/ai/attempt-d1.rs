pub fn lock_all(files: &[&std::fs::File]) -> std::io::Result<bool> {
    let mut acquired: usize = 0;
    let mut outcome: std::io::Result<bool> = Ok(true);

    for file in files.iter() {
        match file.try_lock() {
            Ok(true) => acquired += 1,
            Ok(false) => {
                outcome = Ok(false);
                break;
            }
            Err(e) => {
                outcome = Err(e);
                break;
            }
        }
    }

    let mut unlock_err: Option<std::io::Error> = None;
    for file in files[..acquired].iter().rev() {
        if let Err(e) = file.unlock() {
            if unlock_err.is_none() {
                unlock_err = Some(e);
            }
        }
    }

    match outcome {
        Ok(value) => match unlock_err {
            Some(e) => Err(e),
            None => Ok(value),
        },
        Err(e) => Err(e),
    }
}
