//! 1.85 给 `io::ErrorKind` 增加了 `CrossesDevices` 和 `QuotaExceeded`。

use std::io::{Error, ErrorKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    WouldBlock,
    CrossesDevices,
    QuotaExceeded,
    Other,
}

pub fn classify(error: &Error) -> Kind {
    match error.kind() {
        ErrorKind::WouldBlock => Kind::WouldBlock,
        ErrorKind::CrossesDevices => Kind::CrossesDevices,
        ErrorKind::QuotaExceeded => Kind::QuotaExceeded,
        _ => Kind::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_new_kinds() {
        assert_eq!(classify(&Error::from(ErrorKind::WouldBlock)), Kind::WouldBlock);
        assert_eq!(
            classify(&Error::from(ErrorKind::CrossesDevices)),
            Kind::CrossesDevices
        );
        assert_eq!(
            classify(&Error::from(ErrorKind::QuotaExceeded)),
            Kind::QuotaExceeded
        );
        assert_eq!(classify(&Error::from(ErrorKind::NotFound)), Kind::Other);
    }
}
