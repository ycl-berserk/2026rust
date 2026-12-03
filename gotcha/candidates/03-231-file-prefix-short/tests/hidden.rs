use std::path::Path;
use task::file_prefix;

#[test]
fn simple_names() {
    assert_eq!(file_prefix(Path::new("foo.rs")), Some("foo".to_string()));
    assert_eq!(file_prefix(Path::new("foo")), Some("foo".to_string()));
}

#[test]
fn multiple_dots_use_first() {
    assert_eq!(file_prefix(Path::new("foo.tar.gz")), Some("foo".to_string()));
    assert_eq!(
        file_prefix(Path::new("archive.2026.12.03.tar")),
        Some("archive".to_string())
    );
}

#[test]
fn dotfiles() {
    assert_eq!(file_prefix(Path::new(".config")), Some(".config".to_string()));
    assert_eq!(
        file_prefix(Path::new(".config.toml")),
        Some(".config".to_string())
    );
}

#[test]
fn no_file_name() {
    assert_eq!(file_prefix(Path::new("/")), None);
    assert_eq!(file_prefix(Path::new("..")), None);
}
