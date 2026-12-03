use std::boxed::Box;
use std::path::{Path, PathBuf};

pub fn leak_path(path: PathBuf) -> &'static mut Path {
    Box::leak(path.into_boxed_path())
}
