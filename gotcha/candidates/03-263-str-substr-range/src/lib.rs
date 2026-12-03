pub fn substr_range(s: &str, sub: &str) -> Option<std::ops::Range<usize>> {
    s.substr_range(sub).map(|r| r.start..r.end)
}
