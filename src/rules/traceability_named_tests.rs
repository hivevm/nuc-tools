//! `traceability/named-tests` (API-named-tests-exist-and-cite): each test an accepted project ADR's
//! *Enforcement* names is defined, in the file the text names where it names one, and a Rust test
//! of that name carries a `Verifies:` marker citing the ADR. It reads the names and the files as
//! `scripts/check-named-tests.sh` and `scripts/check-named-test-markers.sh` of mbrigl/opamp-fleet
//! read them, and the markers as the traceability rules do ([`traceability::cited`]). No template
//! release names the rule, so it ships off.

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr;
use crate::bash;
use crate::finding::Finding;
use crate::traceability;
use regex::bytes::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

pub const RULE_ID: &str = "traceability/named-tests";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["undefined", "elsewhere", "unmarked"],
    explain: "Each test an accepted project ADR names in its ## Enforcement section, a code span of \
              lower-case words joined by three or more underscores, is defined: a line of a file \
              git does not ignore, but a Markdown file, starts with the name, after 'pub', 'fn' \
              and the like, and then '(', ':', or '<'. Where the text names the test's file, by \
              ' in ' or ' (' and a path in a code span, or by a path and a colon before the names \
              of a list item, a named file defines it. Each Rust test of that name, a function \
              whose comments and attributes above it hold #[test] or a path ending in ::test, or \
              one a macro of its file turns into tests, carries a 'Verifies:' marker citing the \
              ADR in that block. NUC- ADRs and ADRs of another status are not read. The rule \
              ships off: it runs only where the rules of nuc.toml name it, and no template \
              release up to v0.19.0 names it (API-named-tests-exist-and-cite).",
    // API-named-tests-exist-and-cite joins at its acceptance: every entry of a `decides` names an
    // accepted ADR.
    decides: &["NUC-decisions-cite-tests §3"],
    reads: &[Input::Adr, Input::TextFiles],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// One name of a test an *Enforcement* gives: its line in the ADR, and the paths the text names
/// for its file, none where it names none.
struct Named {
    line: usize,
    name: String,
    paths: Vec<String>,
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    let mut named: Vec<(String, Vec<Named>)> = Vec::new();
    for (file, header) in adr::named_headers(&inputs.adr) {
        // A NUC- ADR's tests are nuc's; a proposed ADR may name a test still to come.
        if file.starts_with("NUC-")
            || !bash::contains(header.field("Status").unwrap_or(b""), "🟢".as_bytes())
        {
            continue;
        }
        let names = enforcement(&inputs.adr[file]);
        if !names.is_empty() {
            named.push((file.to_owned(), names));
        }
    }
    if named.is_empty() {
        return Vec::new();
    }
    let wanted: BTreeSet<&str> = named
        .iter()
        .flat_map(|(_, names)| names.iter().map(|n| n.name.as_str()))
        .collect();
    let defined = definitions(&inputs.text_files, &wanted);
    let mut findings = Vec::new();
    let mut want: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (file, names) in &named {
        let id = file.strip_suffix(".md").unwrap_or(file);
        for named in names {
            want.entry(&named.name).or_default().insert(id);
            let finding = |reason, message| Finding {
                rule: RULE_ID,
                reason,
                file: format!("docs/adr/{file}"),
                line: Some(named.line),
                message,
            };
            let Some(files) = defined.get(&named.name) else {
                findings.push(finding(
                    "undefined",
                    format!(
                        "its Enforcement names '{}', which no file defines — name the test that \
                         holds the decision",
                        named.name
                    ),
                ));
                continue;
            };
            if named.paths.is_empty() || files.iter().any(|f| names_file(&named.paths, f)) {
                continue;
            }
            let paths: Vec<String> = named.paths.iter().map(|p| format!("'{p}'")).collect();
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            findings.push(finding(
                "elsewhere",
                format!(
                    "its Enforcement names '{}' in {}, which does not define it; {} does — name \
                     the file that does",
                    named.name,
                    paths.join(" or "),
                    files.join(", ")
                ),
            ));
        }
    }
    findings.extend(unmarked(&inputs.text_files, &want));
    findings
}

/// Whether one of the paths names the file: the file's path is the path or ends in `/` and the
/// path; a path that ends in `/` names each file below it.
fn names_file(paths: &[String], file: &str) -> bool {
    paths.iter().any(|path| {
        if path.ends_with('/') {
            file.starts_with(path.as_str()) || file.contains(&format!("/{path}"))
        } else {
            file == path || file.ends_with(&format!("/{path}"))
        }
    })
}

/// A pattern of the bytes, compiled once.
fn pattern(cell: &'static OnceLock<Regex>, text: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(text).expect("a valid pattern"))
}

/// Whether the text of a code span is a test's name: lower-case words joined by three or more
/// underscores, the first starting with a letter.
fn is_test_name(word: &[u8]) -> bool {
    let words: Vec<&[u8]> = word.split(|&b| b == b'_').collect();
    words.len() >= 4
        && words[0].first().is_some_and(u8::is_ascii_lowercase)
        && words.iter().all(|w| {
            !w.is_empty()
                && w.iter()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Whether the text of a code span is a path: it ends in a dot and an extension, or in a `/`.
fn is_path(word: &[u8]) -> bool {
    static PATH: OnceLock<Regex> = OnceLock::new();
    pattern(&PATH, r"(?-u)^(?:[^ \t]*[^ \t/]\.[A-Za-z0-9]+|[^ \t]+/)$").is_match(word)
}

/// The names of tests the `## Enforcement` section of an ADR gives, each with its line and the
/// file the text names for it, as `named_in_enforcement` of `scripts/check-named-tests.sh` reads
/// them: the section read as one text, each code span a token, and the text between two tokens
/// joining them (API-named-tests-exist-and-cite §3, §4).
fn enforcement(text: &[u8]) -> Vec<Named> {
    static JOIN: OnceLock<Regex> = OnceLock::new();
    static COLON: OnceLock<Regex> = OnceLock::new();
    static PLACE: OnceLock<Regex> = OnceLock::new();
    static RUN: OnceLock<Regex> = OnceLock::new();
    let join = pattern(
        &JOIN,
        r"(?-u)^(?:\]\([^)]*\))?(?:,|,?[ \t\n]+and)[ \t\n]+\[?$",
    );
    let colon = pattern(&COLON, r"(?-u)^(?:\]\([^)]*\))?:");
    let place = pattern(&PLACE, r"(?-u)^[ \t\n]+(?:in[ \t\n]+\[?|\()$");
    let run_of_names = pattern(&RUN, r"(?-u)^(?:,|,?[ \t\n]+and)[ \t\n]+$");

    let lines = bash::awk_lines(text);
    let Some(first) = lines.iter().position(|l| l.starts_with(b"## Enforcement")) else {
        return Vec::new();
    };
    let items = items(&lines[first..]);
    let body: Vec<u8> = lines[first..]
        .iter()
        .flat_map(|l| l.iter().copied().chain(std::iter::once(b'\n')))
        .collect();

    struct Token<'a> {
        word: &'a [u8],
        before: &'a [u8],
        line: usize,
        test: bool,
        path: Option<String>,
        listed: Vec<String>,
    }
    let mut tokens: Vec<Token> = Vec::new();
    let (mut pos, mut line) = (0, first + 1);
    let (mut prev_path, mut run, mut run_item) = (false, Vec::<String>::new(), usize::MAX);
    let (mut under, mut under_item) = (Vec::<String>::new(), None);
    while let Some((open, close)) = code_span(&body, pos) {
        let gap = &body[pos..open];
        let word = &body[open + 1..close];
        let rest = &body[close + 1..];
        pos = close + 1;
        line += gap.iter().filter(|&&b| b == b'\n').count();
        let item = items[line - first - 1];
        let test = is_test_name(word);
        let listed = if test && under_item == Some(item) {
            under.clone()
        } else {
            Vec::new()
        };
        let path = is_path(word);
        let mut linked = String::from_utf8_lossy(word).into_owned();
        if path {
            if let Some(target) = link_target(rest) {
                linked = target;
            }
            let joined = prev_path && join.is_match(gap);
            if joined && run_item == item {
                run.push(linked.clone());
            } else {
                run = vec![linked.clone()];
            }
            run_item = item;
            if colon.is_match(rest) {
                under = run.clone();
                under_item = Some(item);
            } else if !joined {
                // Another path without a colon leaves the names after it to no path.
                under_item = None;
            }
        }
        prev_path = path;
        if path
            && place.is_match(gap)
            && tokens.last().is_some_and(|t| t.test)
            && !linked.is_empty()
        {
            for k in (0..tokens.len()).rev() {
                if !tokens[k].test {
                    break;
                }
                tokens[k].path = Some(linked.clone());
                if k == 0 || !run_of_names.is_match(tokens[k].before) {
                    break;
                }
            }
        }
        tokens.push(Token {
            word,
            before: gap,
            line,
            test,
            path: None,
            listed,
        });
    }
    tokens
        .into_iter()
        .filter(|t| t.test)
        .map(|t| Named {
            line: t.line,
            name: String::from_utf8_lossy(t.word).into_owned(),
            paths: t.path.map_or(t.listed, |p| vec![p]),
        })
        .collect()
}

/// The first code span of the text from `pos` on, by the places of its two backticks, as
/// `` `[^`\n]*` `` matches it, leftmost.
fn code_span(text: &[u8], mut pos: usize) -> Option<(usize, usize)> {
    loop {
        let open = pos + text[pos..].iter().position(|&b| b == b'`')?;
        let close = open
            + 1
            + text[open + 1..]
                .iter()
                .position(|&b| b == b'`' || b == b'\n')?;
        if text[close] == b'`' {
            return Some((open, close));
        }
        pos = close;
    }
}

/// The list item, or the paragraph break, each line of the section belongs to, as a count of the
/// lines before it that open one: a list item, a blank line, or a heading.
fn items(lines: &[&[u8]]) -> Vec<usize> {
    let mut count = 0;
    lines
        .iter()
        .map(|line| {
            let blank = line.iter().all(|&b| b == b' ' || b == b'\t');
            if item_opens(line) || blank || line.starts_with(b"#") {
                count += 1;
            }
            count
        })
        .collect()
}

/// The target of the Markdown link the text after a path's code span opens, without its anchor and
/// its leading `./` and `../`: a path linked to its file is read by its link.
fn link_target(rest: &[u8]) -> Option<String> {
    static LINK: OnceLock<Regex> = OnceLock::new();
    let target = pattern(&LINK, r"(?-u)^\]\(([^)]*)\)")
        .captures(rest)?
        .get(1)?;
    let target = String::from_utf8_lossy(target.as_bytes());
    let mut target = target.split('#').next().unwrap_or("");
    while let Some(shorter) = target
        .strip_prefix("./")
        .or_else(|| target.strip_prefix("../"))
    {
        target = shorter;
    }
    Some(target.to_owned())
}

/// Whether a line opens a list item, as `^[ \t]*([-*+]|[0-9]+\.)([ \t]|$)` matches.
fn item_opens(line: &[u8]) -> bool {
    let rest = &line[line
        .iter()
        .take_while(|&&b| b == b' ' || b == b'\t')
        .count()..];
    let rest = match rest.first() {
        Some(b'-' | b'*' | b'+') => &rest[1..],
        Some(b'0'..=b'9') => {
            let digits = rest.iter().take_while(|b| b.is_ascii_digit()).count();
            match rest[digits..].strip_prefix(b".") {
                Some(rest) => rest,
                None => return false,
            }
        }
        _ => return false,
    };
    matches!(rest.first(), None | Some(b' ' | b'\t'))
}

/// The files that define each wanted name, a file not Markdown whose line starts, after blanks and
/// the words of a function's head, with the name and then `(`, `:`, or `<` (§5).
fn definitions(
    files: &BTreeMap<String, Vec<u8>>,
    wanted: &BTreeSet<&str>,
) -> BTreeMap<String, BTreeSet<String>> {
    static DEFINITION: OnceLock<Regex> = OnceLock::new();
    let definition = pattern(
        &DEFINITION,
        r"(?-u)^[[:space:]]*(?:pub(?:\([a-z]+\))?[[:space:]]+)?(?:(?:(?:async|const|unsafe)[[:space:]]+)*fn[[:space:]]+)?([a-z][a-z0-9_]*)[[:space:]]*[(:<]",
    );
    let mut defined: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (path, bytes) in files {
        if path.ends_with(".md") {
            continue;
        }
        for line in bash::awk_lines(bytes) {
            let Some(name) = definition.captures(line).and_then(|c| c.get(1)) else {
                continue;
            };
            let Ok(name) = std::str::from_utf8(name.as_bytes()) else {
                continue;
            };
            if wanted.contains(name) {
                defined
                    .entry(name.to_owned())
                    .or_default()
                    .insert(path.clone());
            }
        }
    }
    defined
}

/// One definition of a named function in a Rust file: its name, its line, the comments and
/// attributes of its block, and whether an attribute there makes it a test.
struct Definition<'a> {
    name: &'a [u8],
    line: usize,
    block: Vec<&'a [u8]>,
    test: bool,
}

/// Whether an attribute makes its function a test: `#[test]`, or a path that ends in `::test`, with
/// or without arguments.
fn is_test_attribute(line: &[u8]) -> bool {
    static TEST: OnceLock<Regex> = OnceLock::new();
    pattern(
        &TEST,
        r"(?-u)^#\[(?:[A-Za-z_][A-Za-z0-9_]*::)*test[ \t]*(?:\(|\])",
    )
    .is_match(line)
}

/// The line without its leading blanks and its trailing blanks and carriage returns, as the awk of
/// `scripts/check-named-test-markers.sh` trims it.
fn trimmed(line: &[u8]) -> &[u8] {
    let start = line
        .iter()
        .position(|&b| b != b' ' && b != b'\t')
        .unwrap_or(line.len());
    let end = line
        .iter()
        .rposition(|&b| !matches!(b, b' ' | b'\t' | b'\r'))
        .map_or(start, |i| i + 1);
    &line[start.min(end)..end]
}

/// Each definition of a named test in a Rust file whose block carries no marker citing an ADR that
/// names it, at the function's line, once per such ADR (§7, §8).
fn unmarked(
    files: &BTreeMap<String, Vec<u8>>,
    want: &BTreeMap<&str, BTreeSet<&str>>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (path, bytes) in files.iter().filter(|(path, _)| path.ends_with(".rs")) {
        let (definitions, passed) = rust_definitions(bytes, want);
        for definition in definitions {
            if !definition.test && !passed.contains(definition.name) {
                continue;
            }
            let name = String::from_utf8_lossy(definition.name);
            let cited: BTreeSet<&[u8]> = definition
                .block
                .iter()
                .flat_map(|line| traceability::cited(line))
                .collect();
            for id in &want[name.as_ref()] {
                if cited.contains(id.as_bytes()) {
                    continue;
                }
                findings.push(Finding {
                    rule: RULE_ID,
                    reason: "unmarked",
                    file: path.clone(),
                    line: Some(definition.line),
                    message: format!(
                        "{id} names '{name}' in its Enforcement, and this test carries no marker \
                         that cites it — add one to the comments above the test"
                    ),
                });
            }
        }
    }
    findings
}

/// The definitions of the wanted functions of a Rust file, each with its block, and the names the
/// file passes to a macro that makes tests, as the awk of `scripts/check-named-test-markers.sh`
/// reads them line by line.
fn rust_definitions<'a>(
    bytes: &'a [u8],
    want: &BTreeMap<&str, BTreeSet<&str>>,
) -> (Vec<Definition<'a>>, BTreeSet<Vec<u8>>) {
    static MACRO: OnceLock<Regex> = OnceLock::new();
    static CALL: OnceLock<Regex> = OnceLock::new();
    static CLOSE: OnceLock<Regex> = OnceLock::new();
    static STRING: OnceLock<Regex> = OnceLock::new();
    static FUNCTION: OnceLock<Regex> = OnceLock::new();
    let macro_rules = pattern(&MACRO, r"(?-u)^macro_rules![ \t]*([A-Za-z_][A-Za-z0-9_]*)");
    let call = pattern(&CALL, r"(?-u)^([A-Za-z_][A-Za-z0-9_]*)![ \t]*\(");
    let close = pattern(&CLOSE, r"(?-u)\)[ \t]*;?$");
    let string = pattern(&STRING, r#"(?-u)"(?:[^"\\]|\\.)*""#);
    let function = pattern(
        &FUNCTION,
        r"(?-u)^(?:pub(?:\([a-z]+\))?[ \t]+)?(?:(?:async|const|unsafe)[ \t]+)*fn[ \t]+([a-z_][a-z0-9_]*)",
    );
    let brackets = |text: &[u8]| {
        let count = |c: u8| text.iter().filter(|&&b| b == c).count() as i64;
        count(b'[') - count(b']')
    };
    let mut definitions: Vec<Definition> = Vec::new();
    let mut passed: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut test_macros: BTreeSet<&[u8]> = BTreeSet::new();
    let mut in_macro: Option<&[u8]> = None;
    let mut call_text: Option<Vec<u8>> = None;
    let mut block: Vec<&[u8]> = Vec::new();
    let mut depth = 0i64;
    for (i, raw) in bash::awk_lines(bytes).into_iter().enumerate() {
        let t = trimmed(raw);
        // The body of a macro_rules! definition, up to its closing brace at the start of a line.
        if let Some(name) = in_macro {
            if is_test_attribute(t) {
                test_macros.insert(name);
            }
            if raw.starts_with(b"}") {
                in_macro = None;
            }
        } else if let Some(name) = macro_rules.captures(t).and_then(|c| c.get(1)) {
            in_macro = Some(name.as_bytes());
        }
        // A call of a macro that makes tests, joined up to its closing `)` or `);`.
        let opens = call_text.is_none()
            && call
                .captures(t)
                .and_then(|c| c.get(1))
                .is_some_and(|name| test_macros.contains(name.as_bytes()));
        if opens || call_text.is_some() {
            let text = call_text.get_or_insert_with(Vec::new);
            text.push(b' ');
            text.extend_from_slice(t);
            if close.is_match(t) {
                passed.extend(passed_name(text));
                call_text = None;
            }
        }
        // The block above the next item. The depth of an attribute counts its brackets outside
        // string literals.
        let unquoted = string.replace_all(t, &b"\"\""[..]);
        if depth > 0 {
            block.push(t);
            depth += brackets(&unquoted);
            continue;
        }
        if t.starts_with(b"//") || t.starts_with(b"#[") {
            block.push(t);
            if t.starts_with(b"#[") {
                depth = brackets(&unquoted);
            }
            continue;
        }
        if let Some(name) = function.captures(t).and_then(|c| c.get(1)) {
            let name = name.as_bytes();
            if std::str::from_utf8(name).is_ok_and(|n| want.contains_key(n)) {
                definitions.push(Definition {
                    name,
                    line: i + 1,
                    test: block.iter().any(|l| is_test_attribute(l)),
                    block: block.clone(),
                });
            }
        }
        block.clear();
    }
    (definitions, passed)
}

/// The name a call of a macro passes: the last word of the call's text, its attributes left out.
fn passed_name(text: &[u8]) -> Option<Vec<u8>> {
    static ATTRIBUTE: OnceLock<Regex> = OnceLock::new();
    let text = pattern(&ATTRIBUTE, r"(?-u)#\[[^\]]*\]").replace_all(text, &b" "[..]);
    let after = text.iter().position(|&b| b == b'(').map_or(0, |i| i + 1);
    let last = text[after..]
        .split(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
        .rfind(|w| !w.is_empty())?;
    Some(last.to_vec())
}
