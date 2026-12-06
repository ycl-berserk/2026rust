"""Find relevant stable APIs in the standard library docs shipped with rustc."""

import html
import os
import re
import subprocess
import tempfile
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path


CRATES = ("std", "core", "alloc")
DOC_LINK = re.compile(r'href="([\w/]+(?:[/.][\w]+)*\.html)"')
SYMBOL = re.compile(r"\b(?:[A-Z][A-Za-z0-9_]+|[iu](?:8|16|32|64|128|size)|f(?:32|64))\b")
IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
CAMEL = re.compile(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])")
VERSION = re.compile(r"\b1\.(\d+)(?:\.(\d+))?\b")
TARGET_VERSION = re.compile(r"\bRust\s+(?:version\s+)?v?(1\.\d+(?:\.\d+)?)\b", re.I)
STABLE = re.compile(r'title="Stable since Rust version (1\.\d+\.\d+)')
METHOD = re.compile(r'<section id="method\.([a-zA-Z0-9_]+(?:-\d+)?)"[^>]*>(.*?)</section>', re.S)
DECL = re.compile(r'<(?:pre|h4) class="[^"]*(?:item-decl|code-header)[^"]*"[^>]*>(.*?)</(?:pre|h4)>', re.S)
PARAGRAPH = re.compile(r"<p>(.*?)</p>", re.S)
EXAMPLE = re.compile(r'<pre class="[^"]*rust-example-rendered[^"]*"><code>(.*?)</code>', re.S)
NOISE = re.compile(r'<a\b[^>]*class="[^"]*(?:tooltip|doc-anchor)[^"]*"[^>]*>.*?</a>', re.S)
CONCEPTS = {
    "分配": {"alloc", "allocation", "capacity"}, "零初始化": {"zeroed", "zero"},
    "格式": {"format", "fmt", "display"}, "缓冲": {"buffer", "buf"},
    "时间": {"time", "times", "timestamp", "modified", "accessed"}, "文件": {"file", "fs"},
    "锁": {"lock", "locked"}, "锁忙": {"try"}, "降级": {"downgrade"}, "切片": {"slice"},
    "尝试": {"try"}, "阻塞": {"try"}, "解锁": {"unlock"}, "长度": {"len", "metadata"}, "排他": {"exclusive"},
    "写锁": {"write"}, "读锁": {"read"}, "中毒": {"poison"}, "恢复": {"inner"},
    "迭代": {"iter", "iterator"}, "借用": {"borrow"}, "路径": {"path"},
}
COMMON_TYPES = {"Clone", "Copy", "Debug", "Default", "Eq", "Fn", "FnMut", "FnOnce",
                "Option", "PartialEq", "Result", "Send", "Sync", "Sized", "Unpin"}
STOP_WORDS = {"and", "as", "for", "from", "fn", "or", "rust", "std", "the", "with"}


@dataclass(frozen=True)
class Reference:
    api: str
    signature: str
    stable_since: str
    description: str
    example: str


@lru_cache(maxsize=4)
def installed_docs(rustc, _toolchain):
    # Probe outside the repository, like the Cargo check project.
    try:
        with tempfile.TemporaryDirectory(prefix="harness-rustdoc-") as directory:
            sysroot = subprocess.check_output([rustc, "--print", "sysroot"], cwd=directory,
                                              text=True, stderr=subprocess.DEVNULL, timeout=4).strip()
            version = subprocess.check_output([rustc, "--version"], cwd=directory,
                                              text=True, stderr=subprocess.DEVNULL, timeout=4).strip()
        root = Path(sysroot) / "share" / "doc" / "rust" / "html"
        if any((root / crate / "all.html").is_file() for crate in CRATES):
            return root, version
    except (OSError, subprocess.SubprocessError):
        pass
    return None, None


def words(text):
    return {part.lower() for ident in IDENT.findall(text) for part in CAMEL.split(ident.replace("_", " "))
            for part in part.split() if len(part) > 1} - STOP_WORDS


def text(fragment, compact=True):
    cleaned = html.unescape(re.sub(r"<[^>]+>", "", NOISE.sub("", fragment)))
    return " ".join(cleaned.split()) if compact else cleaned.strip()


def version_tuple(version):
    match = VERSION.search(version)
    return (int(match[1]), int(match[2] or 0)) if match else None


@lru_cache(maxsize=4)
def index(root):
    pages = {}
    for crate in CRATES:
        try:
            source = (root / crate / "all.html").read_text(encoding="utf-8")
        except (OSError, UnicodeError):
            continue
        for link in DOC_LINK.findall(source):
            if link.startswith("/"):
                continue
            file = Path(link).name
            kind, _, item = file.removesuffix(".html").partition(".")
            if kind in {"struct", "enum", "union", "trait", "type", "primitive", "fn"}:
                pages.setdefault(item, []).append((crate, link, kind))
    return pages


@lru_cache(maxsize=48)
def page_references(root, crate, link, kind):
    try:
        source = (root / crate / link).read_text(encoding="utf-8")
    except (OSError, UnicodeError):
        return ()
    header = source.split('id="main-content"', 1)[-1]
    inherent = header.split('id="trait-implementations"', 1)[0]
    methods = list(METHOD.finditer(inherent))
    name = Path(link).stem.split(".", 1)[1]
    module = "::".join((crate, *Path(link).parts[:-1]))
    path = name if kind == "primitive" else f"{module}::{name}"
    page = header[:methods[0].start()] if methods else header
    sections = [(path, page, page)]
    sections.extend((f"{path}::{match[1].split('-')[0]}", match[2], inherent[match.end():end])
                    for match, end in zip(methods, [m.start() for m in methods[1:]] + [len(inherent)]))
    references = []
    for api, heading, body in sections:
        declaration = DECL.search(heading)
        if not declaration:
            continue
        metadata = heading[:declaration.start()]
        stable = STABLE.search(metadata)
        if not stable or 'class="stab unstable"' in metadata:
            continue
        # The next method's docs and blanket implementations are outside the item's docblock.
        _, _, docs = body.partition('class="docblock"')
        docs = docs.split("</details>", 1)[0]
        example = EXAMPLE.search(docs)
        paragraphs = PARAGRAPH.findall(docs)[:2]
        references.append(Reference(api, text(declaration[1])[:380], stable[1],
                                    " ".join(text(p) for p in paragraphs)[:360],
                                    text(example[1], compact=False)[:400] if example else ""))
    return tuple(references)


def lookup(prompt, *, runtime_version=False):
    root, rustc = installed_docs(os.environ.get("RUSTC", "rustc"), os.environ.get("RUSTUP_TOOLCHAIN"))
    if root is None:
        return "UNAVAILABLE", rustc, []
    found = select_references(root, prompt, runtime_version=runtime_version)
    return "USED" if found else "NO_MATCH", rustc, found


def select_references(root, prompt, *, runtime_version=False):
    pages = index(root)
    symbols = list(dict.fromkeys(SYMBOL.findall(prompt)))
    identifiers = set(IDENT.findall(prompt))
    qualified = set(re.findall(r"\b(?:std|core|alloc)(?:::[A-Za-z_][A-Za-z0-9_]*)+", prompt))
    imported_modules = {path.rsplit("::", 1)[0] for path in qualified}
    concepts = words(prompt)
    translated = set()
    for term, related in CONCEPTS.items():
        if term in prompt:
            translated.update(related)
    concepts.update(translated)
    version_match = TARGET_VERSION.search(prompt)
    target = version_tuple(version_match[1]) if version_match and not runtime_version else None
    compound = [name for name in pages if name[0].isupper()
                and len(terms := words(name)) > 1 and terms <= translated]
    owners = [CAMEL.split(name)[0] for name in compound[:5]]
    sibling_types = []
    for name in symbols:
        parts = CAMEL.split(name)
        for current, sibling in (("Read", "Write"), ("Write", "Read")):
            if current in parts and sibling.lower() in translated:
                candidate = "".join(sibling if part == current else part for part in parts)
                if candidate in pages:
                    sibling_types.append(candidate)
    names = list(dict.fromkeys(symbols + ["_".join(CAMEL.split(name)).lower() for name in symbols
                                          if len(CAMEL.split(name)) > 1]
                               + sibling_types + [path.rsplit("::", 1)[1] for path in sorted(qualified)]
                               + compound[:5] + owners))
    ranked = []
    for name in names[:32]:
        options = pages.get(name, ())
        def location_rank(page):
            parts = (page[0], *Path(page[1]).parts[:-1])
            module = "::".join(parts)
            return (f"{module}::{name}" not in qualified,
                    not any(path == module or path.startswith(f"{module}::") for path in qualified),
                    len(parts), CRATES.index(page[0]), page[1])

        ordered = sorted(options, key=location_rank)
        if not ordered:
            continue
        crate, link, kind = ordered[0]
        items = []
        for item in page_references(root, crate, link, kind):
            since = version_tuple(item.stable_since)
            if target and since > target:
                continue
            method = item.api.rsplit("::", 1)[-1]
            explicit = method in identifiers or item.api in qualified
            method_words = words(method)
            name_hits = len(concepts & method_words)
            is_page = item.api == name or item.api.endswith(f"::{name}")
            if name in COMMON_TYPES or (is_page and kind == "primitive"):
                continue
            if not explicit and not (name_hits or kind == "fn"):
                continue
            score = 8 * name_hits + 22 * explicit + 8 * is_page + 5 * (kind == "fn") + 12 * (method in translated)
            score += 6 * len(translated & method_words)
            if not explicit and "exclusive" in concepts and "shared" in method_words:
                score -= 20
            if not is_page and explicit:
                score += 14
            if kind == "fn" and item.api.rsplit("::", 1)[0] in imported_modules:
                score += 22
            if target and since[0] >= target[0] - 3:
                score += 9
            items.append((score, item))
        ranked.extend(sorted(items, key=lambda entry: (-entry[0], entry[1].api))[:3])
    found = []
    used = set()
    for _, item in sorted(ranked, key=lambda entry: (-entry[0], entry[1].api)):
        if item.api in used:
            continue
        used.add(item.api)
        found.append(item)
        if len(found) == 8:
            break
    related = []
    for item in found:
        for name in SYMBOL.findall(item.signature):
            for crate, link, kind in pages.get(name, ()):
                candidate_path = "::".join((crate, *Path(link).parts[:-1], name))
                if kind != "enum" or candidate_path in used:
                    continue
                if item.api.split("::")[:2] != candidate_path.split("::")[:2]:
                    continue
                for doc in page_references(root, crate, link, kind)[:1]:
                    if not target or version_tuple(doc.stable_since) <= target:
                        related.append(doc)
                        used.add(doc.api)
    return found[:8 - min(len(related), 2)] + related[:2]


def format_references(rustc, references, *, runtime_version=False):
    policy = ("本次评测明确采用本机工具链版本；按题面的行为约束实现，API 以此工具链为准。"
              if runtime_version else "以下为 API 参考，题面要求的 Rust 版本和行为约束优先。")
    blocks = [f"本机 Rust 标准库文档（{rustc}）。{policy}"]
    for item in references:
        excerpt = f"{item.api} (stable since {item.stable_since})\n{item.signature}\n{item.description}"
        if item.example:
            excerpt += f"\nExample: {item.example}"
        blocks.append(excerpt)
    return "\n\n".join(blocks)
