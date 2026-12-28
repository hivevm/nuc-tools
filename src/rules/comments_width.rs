//! The rules of the width of a line: `comments/width`, a comment line of code; `comments/python`,
//! a comment or docstring line of Python; `comments/proto`, a comment line of proto; and
//! `workflows/width`, every line of a workflow. Each holds its lines to 100 columns, the width of
//! `docs/prose-width`, where `nuc.toml` turns it on, and leaves out a file marked generated or
//! vendored (API-comment-width-rules-per-kind). They read files by their names, and lines, not the
//! language: a line of a heredoc or a string literal that starts with the marker counts as a
//! comment. They port no bash check of the template.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;

pub const RULE_ID: &str = "comments/width";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["wide"],
    explain: "A comment line of code is at most 100 columns, the width of docs/prose-width, so \
              that a diff shows the sentence that changed. It reads the files git lists, tracked \
              or new and not ignored, but those .gitattributes marks 'linguist-generated' or \
              'linguist-vendored' and those the blob list of the hooks pins. In .rs, .ts, \
              .tsx, .js, .jsx, .mjs, .cjs, .jsonc, and devcontainer.json a comment line starts \
              with // after its indentation, \
              or stands in a /* */ block; in .sh, .yml, .yaml, .toml, Dockerfile, CODEOWNERS, \
              and the files under .githooks/ it starts with #, a shebang on line 1 excepted. \
              Columns are characters. A line that cannot break, such as a link alone after its \
              marker, the '# Inputs:' line of a self-test, and a comment after code pass. The \
              rule is off until the rules of nuc.toml name it.",
    decides: &[],
    reads: &[Input::TextFiles, Input::Generated, Input::Vendored],
    since: EARLIEST,
    check: outcome,
};

/// The widest a comment line may be, in columns: that of `docs/prose-width`.
const WIDTH: usize = 100;

/// The family of comments a file holds, by its path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    /// `//` lines and `/* … */` blocks.
    Slashes,
    /// `#` lines.
    Hash,
}

/// The endings of the files of the `//` family.
const SLASH_ENDINGS: &[&str] = &[
    ".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".jsonc",
];

/// The endings of the files of the `#` family.
const HASH_ENDINGS: &[&str] = &[".sh", ".yml", ".yaml", ".toml"];

/// The family of the file at `path`, none for a file the rule does not read.
fn family(path: &str) -> Option<Family> {
    let name = path.rsplit('/').next().unwrap_or(path);
    if SLASH_ENDINGS.iter().any(|end| name.ends_with(end)) || name == "devcontainer.json" {
        Some(Family::Slashes)
    } else if HASH_ENDINGS.iter().any(|end| name.ends_with(end))
        || name == "Dockerfile"
        || name == "CODEOWNERS"
        || path.starts_with(".githooks/")
    {
        Some(Family::Hash)
    } else {
        None
    }
}

/// The comment lines of `text` of `family` that the rule holds, with their numbers: each line of
/// the family's comments, a shebang on line 1 and the `# Inputs:` line of a self-test left out.
fn comment_lines(text: &[u8], family: Family, self_test: bool) -> Vec<(usize, &[u8])> {
    let mut block = false;
    let mut found = Vec::new();
    for (i, line) in text.split(|&b| b == b'\n').enumerate() {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let body = line.trim_ascii_start();
        let comment = match family {
            Family::Slashes => {
                let opens = !block && body.starts_with(b"/*");
                let within = block || opens;
                if within {
                    // A block that opens on this line closes after its `/*`.
                    let after = if opens { &body[2..] } else { body };
                    block = !contains(after, b"*/");
                }
                within || body.starts_with(b"//")
            }
            Family::Hash => {
                body.starts_with(b"#")
                    && !(i == 0 && body.starts_with(b"#!"))
                    && !(self_test && line.starts_with(b"# Inputs:"))
            }
        };
        if comment {
            found.push((i + 1, line));
        }
    }
    found
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// Whether the comment line can break: a space outside the text of its links, in its text after
/// the marker, its repeats, the `!` of a doc comment, and the `*` of a block.
fn can_break(line: &[u8]) -> bool {
    let body = line.trim_ascii_start();
    let marker = body
        .iter()
        .take_while(|b| matches!(b, b'/' | b'#' | b'!' | b'*'))
        .count();
    super::docs_prose_width::can_break(body[marker..].trim_ascii_start())
}

/// The findings of `comments/width`, or its refusal of a comment line over 100 bytes that is no
/// valid UTF-8, whose columns it cannot count (API-comment-width-rules-per-kind §2, Q-1).
fn outcome(inputs: &Inputs) -> Outcome {
    held(inputs, RULE_ID, |file, text| {
        let family = family(file)?;
        let self_test = file.ends_with(".sh");
        Some(
            comment_lines(text, family, self_test)
                .into_iter()
                .map(|(n, line)| (n, line, Read::Comment))
                .collect(),
        )
    })
}

/// How the rest of a line is read for whether it can break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Read {
    /// After its comment marker.
    Comment,
    /// After its indentation and the quotes that open a docstring, where the line opens one.
    Docstring { opens: bool },
    /// As a line of a workflow (API-comment-width-rules-per-kind §11).
    Workflow,
}

/// The findings of rule `id` on the lines `lines_of` gives for each file it reads, the files
/// marked generated or vendored left out, or its refusal of a line over 100 bytes that is no
/// valid UTF-8.
fn held<'a>(
    inputs: &'a Inputs,
    id: &'static str,
    lines_of: impl Fn(&str, &'a [u8]) -> Option<Vec<(usize, &'a [u8], Read)>>,
) -> Outcome {
    let mut found = Vec::new();
    for (file, text) in &inputs.text_files {
        // Upstream's comments are upstream's, as a generator's are its own.
        if inputs.generated.contains(file) || inputs.vendored.contains(file) {
            continue;
        }
        let Some(lines) = lines_of(file, text) else {
            continue;
        };
        for (n, line, read) in lines {
            if line.len() <= WIDTH {
                continue;
            }
            // A workflow's line is any line; every other rule's is a comment line, as in 0.16.0.
            let (what, wrap) = match read {
                Read::Workflow => ("line", "line"),
                _ => ("comment line", "comment"),
            };
            let Ok(line) = std::str::from_utf8(line) else {
                return Outcome {
                    refusal: Some(format!(
                        "{file}:{n}: a {what} over 100 bytes is no valid UTF-8, whose columns nuc \
                         cannot count — not decided"
                    )),
                    ..Outcome::default()
                };
            };
            let width = line.chars().count();
            let breaks = match read {
                Read::Comment => can_break(line.as_bytes()),
                Read::Docstring { opens } => docstring_breaks(line, opens),
                Read::Workflow => workflow_breaks(line),
            };
            if width > WIDTH && breaks {
                found.push(Finding {
                    rule: id,
                    reason: "wide",
                    file: file.clone(),
                    line: Some(n),
                    message: format!("{width} columns — wrap the {wrap} at 100"),
                });
            }
        }
    }
    found.into()
}

pub const PYTHON_ID: &str = "comments/python";

pub const PYTHON: Rule = Rule {
    id: PYTHON_ID,
    reasons: &["wide"],
    explain: "A comment or docstring line of Python is at most 100 columns, the width of \
              docs/prose-width. It reads the .py files git lists, but those .gitattributes marks \
              'linguist-generated' or 'linguist-vendored'. A comment line starts with # after its \
              indentation, a shebang on line 1 excepted; a docstring runs from a line whose first \
              characters after its indentation are three quotes, with a prefix such as r, b, or \
              rb, through the line that closes it. Columns are characters. A line that cannot \
              break, such as a link alone after its marker or quotes, passes. The rule is off \
              until the rules of nuc.toml name it (API-comment-width-rules-per-kind §9).",
    decides: &["API-comment-width-rules-per-kind §9"],
    reads: &[Input::TextFiles, Input::Generated, Input::Vendored],
    since: EARLIEST,
    check: python,
};

pub const PROTO_ID: &str = "comments/proto";

pub const PROTO: Rule = Rule {
    id: PROTO_ID,
    reasons: &["wide"],
    explain: "A comment line of proto is at most 100 columns, the width of docs/prose-width. It \
              reads the .proto files git lists, but those .gitattributes marks \
              'linguist-generated' or 'linguist-vendored'. A comment line starts with // after its \
              indentation, or stands in a /* */ block. Columns are characters. A line that cannot \
              break, such as a link alone after its marker, and a comment after code pass. The \
              rule is off until the rules of nuc.toml name it \
              (API-comment-width-rules-per-kind §10).",
    decides: &["API-comment-width-rules-per-kind §10"],
    reads: &[Input::TextFiles, Input::Generated, Input::Vendored],
    since: EARLIEST,
    check: proto_rule,
};

pub const WORKFLOWS_ID: &str = "workflows/width";

pub const WORKFLOWS: Rule = Rule {
    id: WORKFLOWS_ID,
    reasons: &["wide"],
    explain: "Every line of a workflow, a .yml or .yaml file directly under .github/workflows/, is \
              at most 100 columns, the width of docs/prose-width. It leaves out a file \
              .gitattributes marks 'linguist-generated' or 'linguist-vendored'. Columns are \
              characters. A line passes that cannot break: after its indentation, a '- ', a key \
              and its colon, and a '#', each where it stands, it holds one word, alone or with a \
              comment of one word, as 'uses: owner/action@<sha> # vX.Y.Z'. Where comments/width \
              is on too, a comment line is its finding alone. The rule is off until the rules of \
              nuc.toml name it (API-comment-width-rules-per-kind §11).",
    // `nuc.toml` says whether `comments/width` is on, whose finding a comment line is alone.
    decides: &["API-comment-width-rules-per-kind §11"],
    reads: &[
        Input::TextFiles,
        Input::Generated,
        Input::Vendored,
        Input::Toml,
    ],
    since: EARLIEST,
    check: workflows,
};

/// The findings of `comments/python` (API-comment-width-rules-per-kind §9).
fn python(inputs: &Inputs) -> Outcome {
    held(inputs, PYTHON_ID, |file, text| {
        file.ends_with(".py").then(|| python_lines(text))
    })
}

/// The findings of `comments/proto` (API-comment-width-rules-per-kind §10).
fn proto_rule(inputs: &Inputs) -> Outcome {
    held(inputs, PROTO_ID, |file, text| {
        file.ends_with(".proto").then(|| {
            comment_lines(text, Family::Slashes, false)
                .into_iter()
                .map(|(n, line)| (n, line, Read::Comment))
                .collect()
        })
    })
}

/// The findings of `workflows/width`: every line of a workflow, a comment line left to
/// `comments/width` where `nuc.toml` turns it on (API-comment-width-rules-per-kind §11).
fn workflows(inputs: &Inputs) -> Outcome {
    let comments_on = inputs
        .toml
        .as_ref()
        .is_some_and(|config| config.rules.iter().any(|id| id == RULE_ID));
    held(inputs, WORKFLOWS_ID, |file, text| {
        let name = file.strip_prefix(".github/workflows/")?;
        if name.contains('/') || !(name.ends_with(".yml") || name.ends_with(".yaml")) {
            return None;
        }
        let comments: Vec<usize> = if comments_on {
            comment_lines(text, Family::Hash, false)
                .into_iter()
                .map(|(n, _)| n)
                .collect()
        } else {
            Vec::new()
        };
        Some(
            text.split(|&b| b == b'\n')
                .enumerate()
                .map(|(i, line)| (i + 1, line.strip_suffix(b"\r").unwrap_or(line)))
                .filter(|(n, _)| !comments.contains(n))
                .map(|(n, line)| (n, line, Read::Workflow))
                .collect(),
        )
    })
}

/// The comment and docstring lines of Python, each with how it is read: a `#` line, a shebang on
/// line 1 left out, and each line of a docstring, from the line whose first characters after its
/// indentation are three quotes, with a prefix of a string literal, through the line that closes
/// it. A string in three quotes that opens elsewhere on a line, as `x = """`, is no docstring, and
/// its lines, the one that closes it among them, are not read.
fn python_lines(text: &[u8]) -> Vec<(usize, &[u8], Read)> {
    let mut found = Vec::new();
    // The quotes of the string in three quotes the lines stand in, and whether it is a docstring.
    let mut open: Option<(&[u8], bool)> = None;
    for (i, line) in text.split(|&b| b == b'\n').enumerate() {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let body = line.trim_ascii_start();
        if let Some((quotes, docstring)) = open {
            if docstring {
                found.push((i + 1, line, Read::Docstring { opens: false }));
            }
            if let Some(at) = find(body, quotes) {
                // A string in three quotes may open again after the one that closed.
                open = opened(&body[at + 3..]).map(|quotes| (quotes, false));
            }
            continue;
        }
        if body.starts_with(b"#") && !(i == 0 && body.starts_with(b"#!")) {
            found.push((i + 1, line, Read::Comment));
            continue;
        }
        if let Some((quotes, after)) = docstring_opens(body) {
            found.push((i + 1, line, Read::Docstring { opens: true }));
            open = match find(after, quotes) {
                Some(at) => opened(&after[at + 3..]).map(|quotes| (quotes, false)),
                None => Some((quotes, true)),
            };
            continue;
        }
        open = opened(body).map(|quotes| (quotes, false));
    }
    found
}

/// The quotes of a string in three quotes the text leaves open: the first three quotes outside a
/// comment, where the same three do not follow them, read again after a pair that closes.
fn opened(text: &[u8]) -> Option<&'static [u8]> {
    let mut rest = text;
    loop {
        let at = [&b"\"\"\""[..], &b"\'\'\'"[..]]
            .into_iter()
            .filter_map(|quotes| find(rest, quotes).map(|at| (at, quotes)))
            .min_by_key(|(at, _)| *at);
        let (at, quotes) = at?;
        // A `#` before the quotes opens a comment, as far as this reading sees.
        if rest[..at].contains(&b'#') {
            return None;
        }
        match find(&rest[at + 3..], quotes) {
            Some(close) => rest = &rest[at + 3 + close + 3..],
            None => return Some(quotes),
        }
    }
}

/// The offset of the first `needle` in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// The quotes that open a docstring at the start of `body`, and the text after them: three
/// quotes, after a prefix of Python's string literals, `r`, `u`, `b`, or `f`, or two of them as
/// `rb`, `br`, `fr`, or `rf`, in either case.
fn docstring_opens(body: &[u8]) -> Option<(&'static [u8], &[u8])> {
    let prefix = ["rb", "br", "fr", "rf", "r", "u", "b", "f", ""]
        .into_iter()
        .find(|prefix| {
            body.len() >= prefix.len()
                && body[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
                && (body[prefix.len()..].starts_with(b"\"\"\"")
                    || body[prefix.len()..].starts_with(b"\'\'\'"))
        })?;
    let rest = &body[prefix.len()..];
    let quotes: &'static [u8] = if rest.starts_with(b"\"\"\"") {
        b"\"\"\""
    } else {
        b"\'\'\'"
    };
    Some((quotes, &rest[3..]))
}

/// Whether a docstring line can break: its text after its indentation, and after the opening
/// quotes on the line that opens it.
fn docstring_breaks(line: &str, opens: bool) -> bool {
    let body = line.trim_start().as_bytes();
    let body = if opens {
        docstring_opens(body).map_or(body, |(_, after)| after)
    } else {
        body
    };
    super::docs_prose_width::can_break(body.trim_ascii_start())
}

/// Whether a line of a workflow can break: after its indentation, an optional `- `, an optional
/// key with its colon, and an optional `#`, it holds more than one word outside the text of its
/// links, and is not one word followed by a comment of one word (API-comment-width-rules-per-kind
/// §11).
fn workflow_breaks(line: &str) -> bool {
    let mut rest = line.trim_start();
    rest = rest.strip_prefix("- ").map_or(rest, str::trim_start);
    // A key ends at the first colon a blank or the line's end follows; it may be quoted or hold
    // a blank, but no comment.
    let colon = rest
        .match_indices(':')
        .map(|(at, _)| at)
        .find(|&at| rest[at + 1..].is_empty() || rest[at + 1..].starts_with(' '));
    if let Some(colon) = colon {
        let key = &rest[..colon];
        if !key.is_empty() && !key.starts_with('#') && !key.contains(" #") {
            rest = rest[colon + 1..].trim_start();
        }
    }
    rest = rest.strip_prefix('#').map_or(rest, str::trim_start);
    let breaks = |text: &str| super::docs_prose_width::can_break(text.trim_end().as_bytes());
    if !breaks(rest) {
        return false;
    }
    match rest.split_once(" #") {
        Some((word, comment)) => breaks(word) || breaks(comment.trim_start()),
        None => true,
    }
}

#[cfg(test)]
mod tests {
    //! Verifies: API-comment-width-rules-per-kind
    use super::*;

    fn found(files: &[(&str, &str)]) -> Vec<String> {
        let mut inputs = Inputs::default();
        for (path, text) in files {
            inputs
                .text_files
                .insert((*path).to_owned(), text.as_bytes().to_vec());
        }
        let outcome = outcome(&inputs);
        assert_eq!(outcome.refusal, None);
        outcome
            .findings
            .into_iter()
            .map(|f| format!("{}:{}: {}", f.file, f.line.unwrap_or(0), f.message))
            .collect()
    }

    /// Words of `n` characters in all, with spaces, so that the line can break.
    fn words(n: usize) -> String {
        "word ".repeat(n / 5 + 1).chars().take(n).collect()
    }

    fn wide(file: &str, line: usize, width: usize) -> String {
        format!("{file}:{line}: {width} columns — wrap the comment at 100")
    }

    #[test]
    fn a_doc_comment_of_101_characters_fails_and_one_of_100_with_an_em_dash_passes() {
        let over = format!("/// {}\n", words(97));
        assert_eq!(over.trim_end().chars().count(), 101);
        assert_eq!(found(&[("src/a.rs", &over)]), [wide("src/a.rs", 1, 101)]);
        let dashed = format!("/// {} — {}\n", words(46), words(47));
        assert_eq!(dashed.trim_end().chars().count(), 100);
        assert!(dashed.trim_end().len() > 100);
        assert_eq!(found(&[("src/a.rs", &dashed)]), Vec::<String>::new());
    }

    #[test]
    fn each_file_of_the_hash_family_fails_on_a_comment_line_of_101_columns() {
        let line = format!("  # {}\n", words(97));
        assert_eq!(line.trim_end().chars().count(), 101);
        for path in [
            "scripts/a.sh",
            ".github/workflows/a.yml",
            "a.yaml",
            "nuc.toml",
            "Dockerfile",
            ".devcontainer/Dockerfile",
            ".github/CODEOWNERS",
            ".githooks/pre-push",
        ] {
            let text = format!("x\n{line}");
            assert_eq!(found(&[(path, &text)]), [wide(path, 2, 101)], "{path}");
        }
    }

    #[test]
    fn each_file_of_the_slash_family_fails_on_a_comment_line_and_a_line_of_a_block() {
        let line = format!("// {}\n", words(98));
        for path in [
            "a.ts",
            "a.tsx",
            "a.js",
            "a.jsx",
            "a.mjs",
            "a.cjs",
            "a.jsonc",
            ".devcontainer/devcontainer.json",
        ] {
            assert_eq!(found(&[(path, &line)]), [wide(path, 1, 101)], "{path}");
        }
        let long = words(101);
        let block = format!("fn a() {{}}\n/*\n{long}\n */\n{long}\n    /* {long} */\n{long}\n");
        assert_eq!(
            found(&[("src/a.rs", &block)]),
            [wide("src/a.rs", 3, 101), wide("src/a.rs", 6, 111)]
        );
    }

    #[test]
    fn a_file_of_no_family_and_a_line_of_another_marker_are_not_read() {
        let hash = format!("# {}\n", words(99));
        let slashes = format!("// {}\n", words(98));
        for path in ["README.md", "a.py", "a.json", "Makefile", "a.txt"] {
            assert_eq!(
                found(&[(path, &hash), (path, &slashes)]),
                Vec::<String>::new()
            );
        }
        assert_eq!(found(&[("src/a.rs", &hash)]), Vec::<String>::new());
        assert_eq!(found(&[("a.sh", &slashes)]), Vec::<String>::new());
    }

    #[test]
    fn a_shebang_a_line_that_cannot_break_an_inputs_line_and_a_comment_after_code_pass() {
        let url = format!("https://example.invalid/{}", "a".repeat(100));
        let text = format!(
            "#!/usr/bin/env -S bash {}\n# {url}\n#   [a long link text]({url})\n# Inputs: {}\nx=1 # {}\n",
            words(100),
            words(100),
            words(100)
        );
        assert_eq!(found(&[("scripts/test-a.sh", &text)]), Vec::<String>::new());
        let rust = format!("//! {url}\nlet a = 1; // {}\n", words(100));
        assert_eq!(found(&[("src/a.rs", &rust)]), Vec::<String>::new());
        // The shebang is one on line 1 alone, and the Inputs line one of a script.
        let later = format!("x\n#!{}\n", words(100));
        assert_eq!(found(&[("a.sh", &later)]), [wide("a.sh", 2, 102)]);
        let inputs = format!("# Inputs: {}\n", words(100));
        assert_eq!(found(&[("a.yml", &inputs)]), [wide("a.yml", 1, 110)]);
        assert_eq!(
            found(&[("a.sh", &format!("# see [x]({url})\n"))]),
            [wide("a.sh", 1, 135)]
        );
    }

    /// Verifies: API-comment-width-rules-per-kind
    #[test]
    fn a_vendored_file_is_not_read() {
        let mut inputs = Inputs::default();
        let text = format!("// {}\n", words(120));
        inputs
            .text_files
            .insert("vendor/up.rs".to_owned(), text.into_bytes());
        inputs.vendored.insert("vendor/up.rs".to_owned());
        assert_eq!(outcome(&inputs), Outcome::default());
    }

    #[test]
    fn a_generated_file_is_not_read() {
        let mut inputs = Inputs::default();
        let text = format!("// {}\n", words(120));
        inputs
            .text_files
            .insert("src/gen.rs".to_owned(), text.into_bytes());
        inputs.generated.insert("src/gen.rs".to_owned());
        assert_eq!(outcome(&inputs), Outcome::default());
    }

    #[test]
    fn a_wide_comment_line_of_no_valid_utf8_is_its_refusal_and_no_finding() {
        let mut line = b"// a \xff ".to_vec();
        line.extend(b"a ".repeat(60));
        let mut inputs = Inputs::default();
        inputs.text_files.insert("a.rs".to_owned(), line);
        let outcome = outcome(&inputs);
        assert!(outcome.findings.is_empty());
        assert!(
            outcome
                .refusal
                .is_some_and(|why| why.starts_with("a.rs:1: a comment line over 100 bytes")),
        );
    }

    /// The findings of `check` on the files, as `found` gives those of `comments/width`.
    fn found_by(check: fn(&Inputs) -> Outcome, files: &[(&str, &str)], on: &[&str]) -> Vec<String> {
        let mut inputs = Inputs::default();
        for (path, text) in files {
            inputs
                .text_files
                .insert((*path).to_owned(), text.as_bytes().to_vec());
        }
        let rules: String = on.iter().map(|id| format!("\"{id}\", ")).collect();
        let text = format!("minimum = \"0.16.0\"\nrules = [{rules}]\n");
        inputs.toml =
            Some(crate::config::read(&text, crate::config::Version(0, 16, 1)).expect("read"));
        let outcome = check(&inputs);
        assert_eq!(outcome.refusal, None);
        outcome
            .findings
            .into_iter()
            .map(|f| {
                format!(
                    "{}:{}: {} {}",
                    f.file,
                    f.line.unwrap_or(0),
                    f.rule,
                    f.message
                )
            })
            .collect()
    }

    /// Verifies: API-comment-width-rules-per-kind
    #[test]
    fn python_holds_its_comments_and_docstrings_and_proto_its_comments() {
        let long = words(101);
        let url = format!("https://example.invalid/{}", "a".repeat(100));
        let text = format!(
            "#!/usr/bin/env python3 {long}\n# {long}\nx = 1  # {long}\ndef f():\n    \
             rb\"\"\"{long}\n    {long}\n    {url}\n    \"\"\"\n    s = \"\"\"{long}\"\"\"\n\
             '\'\'{url}'\'\'\n"
        );
        let wide = |n: usize, w: usize| {
            format!("a.py:{n}: comments/python {w} columns — wrap the comment at 100")
        };
        assert_eq!(
            found_by(
                python,
                &[("a.py", &text), ("a.sh", &format!("# {long}\n"))],
                &[]
            ),
            [wide(2, 103), wide(5, 110), wide(6, 105)]
        );
        // A string assigned over lines is no docstring, nor is the line that closes it, and the
        // code after it is not held; a prefix no literal of Python takes opens none.
        let code = format!(
            "X = \"\"\"\n{long}\n\"\"\"\nresult = f({})\nbu\"\"\"{long}\"\"\"\nRb'''{long}'''\n",
            "a, ".repeat(40)
        );
        assert_eq!(
            found_by(python, &[("b.py", &code)], &[]),
            ["b.py:6: comments/python 109 columns — wrap the comment at 100"]
        );
        let proto =
            format!("syntax = \"proto3\";\n// {long}\n/*\n{long}\n*/\nint32 a = 1; // {long}\n");
        let wide = |n: usize, w: usize| {
            format!("a.proto:{n}: comments/proto {w} columns — wrap the comment at 100")
        };
        assert_eq!(
            found_by(proto_rule, &[("a.proto", &proto)], &[]),
            [wide(2, 104), wide(4, 101)]
        );
    }

    /// Verifies: API-comment-width-rules-per-kind
    #[test]
    fn workflows_holds_each_line_but_one_that_cannot_break() {
        let long = words(101);
        let sha = "a".repeat(40);
        let url = format!("https://example.invalid/{}", "a".repeat(100));
        let pin =
            format!("      - uses: owner/a-long-action-name-to-pass-the-width@{sha} # v1.2.3\n");
        assert!(pin.trim_end().chars().count() > 100);
        // The pin with a comment of several words, which can move to a line of its own.
        let worded = pin
            .trim_end()
            .replace("# v1.2.3", "# the version v1.2.3 pinned");
        let text = format!(
            "name: {long}\non: push\n# {long}\njobs:\n  a:\n    steps:\n{pin}\
             {worded}\n      - run: {url}\n      - {url}\n        # {url}\n      \
             \"quoted-key\": {url}\n      key with space: {url}\n"
        );
        let file = ".github/workflows/a.yml";
        let at = |n: usize, w: usize| {
            format!("{file}:{n}: workflows/width {w} columns — wrap the line at 100")
        };
        let comment_width = worded.chars().count();
        assert_eq!(
            found_by(
                workflows,
                &[
                    (file, &text),
                    (".github/workflows/sub/b.yml", &text),
                    ("a.yml", &text)
                ],
                &[]
            ),
            [at(1, 107), at(3, 103), at(8, comment_width)]
        );
        // With comments/width on, a comment line is that rule's alone.
        assert_eq!(
            found_by(workflows, &[(file, &text)], &[RULE_ID]),
            [at(1, 107), at(8, comment_width)]
        );
    }
}
