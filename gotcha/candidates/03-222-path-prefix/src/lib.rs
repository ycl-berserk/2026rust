//! 1.91 的 `Path::file_prefix` 与 `PathBuf::add_extension`。

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn file_prefix(path: &Path) -> Option<&OsStr> {
    path.file_prefix()
}

pub fn add_extension(path: &Path, ext: &str) -> Option<PathBuf> {
    let mut out = path.to_path_buf();
    if out.add_extension(ext) {
        Some(out)
    } else {
        None
    }
}

pub fn add_extension_in_place(path: &mut PathBuf, ext: &str) -> bool {
    path.add_extension(ext)
}
