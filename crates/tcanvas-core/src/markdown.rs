/// Semantic token category for syntax highlighting inside Text widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxTokenKind {
    /// Default text.
    Plain,
    /// Language keyword.
    Keyword,
    /// Built-in type name.
    TypeName,
    /// String literal.
    StringLit,
    /// Numeric literal.
    NumberLit,
    /// Comment.
    Comment,
    /// Markdown heading (`# ...`).
    Heading,
    /// Markdown table border / pipe.
    TablePipe,
}

/// A styled token slice within a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyledSpan {
    /// Token category.
    pub kind: SyntaxTokenKind,
    /// Text slice.
    pub text: String,
}

/// Supported fenced code block languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeLang {
    Rust,
    Python,
    Bash,
    C,
    None,
}

impl CodeLang {
    fn from_fence(line: &str) -> Option<Self> {
        let trimmed = line.trim();
        let rest = trimmed.strip_prefix("```")?;
        let tag = rest.trim().to_ascii_lowercase();
        Some(match tag.as_str() {
            "rust" | "rs" => Self::Rust,
            "python" | "py" => Self::Python,
            "bash" | "sh" | "zsh" => Self::Bash,
            "c" | "cpp" | "h" => Self::C,
            _ => Self::None,
        })
    }

    const fn comment_prefix(self) -> Option<&'static str> {
        match self {
            Self::Rust | Self::C => Some("//"),
            Self::Python | Self::Bash => Some("#"),
            Self::None => None,
        }
    }

    fn is_keyword(self, word: &str) -> bool {
        match self {
            Self::Rust => matches!(
                word,
                "as" | "async"
                    | "await"
                    | "break"
                    | "const"
                    | "continue"
                    | "crate"
                    | "else"
                    | "enum"
                    | "false"
                    | "fn"
                    | "for"
                    | "if"
                    | "impl"
                    | "in"
                    | "let"
                    | "loop"
                    | "match"
                    | "mod"
                    | "move"
                    | "mut"
                    | "pub"
                    | "ref"
                    | "return"
                    | "self"
                    | "Self"
                    | "static"
                    | "struct"
                    | "super"
                    | "trait"
                    | "true"
                    | "type"
                    | "use"
                    | "where"
                    | "while"
            ),
            Self::Python => matches!(
                word,
                "and"
                    | "as"
                    | "async"
                    | "await"
                    | "break"
                    | "class"
                    | "continue"
                    | "def"
                    | "elif"
                    | "else"
                    | "except"
                    | "False"
                    | "finally"
                    | "for"
                    | "from"
                    | "if"
                    | "import"
                    | "in"
                    | "is"
                    | "None"
                    | "not"
                    | "or"
                    | "pass"
                    | "raise"
                    | "return"
                    | "True"
                    | "try"
                    | "while"
                    | "with"
            ),
            Self::Bash => matches!(
                word,
                "if" | "then"
                    | "else"
                    | "elif"
                    | "fi"
                    | "for"
                    | "in"
                    | "do"
                    | "done"
                    | "while"
                    | "case"
                    | "esac"
                    | "function"
                    | "export"
                    | "local"
                    | "return"
            ),
            Self::C => matches!(
                word,
                "break"
                    | "case"
                    | "const"
                    | "continue"
                    | "default"
                    | "do"
                    | "else"
                    | "enum"
                    | "for"
                    | "if"
                    | "inline"
                    | "return"
                    | "sizeof"
                    | "static"
                    | "struct"
                    | "switch"
                    | "typedef"
                    | "while"
            ),
            Self::None => false,
        }
    }

    fn is_type(self, word: &str) -> bool {
        match self {
            Self::Rust => matches!(
                word,
                "bool"
                    | "char"
                    | "i32"
                    | "i64"
                    | "isize"
                    | "str"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "usize"
                    | "Option"
                    | "Result"
                    | "String"
                    | "Vec"
                    | "HashMap"
            ),
            Self::C => matches!(
                word,
                "void" | "char" | "int" | "long" | "float" | "double" | "size_t"
            ),
            Self::Python => matches!(word, "int" | "float" | "str" | "bool" | "list" | "dict"),
            Self::Bash | Self::None => false,
        }
    }
}

/// Classify all lines in a Markdown/Text widget into styled token spans,
/// tracking fenced code blocks (` ```rust `, ` ```python `, ` ```bash `, ` ```c `).
#[must_use]
pub fn classify_text_lines(lines: &[String]) -> Vec<Vec<StyledSpan>> {
    let mut out = Vec::with_capacity(lines.len());
    let mut active_lang: Option<CodeLang> = None;

    for line in lines {
        if let Some(fence_lang) = CodeLang::from_fence(line) {
            if active_lang.is_some() {
                active_lang = None;
            } else {
                active_lang = Some(fence_lang);
            }
            out.push(vec![StyledSpan {
                kind: SyntaxTokenKind::Comment,
                text: line.clone(),
            }]);
            continue;
        }

        if let Some(lang) = active_lang {
            out.push(tokenize_code_line(lang, line));
        } else if line.trim_start().starts_with('#') {
            out.push(vec![StyledSpan {
                kind: SyntaxTokenKind::Heading,
                text: line.clone(),
            }]);
        } else if is_pipe_table_line(line) {
            out.push(tokenize_table_line(line));
        } else {
            out.push(vec![StyledSpan {
                kind: SyntaxTokenKind::Plain,
                text: line.clone(),
            }]);
        }
    }
    out
}

fn tokenize_table_line(line: &str) -> Vec<StyledSpan> {
    let mut spans = Vec::new();
    let mut current = String::new();
    for ch in line.chars() {
        if ch == '|' {
            if !current.is_empty() {
                spans.push(StyledSpan {
                    kind: SyntaxTokenKind::Plain,
                    text: std::mem::take(&mut current),
                });
            }
            spans.push(StyledSpan {
                kind: SyntaxTokenKind::TablePipe,
                text: String::from("|"),
            });
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        spans.push(StyledSpan {
            kind: SyntaxTokenKind::Plain,
            text: current,
        });
    }
    spans
}

fn tokenize_code_line(lang: CodeLang, line: &str) -> Vec<StyledSpan> {
    if lang == CodeLang::None {
        return vec![StyledSpan {
            kind: SyntaxTokenKind::Plain,
            text: line.to_string(),
        }];
    }
    let mut spans = Vec::new();
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut i = 0usize;

    while i < chars.len() {
        let (byte_pos, ch) = chars[i];
        if let Some(prefix) = lang.comment_prefix() {
            if line[byte_pos..].starts_with(prefix) {
                spans.push(StyledSpan {
                    kind: SyntaxTokenKind::Comment,
                    text: line[byte_pos..].to_string(),
                });
                break;
            }
        }
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let start = byte_pos;
            i += 1;
            let mut escaped = false;
            while i < chars.len() {
                let (_, c) = chars[i];
                i += 1;
                if escaped {
                    escaped = false;
                    continue;
                }
                if c == '\\' {
                    escaped = true;
                    continue;
                }
                if c == quote {
                    break;
                }
            }
            let end = if i < chars.len() {
                chars[i].0
            } else {
                line.len()
            };
            spans.push(StyledSpan {
                kind: SyntaxTokenKind::StringLit,
                text: line[start..end].to_string(),
            });
            continue;
        }
        if ch.is_ascii_digit() {
            let start = byte_pos;
            while i < chars.len()
                && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '_' || chars[i].1 == '.')
            {
                i += 1;
            }
            let end = if i < chars.len() {
                chars[i].0
            } else {
                line.len()
            };
            spans.push(StyledSpan {
                kind: SyntaxTokenKind::NumberLit,
                text: line[start..end].to_string(),
            });
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = byte_pos;
            while i < chars.len() && (chars[i].1.is_ascii_alphanumeric() || chars[i].1 == '_') {
                i += 1;
            }
            let end = if i < chars.len() {
                chars[i].0
            } else {
                line.len()
            };
            let word = &line[start..end];
            let kind = if lang.is_keyword(word) {
                SyntaxTokenKind::Keyword
            } else if lang.is_type(word) {
                SyntaxTokenKind::TypeName
            } else {
                SyntaxTokenKind::Plain
            };
            spans.push(StyledSpan {
                kind,
                text: word.to_string(),
            });
            continue;
        }
        let start = byte_pos;
        i += 1;
        let end = if i < chars.len() {
            chars[i].0
        } else {
            line.len()
        };
        spans.push(StyledSpan {
            kind: SyntaxTokenKind::Plain,
            text: line[start..end].to_string(),
        });
    }
    spans
}

/// Align only explicit, rectangular Markdown tables with a header separator.
/// Leave code examples, incomplete tables and ambiguous pipe syntax untouched.
#[must_use]
pub fn format_markdown_tables(lines: &[String]) -> Vec<String> {
    let mut result = lines.to_vec();
    let mut fence = None;
    let mut idx = 0;
    while idx < lines.len() {
        let line = &lines[idx];
        let trimmed = line.trim_start_matches(' ');
        if line.len() - trimmed.len() <= 3
            && (trimmed.starts_with("```") || trimmed.starts_with("~~~"))
        {
            let marker = trimmed.as_bytes()[0];
            let count = trimmed.bytes().take_while(|&b| b == marker).count();
            match fence {
                None => fence = Some((marker, count)),
                Some((open, n))
                    if marker == open && count >= n && trimmed[count..].trim().is_empty() =>
                {
                    fence = None;
                }
                _ => {}
            }
        }
        if fence.is_some() || !is_pipe_table_line(line) {
            idx += 1;
            continue;
        }

        let start = idx;
        while idx < lines.len() && is_pipe_table_line(&lines[idx]) {
            idx += 1;
        }
        align_table_block(&lines[start..idx], &mut result[start..idx]);
    }
    result
}

fn is_pipe_table_line(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.ends_with('|') && t.len() >= 2
}

fn parse_table_cells(line: &str) -> Option<Vec<&str>> {
    let inner = line.trim_end_matches([' ', '\t', '\r']).strip_prefix('|')?;
    // Multi-backtick code spans and unescaped pipes in code are ambiguous.
    if inner.contains("``") {
        return None;
    }
    let mut cells = Vec::new();
    let mut start = 0;
    let mut escaped = false;
    let mut code = false;
    for (idx, ch) in inner.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '`' => code = !code,
            '|' if code => return None,
            '|' => {
                cells.push(inner[start..idx].trim_matches(' '));
                start = idx + 1;
            }
            _ => {}
        }
    }
    (start == inner.len() && !cells.is_empty()).then_some(cells)
}

fn separator_width(cell: &str) -> Option<usize> {
    let dashes = cell.strip_prefix(':').unwrap_or(cell);
    let dashes = dashes.strip_suffix(':').unwrap_or(dashes);
    if dashes.is_empty() || !dashes.bytes().all(|ch| ch == b'-') {
        return None;
    }
    Some(3 + cell.len() - dashes.len())
}

fn align_table_block(block: &[String], result: &mut [String]) {
    if block.len() < 2 {
        return;
    }
    let indent = &block[0][..block[0].len() - block[0].trim_start_matches(' ').len()];
    if indent.len() > 3 {
        return;
    }
    let Some(rows): Option<Vec<_>> = block
        .iter()
        .map(|line| parse_table_cells(line.strip_prefix(indent)?))
        .collect()
    else {
        return;
    };
    let Some(mut widths): Option<Vec<_>> =
        rows[1].iter().map(|cell| separator_width(cell)).collect()
    else {
        return;
    };
    for (index, row) in rows.iter().enumerate() {
        if row.len() != widths.len() {
            return;
        }
        if index != 1 {
            for (width, cell) in widths.iter_mut().zip(row) {
                *width = (*width).max(str_display_width(cell));
            }
        }
    }

    for (index, (row, line)) in rows.iter().zip(result).enumerate() {
        line.clear();
        line.push_str(indent);
        line.push('|');
        for (cell, &width) in row.iter().zip(&widths) {
            line.push(' ');
            if index == 1 {
                let left = cell.starts_with(':');
                let right = cell.ends_with(':');
                if left {
                    line.push(':');
                }
                line.push_str(&"-".repeat(width - usize::from(left) - usize::from(right)));
                if right {
                    line.push(':');
                }
            } else {
                line.push_str(cell);
                line.push_str(&" ".repeat(width - str_display_width(cell)));
            }
            line.push_str(" |");
        }
        // The desktop bridge splits on LF, leaving CR and trailing spaces on each row.
        let source = &block[index];
        line.push_str(&source[source.trim_end_matches([' ', '\t', '\r']).len()..]);
    }
}

/// Terminal display width of a string (handles CJK fullwidth characters as width 2).
#[must_use]
pub fn str_display_width(s: &str) -> usize {
    s.chars().map(char_display_width).sum()
}

/// Terminal display width of a single Unicode character.
#[must_use]
pub const fn char_display_width(ch: char) -> usize {
    let cp = ch as u32;
    if ch.is_control() || (cp >= 0x0300 && cp <= 0x036F) || cp == 0x200B || cp == 0xFEFF {
        return 0;
    }
    if matches!(
        cp,
        0x1100..=0x115F
            | 0x2329..=0x232A
            | 0x2E80..=0x303E
            | 0x3040..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7AF
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF01..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1FAFF
            | 0x20000..=0x2FFFD
            | 0x30000..=0x3FFFD
    ) {
        2
    } else {
        1
    }
}
