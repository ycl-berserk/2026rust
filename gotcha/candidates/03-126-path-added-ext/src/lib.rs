//! 1.91 的 `Path::with_added_extension`：追加而不是替换。

use std::path::{Path, PathBuf};

pub fn with_added_ext(path: &Path, ext: &str) -> PathBuf {
    path.with_added_extension(ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_instead_of_replacing() {
        assert_eq!(
            with_added_ext(Path::new("foo.tar"), "gz"),
            PathBuf::from("foo.tar.gz")
        );
    }
}
