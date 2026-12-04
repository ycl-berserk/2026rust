use std::io::{ErrorKind, Result};

trait LockOutcome {
    fn acquired(&self) -> bool;
}

impl LockOutcome for () {
    fn acquired(&self) -> bool {
        true
    }
}

impl LockOutcome for bool {
    fn acquired(&self) -> bool {
        *self
    }
}

fn acquired<L: LockOutcome>(outcome: L) -> bool {
    outcome.acquired()
}

pub fn try_truncate(file: &std::fs::File) -> Result<bool> {
    let locked = match file.try_lock() {
        Ok(outcome) => acquired(outcome),
        Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(false),
        Err(e) => return Err(e),
    };
    if !locked {
        return Ok(false);
    }
    let truncated = file.set_len(0);
    let unlocked = file.unlock();
