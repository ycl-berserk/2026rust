use std::path::{Path, PathBuf};

pub fn leak_path(path: PathBuf) -> &'static mut Path {
    path.leak()
}
