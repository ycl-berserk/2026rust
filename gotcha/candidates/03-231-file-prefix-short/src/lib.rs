use std::path::Path;

pub fn file_prefix(path: &Path) -> Option<String> {
    path.file_prefix()?.to_str().map(str::to_owned)
}
