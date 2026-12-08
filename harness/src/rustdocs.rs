use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::{Duration, Instant},
};

use regex::Regex;
use serde::Serialize;

use crate::{check::limit, process};

const CRATES: &[&str] = &["std", "core", "alloc"];
const CONCEPTS: &[(&str, &[&str])] = &[
    ("文件", &["file", "fs"]),
    ("锁", &["lock"]),
    ("尝试", &["try"]),
    ("阻塞", &["try"]),
    ("被挡住", &["try"]),
    ("解锁", &["unlock"]),
    ("排他", &["exclusive"]),
    ("共享", &["shared"]),
    ("写锁", &["write"]),
    ("读锁", &["read"]),
    ("中毒", &["poison"]),
    ("恢复", &["inner"]),
    ("降级", &["downgrade"]),
    ("长度", &["len", "metadata"]),
    ("分配", &["alloc", "allocation", "capacity"]),
    ("零初始化", &["zeroed", "zero"]),
    ("格式", &["format", "fmt", "display"]),
    ("缓冲", &["buffer", "buf"]),
    ("迭代", &["iter", "iterator"]),
    ("路径", &["path"]),
    ("借用", &["borrow"]),
    ("切片", &["slice"]),
    ("时间", &["time", "times", "timestamp"]),
    ("展开", &["unwrap"]),
];
const COMMON: &[&str] = &[
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Eq",
    "Fn",
    "FnMut",
    "FnOnce",
    "Option",
    "PartialEq",
    "Result",
    "Send",
    "Sync",
    "Sized",
    "Unpin",
];

static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"href="([\w/]+(?:[/.][\w]+)*\.html)""#).unwrap());
static IDENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_][A-Za-z_0-9]*").unwrap());
static QUALIFIED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:std|core|alloc)(?:::[A-Za-z_][A-Za-z_0-9]*)+").unwrap());
static RECEIVER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Za-z_][A-Za-z_0-9]*)::").unwrap());
static VERSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b1\.(\d+)(?:\.(\d+))?\b").unwrap());
static TARGET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bRust\s+(?:version\s+)?v?(1\.\d+(?:\.\d+)?)\b").unwrap());
static STABLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"title="Stable since Rust version (1\.\d+\.\d+)"#).unwrap());
static METHOD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<section id="(?:method|tymethod)\.([A-Za-z0-9_]+)(?:-\d+)?"[^>]*>(.*?)</section>"#,
    )
    .unwrap()
});
static DECL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<(?:pre|h4) class="[^"]*(?:item-decl|code-header)[^"]*"[^>]*>(.*?)</(?:pre|h4)>"#,
    )
    .unwrap()
});
static PARAGRAPH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<p>(.*?)</p>").unwrap());
static EXAMPLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)<pre class="[^"]*rust-example-rendered[^"]*"><code>(.*?)</code>"#).unwrap()
});
static NOISE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)<a\b[^>]*class="[^"]*(?:tooltip|doc-anchor)[^"]*"[^>]*>.*?</a>"#).unwrap()
});
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());

#[derive(Clone, Serialize)]
pub struct Reference {
    pub api: String,
    pub stable_since: String,
    #[serde(skip)]
    pub signature: String,
    #[serde(skip)]
    description: String,
    #[serde(skip)]
    example: String,
}

#[derive(Serialize)]
pub struct Docs {
    pub status: &'static str,
    pub rustc: Option<String>,
    pub runtime_version_override: bool,
    pub apis: Vec<Reference>,
}

fn words(text: &str) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    for identifier in IDENT.find_iter(text) {
        for word in identifier.as_str().split('_') {
            let mut start = 0;
            let chars = word.as_bytes();
            for index in 1..chars.len() {
                if chars[index].is_ascii_uppercase()
                    && (chars[index - 1].is_ascii_lowercase()
                        || (chars[index - 1].is_ascii_uppercase()
                            && chars.get(index + 1).is_some_and(u8::is_ascii_lowercase)))
                {
                    result.insert(word[start..index].to_ascii_lowercase());
                    start = index;
                }
            }
            if !word.is_empty() {
                result.insert(word[start..].to_ascii_lowercase());
            }
        }
    }
    result
}

fn version(text: &str) -> Option<(u32, u32)> {
    let fields = VERSION.captures(text)?;
    Some((
        fields[1].parse().ok()?,
        fields.get(2).map_or("0", |m| m.as_str()).parse().ok()?,
    ))
}

fn clean(html: &str, max: usize) -> String {
    let without_tooltips = NOISE.replace_all(html, "");
    let plain = TAG.replace_all(&without_tooltips, "");
    plain
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
        .replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max)
        .collect()
}

fn index(root: &Path) -> BTreeMap<String, Vec<(&str, String, String)>> {
    let mut pages = BTreeMap::<String, Vec<_>>::new();
    for &krate in CRATES {
        let Ok(source) = fs::read_to_string(root.join(krate).join("all.html")) else {
            continue;
        };
        for link in LINK.captures_iter(&source) {
            let path = &link[1];
            let filename = path.rsplit('/').next().unwrap_or(path);
            let Some((kind, name)) = filename
                .strip_suffix(".html")
                .and_then(|name| name.split_once('.'))
            else {
                continue;
            };
            if matches!(
                kind,
                "struct" | "enum" | "union" | "trait" | "type" | "primitive" | "fn"
            ) {
                pages
                    .entry(name.into())
                    .or_default()
                    .push((krate, path.into(), kind.into()));
            }
        }
    }
    pages
}

fn references(root: &Path, krate: &str, link: &str, kind: &str, name: &str) -> Vec<Reference> {
    let Ok(source) = fs::read_to_string(root.join(krate).join(link)) else {
        return Vec::new();
    };
    let header = source
        .split_once("id=\"main-content\"")
        .map_or(source.as_str(), |(_, header)| header);
    let inherent = header
        .split("id=\"trait-implementations\"")
        .next()
        .unwrap_or(header);
    let methods: Vec<_> = METHOD.captures_iter(inherent).collect();
    let module = link.rsplit_once('/').map_or(krate.to_owned(), |(dir, _)| {
        format!("{krate}::{}", dir.replace('/', "::"))
    });
    let path = if kind == "primitive" {
        name.into()
    } else {
        format!("{module}::{name}")
    };
    let heading = &inherent[..methods
        .first()
        .map_or(inherent.len(), |cap| cap.get(0).unwrap().start())];
    let mut sections = vec![(path.clone(), heading, heading)];
    for (index, method) in methods.iter().enumerate() {
        let end = methods
            .get(index + 1)
            .map_or(inherent.len(), |cap| cap.get(0).unwrap().start());
        sections.push((
            format!("{path}::{}", &method[1]),
            method.get(2).unwrap().as_str(),
            &inherent[method.get(0).unwrap().end()..end],
        ));
    }
    sections
        .into_iter()
        .filter_map(|(api, heading, body)| {
            let declaration = DECL.captures(heading)?;
            let metadata = &heading[..declaration.get(0)?.start()];
            if metadata.contains("class=\"stab unstable\"") {
                return None;
            }
            let stable_since = STABLE.captures(metadata)?[1].to_owned();
            let docs = body
                .split_once("class=\"docblock\"")
                .map_or("", |(_, docs)| docs);
            let docs = docs.split("</details>").next().unwrap_or(docs);
            let description = PARAGRAPH
                .captures_iter(docs)
                .take(2)
                .map(|cap| clean(&cap[1], 190))
                .collect::<Vec<_>>()
                .join(" ");
            let example = EXAMPLE
                .captures(docs)
                .map_or(String::new(), |cap| clean(&cap[1], 380));
            Some(Reference {
                api,
                stable_since,
                signature: clean(&declaration[1], 380),
                description,
                example,
            })
        })
        .collect()
}

fn choose(root: &Path, prompt: &str, runtime_version: bool) -> Vec<Reference> {
    let pages = index(root);
    let identifiers: BTreeSet<_> = IDENT
        .find_iter(prompt)
        .map(|value| value.as_str())
        .collect();
    let qualifiers: Vec<_> = QUALIFIED
        .find_iter(prompt)
        .map(|value| value.as_str())
        .collect();
    let receivers = qualified_receivers(prompt);
    let target = (!runtime_version)
        .then(|| TARGET.captures(prompt))
        .flatten()
        .and_then(|cap| version(&cap[1]));
    let translated: BTreeSet<_> = CONCEPTS
        .iter()
        .filter(|(key, _)| prompt.contains(key))
        .flat_map(|(_, values)| values.iter().copied())
        .collect();
    let mut concepts = words(prompt);
    concepts.extend(translated.iter().map(|s| (*s).to_owned()));
    let mut candidates = Vec::new();
    let mut seen = BTreeSet::new();
    for value in IDENT.find_iter(prompt) {
        let name = value.as_str();
        if pages.contains_key(name) && !COMMON.contains(&name) && seen.insert(name.to_owned()) {
            candidates.push(name.to_owned());
        }
        if name.chars().next().is_some_and(char::is_uppercase) {
            for (original, other, term) in [("Read", "Write", "write"), ("Write", "Read", "read")] {
                if name.contains(original) && translated.contains(term) {
                    let sibling = name.replacen(original, other, 1);
                    if pages.contains_key(&sibling) && seen.insert(sibling.clone()) {
                        candidates.push(sibling);
                    }
                }
            }
        }
    }
    for name in pages
        .keys()
        .filter(|name| name.chars().next().is_some_and(char::is_uppercase))
    {
        let parts = words(name);
        if parts.len() > 1
            && parts.iter().all(|part| translated.contains(part.as_str()))
            && seen.insert(name.clone())
        {
            candidates.push(name.clone());
        }
    }
    let mut ranked = Vec::new();
    let windows_share_mode = prompt.to_ascii_lowercase().contains("windows")
        && identifiers.contains("OpenOptions")
        && (prompt.contains("共享模式")
            || prompt.to_ascii_lowercase().contains("share mode")
            || identifiers.contains("share_mode"));
    if windows_share_mode {
        ranked.extend(
            references(
                root,
                "std",
                "os/windows/fs/trait.OpenOptionsExt.html",
                "trait",
                "OpenOptionsExt",
            )
            .into_iter()
            .filter(|reference| reference.api.ends_with("::share_mode"))
            .filter(|reference| {
                target.is_none_or(|target| {
                    version(&reference.stable_since).is_some_and(|since| since <= target)
                })
            })
            .map(|reference| (100, reference)),
        );
    }
    for name in candidates.iter().take(24) {
        let Some((krate, link, kind)) = pages[name].iter().min_by_key(|(krate, link, _)| {
            let module = link
                .rsplit_once('/')
                .map_or((*krate).to_owned(), |(path, _)| {
                    format!("{krate}::{}", path.replace('/', "::"))
                });
            (
                !qualifiers.iter().any(|path| path.starts_with(&module)),
                module.matches("::").count(),
                CRATES
                    .iter()
                    .position(|candidate| candidate == krate)
                    .unwrap_or(usize::MAX),
            )
        }) else {
            continue;
        };
        if kind == "primitive" && !receivers.contains(name.as_str()) {
            continue;
        }
        let mut items = Vec::new();
        for reference in references(root, krate, link, kind, name) {
            if target.is_some_and(|target| {
                version(&reference.stable_since).is_some_and(|since| since > target)
            }) {
                continue;
            }
            let method = reference.api.rsplit("::").next().unwrap_or(&reference.api);
            let explicit = identifiers.contains(method);
            let method_words = words(method);
            let hits = concepts.intersection(&method_words).count() as i32;
            let page = method == name;
            if (page && kind == "primitive") || (!explicit && hits == 0 && kind != "fn") {
                continue;
            }
            let mut score = 8 * hits
                + 22 * i32::from(explicit)
                + (if page {
                    8
                } else if explicit {
                    14
                } else {
                    0
                });
            score += 12 * i32::from(translated.contains(method));
            score += 6 * method_words
                .iter()
                .filter(|word| translated.contains(word.as_str()))
                .count() as i32;
            if name == "File"
                && concepts.contains("lock")
                && matches!(method, "try_lock" | "try_lock_shared" | "unlock")
            {
                score += 40;
            }
            if !explicit
                && concepts.contains("exclusive")
                && !concepts.contains("shared")
                && method_words.contains("shared")
            {
                score -= 20;
            }
            items.push((score, reference));
        }
        items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.api.cmp(&b.1.api)));
        ranked.extend(items.into_iter().take(4));
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.api.cmp(&b.1.api)));
    let mut used = BTreeSet::new();
    let mut result: Vec<_> = ranked
        .into_iter()
        .map(|(_, reference)| reference)
        .filter(|reference| used.insert(reference.api.clone()))
        .take(8)
        .collect();
    let mut related = Vec::new();
    for reference in &result {
        for name in IDENT
            .find_iter(&reference.signature)
            .map(|entry| entry.as_str())
        {
            let Some((krate, link, kind)) =
                pages
                    .get(name)
                    .into_iter()
                    .flatten()
                    .find(|(krate, link, kind)| {
                        kind == "enum"
                            && reference.api.starts_with(&format!(
                                "{krate}::{}",
                                link.split('/').next().unwrap_or("")
                            ))
                    })
            else {
                continue;
            };
            if let Some(doc) = references(root, krate, link, kind, name).into_iter().next() {
                if target.is_none_or(|target| {
                    version(&doc.stable_since).is_some_and(|since| since <= target)
                }) && used.insert(doc.api.clone())
                {
                    related.push(doc);
                }
            }
        }
    }
    related.truncate(2);
    result.truncate(8 - related.len());
    result.extend(related);
    result
}

fn qualified_receivers(prompt: &str) -> BTreeSet<&str> {
    RECEIVER
        .captures_iter(prompt)
        .filter_map(|cap| cap.get(1).map(|name| name.as_str()))
        .collect()
}

pub fn lookup(
    prompt: &str,
    enabled: bool,
    runtime_version: bool,
    deadline: Option<Instant>,
) -> Docs {
    let mut docs = Docs {
        status: "DISABLED",
        rustc: None,
        runtime_version_override: runtime_version,
        apis: Vec::new(),
    };
    if !enabled {
        return docs;
    }
    docs.status = "UNAVAILABLE";
    let probe = |arguments: &[&str], seconds| {
        let mut command = process::tool("RUSTC");
        command.args(arguments).current_dir(env::temp_dir());
        let output = process::run(
            &mut command,
            limit(seconds, deadline).min(Duration::from_secs(4)),
            16_000,
        )
        .ok()?;
        output
            .status?
            .success()
            .then(|| output.log.trim().to_owned())
    };
    let (Some(sysroot), Some(version)) =
        (probe(&["--print", "sysroot"], 4), probe(&["--version"], 4))
    else {
        return docs;
    };
    let root = PathBuf::from(sysroot).join("share/doc/rust/html");
    docs.rustc = Some(version);
    if !root.join("std/all.html").is_file() {
        return docs;
    }
    docs.apis = choose(&root, prompt, runtime_version);
    docs.status = if docs.apis.is_empty() {
        "NO_MATCH"
    } else {
        "USED"
    };
    docs
}

impl Docs {
    pub fn context(&self, prompt: &str, for_tests: bool) -> String {
        if self.apis.is_empty() {
            return String::new();
        }
        let mut result = if self.runtime_version_override {
            format!(
                "本次评测 API 以本机判题工具链 {} 为准，保持题面行为约束。",
                self.rustc.as_deref().unwrap_or("")
            )
        } else {
            "本机标准库 API 参考。题面 Rust 版本和行为优先。".into()
        };
        let identifiers: BTreeSet<_> = IDENT
            .find_iter(prompt)
            .map(|value| value.as_str())
            .collect();
        for reference in &self.apis {
            result.push_str(&format!(
                "\n\n{} (stable {})\n{}",
                reference.api, reference.stable_since, reference.signature
            ));
            let method = reference.api.rsplit("::").next().unwrap_or("");
            if !for_tests
                || (reference.api.matches("::").count() > 2 && identifiers.contains(method))
            {
                result.push_str(&format!("\n{}", reference.description));
            }
            if !for_tests && !reference.example.is_empty() {
                result.push_str(&format!("\nExample: {}", reference.example));
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_types_in_signatures_are_not_method_receivers() {
        let prompt = "fn get(key: &str) -> usize; choose File::open";
        assert_eq!(qualified_receivers(prompt), BTreeSet::from(["File"]));
        let prompt = "Use std::primitive::f64::next_up and str::get.";
        assert!(qualified_receivers(prompt).is_superset(&BTreeSet::from(["f64", "str"])));
    }
}
