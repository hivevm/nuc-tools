//! The rule `comments/width`: a comment line of code is at most 100 columns, the width of
//! `docs/prose-width`, where `nuc.toml` turns it on, and a file marked generated or vendored is
//! left out (API-rule-comments-width-leaves-vendored). It reads the `//` family and the `#` family
//! of files by their names, and lines, not the language: a line of a heredoc or a string literal
//! that starts with the marker counts as a comment. It ports no bash check of the template.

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

/// The findings of the rule, or its refusal of a comment line over 100 bytes that is no valid
/// UTF-8, whose columns it cannot count (API-rule-comments-width-leaves-vendored §2, Q-1).
fn outcome(inputs: &Inputs) -> Outcome {
    let mut found = Vec::new();
    for (file, text) in &inputs.text_files {
        let Some(family) = family(file) else {
            continue;
        };
        // Upstream's comments are upstream's, as a generator's are its own.
        if inputs.generated.contains(file) || inputs.vendored.contains(file) {
            continue;
        }
        let self_test = file.ends_with(".sh");
        for (n, line) in comment_lines(text, family, self_test) {
            if line.len() <= WIDTH {
                continue;
            }
            let Ok(line) = std::str::from_utf8(line) else {
                return Outcome {
                    refusal: Some(format!(
                        "{file}:{n}: a comment line over 100 bytes is no valid UTF-8, whose columns \
                         nuc cannot count — not decided"
                    )),
                    ..Outcome::default()
                };
            };
            let width = line.chars().count();
            if width > WIDTH && can_break(line.as_bytes()) {
                found.push(Finding {
                    rule: RULE_ID,
                    reason: "wide",
                    file: file.clone(),
                    line: Some(n),
                    message: format!("{width} columns — wrap the comment at 100"),
                });
            }
        }
    }
    found.into()
}

#[cfg(test)]
mod tests {
    //! Verifies: API-rule-comments-width-leaves-vendored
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

    /// Verifies: API-rule-comments-width-leaves-vendored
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
}
