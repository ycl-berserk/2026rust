use serde::{Deserialize, Serialize};

/// Replace rows [from, to) in the result of the previous splice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowPatch {
    pub from: usize,
    pub to: usize,
    pub lines: Vec<String>,
}

/// Detect scrolling and disjoint screen updates without a quadratic diff.
/// Limit the search and number of splices for large or noisy terminal screens.
#[must_use]
pub fn row_patches(old: &[String], next: &[String]) -> Vec<RowPatch> {
    let start = old.iter().zip(next).take_while(|(a, b)| a == b).count();
    if start == old.len() && old.len() == next.len() {
        return Vec::new();
    }
    let suffix = old[start..]
        .iter()
        .rev()
        .zip(next[start..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let end = old.len() - suffix;
    let new_end = next.len() - suffix;
    let single = || {
        vec![RowPatch {
            from: start,
            to: end,
            lines: next[start..new_end].to_vec(),
        }]
    };
    if end != new_end {
        return single();
    }
    for shift in 1..=16.min((end - start) / 2) {
        let tail = end - shift;
        if old[start + shift..end] == next[start..tail] {
            return vec![
                RowPatch {
                    from: start,
                    to: start + shift,
                    lines: Vec::new(),
                },
                RowPatch {
                    from: tail,
                    to: tail,
                    lines: next[tail..end].to_vec(),
                },
            ];
        }
        if old[start..tail] == next[start + shift..end] {
            return vec![
                RowPatch {
                    from: tail,
                    to: end,
                    lines: Vec::new(),
                },
                RowPatch {
                    from: start,
                    to: start,
                    lines: next[start..start + shift].to_vec(),
                },
            ];
        }
    }
    // Avoid splitting a run for just one or two short rows of common text.
    let mut changes = Vec::new();
    let mut first = start;
    let mut last = start;
    for i in start + 1..end {
        if old[i] == next[i] {
            continue;
        }
        if i - last > 3 || next[last + 1..i].iter().any(|line| line.len() > 128) {
            if changes.len() >= 31 {
                return single();
            }
            changes.push(RowPatch {
                from: first,
                to: last + 1,
                lines: next[first..=last].to_vec(),
            });
            first = i;
        }
        last = i;
    }
    changes.push(RowPatch {
        from: first,
        to: last + 1,
        lines: next[first..=last].to_vec(),
    });
    changes
}

/// Replace `[from, to)` in a particular revision. Offsets count UTF-16 code
/// units, as in JavaScript and CodeMirror. Both ends must be scalar boundaries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextPatch {
    pub from: usize,
    pub to: usize,
    pub insert: String,
}

impl TextPatch {
    /// Find a UTF-16 splice without concatenating unchanged lines. Keep one
    /// line on both sides of the comparison when inserting at EOF or BOF.
    #[must_use]
    pub fn between_lines(a: &[String], b: &[String]) -> Option<Self> {
        let common = a.len().min(b.len());
        let mut prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
        if prefix == a.len() && a.len() == b.len() {
            return None;
        }
        prefix = prefix.min(common.saturating_sub(1));
        let suffix = a
            .iter()
            .rev()
            .zip(b.iter().rev())
            .take(common.saturating_sub(prefix + 1))
            .take_while(|(x, y)| x == y)
            .count();
        let offset: usize = a[..prefix]
            .iter()
            .map(|s| s.encode_utf16().count() + 1)
            .sum();
        let mut patch = Self::between(
            &a[prefix..a.len() - suffix].join("\n"),
            &b[prefix..b.len() - suffix].join("\n"),
        )?;
        patch.from += offset;
        patch.to += offset;
        Some(patch)
    }

    /// Splice only the affected rows. Validate both offsets before mutation.
    /// Returns whether the content changed, or None for invalid offsets.
    pub fn apply_lines(&self, lines: &mut Vec<String>) -> Option<bool> {
        fn position(lines: &[String], mut remaining: usize) -> Option<(usize, usize)> {
            for (index, line) in lines.iter().enumerate() {
                if line.is_ascii() {
                    if remaining <= line.len() {
                        return Some((index, remaining));
                    }
                    remaining -= line.len();
                } else {
                    for (byte, ch) in line.char_indices() {
                        if remaining == 0 {
                            return Some((index, byte));
                        }
                        remaining = remaining.checked_sub(ch.len_utf16())?;
                    }
                    if remaining == 0 {
                        return Some((index, line.len()));
                    }
                }
                remaining -= 1; // line break
            }
            None
        }
        if self.from > self.to {
            return None;
        }
        if lines.is_empty() && self.to == 0 {
            lines.extend(self.insert.split('\n').map(str::to_owned));
            return Some(true);
        }
        let (first, start) = position(lines, self.from)?;
        let (last, end) = if self.to == self.from {
            (first, start)
        } else {
            position(lines, self.to)?
        };
        if first == last && !self.insert.contains('\n') {
            if lines[first][start..end] == self.insert {
                return Some(false);
            }
            lines[first].replace_range(start..end, &self.insert);
        } else {
            let mut middle = lines[first][..start].to_owned();
            middle.push_str(&self.insert);
            middle.push_str(&lines[last][end..]);
            if middle
                .split('\n')
                .eq(lines[first..=last].iter().map(String::as_str))
            {
                return Some(false);
            }
            lines.splice(first..=last, middle.split('\n').map(str::to_owned));
        }
        Some(true)
    }

    #[must_use]
    pub fn between(before: &str, after: &str) -> Option<Self> {
        if before == after {
            return None;
        }
        let mut prefix = 0;
        let mut from = 0;
        for (a, b) in before.chars().zip(after.chars()) {
            if a != b {
                break;
            }
            prefix += a.len_utf8();
            from += a.len_utf16();
        }
        let suffix: usize = before[prefix..]
            .chars()
            .rev()
            .zip(after[prefix..].chars().rev())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len_utf8())
            .sum();
        Some(Self {
            from,
            to: from + before[prefix..before.len() - suffix].encode_utf16().count(),
            insert: after[prefix..after.len() - suffix].to_owned(),
        })
    }

    /// Reject invalid ranges, including offsets inside a surrogate pair.
    #[must_use]
    pub fn apply(&self, before: &str) -> Option<String> {
        let mut chars = before.chars();
        let mut offset = 0;
        let mut boundary = |end| {
            while offset < end {
                offset += chars.next()?.len_utf16();
            }
            (offset == end).then(|| before.len() - chars.as_str().len())
        };
        let start = boundary(self.from)?;
        let end = boundary(self.to)?;
        let mut result = String::with_capacity(before.len() - (end - start) + self.insert.len());
        result.push_str(&before[..start]);
        result.push_str(&self.insert);
        result.push_str(&before[end..]);
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_and_scrolling_row_changes_skip_the_unchanged_screen() {
        let old: Vec<_> = (0..50).map(|i| format!("row {i}")).collect();
        let mut sparse = old.clone();
        sparse[0].push('!');
        sparse[49].push('?');
        let mut up = old.clone();
        up.rotate_left(1);
        let mut down = old.clone();
        down[1..49].rotate_right(2);
        for (next, count) in [
            (old.clone(), 0),
            (sparse, 2),
            (up, 1),
            (down, 2),
            (old[..41].to_vec(), 0),
            (Vec::new(), 0),
        ] {
            let changes = row_patches(&old, &next);
            assert_eq!(changes.iter().map(|p| p.lines.len()).sum::<usize>(), count);
            let mut actual = old.clone();
            for change in changes {
                actual.splice(change.from..change.to, change.lines);
            }
            assert_eq!(actual, next);
        }
    }

    #[test]
    fn row_splices_preserve_unaffected_lines_and_validate_before_mutation() {
        let examples = [
            "",
            "\n",
            "abc",
            "abc\n",
            "\nabc",
            "x\nabc\ny",
            "x\ny",
            "🦀\r\n2\n中文",
            "🦀\r\n中文",
        ];
        let rows = |s: &str| s.split('\n').map(str::to_owned).collect::<Vec<_>>();
        for a in examples {
            for b in examples {
                let mut lines = rows(a);
                if let Some(change) = TextPatch::between_lines(&lines, &rows(b)) {
                    assert_eq!(change.apply(a).as_deref(), Some(b));
                    assert_eq!(change.apply_lines(&mut lines), Some(true));
                }
                assert_eq!(lines, rows(b));
            }
        }
        let mut lines = rows("abc\n🦀\nend");
        for (from, to) in [(4, 5), (5, 6), (0, 11), (7, 6)] {
            let patch = TextPatch {
                from,
                to,
                insert: "bad".into(),
            };
            assert_eq!(patch.apply_lines(&mut lines), None);
            assert_eq!(lines, rows("abc\n🦀\nend"));
        }
        let tail = lines[2].as_ptr();
        assert_eq!(
            TextPatch {
                from: 4,
                to: 6,
                insert: "new\nrow".into()
            }
            .apply_lines(&mut lines),
            Some(true)
        );
        assert_eq!(lines[3].as_ptr(), tail);
    }

    #[test]
    fn text_patches_round_trip_without_splitting_unicode() {
        let examples = [
            "",
            "\n",
            "中\r\n文",
            "🦀😀尾",
            "🦀😁尾",
            "e\u{301}\n",
            "🦀尾",
        ];
        for a in examples {
            for b in examples {
                match TextPatch::between(a, b) {
                    None => assert_eq!(a, b),
                    Some(patch) => assert_eq!(patch.apply(a).as_deref(), Some(b)),
                }
            }
        }
        assert_eq!(
            TextPatch::between("🦀😀尾", "🦀😁尾"),
            Some(TextPatch {
                from: 2,
                to: 4,
                insert: "😁".into()
            }),
        );
        for (from, to) in [(0, 1), (1, 2), (2, 0), (2, usize::MAX)] {
            assert!(TextPatch {
                from,
                to,
                insert: String::new()
            }
            .apply("🦀")
            .is_none());
        }
    }
}
