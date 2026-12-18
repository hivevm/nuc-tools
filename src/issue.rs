//! The forms of a command that opens an issue on its own (NUC-template-learns-from-projects §4),
//! as the template's `scripts/lib/issue.sh` reads them, which the rules `docs/opens-no-issue` and
//! `github/opens-no-issue` share here, beside them, so that no rule module calls another, each over
//! its own files.

use crate::bash;
use crate::finding::Finding;
use regex::bytes::Regex;
use std::sync::OnceLock;

/// The patterns of the bash's awk, as extended regular expressions whose classes are ASCII's: the
/// awk reads them in the caller's locale, where a letter beyond ASCII beside a word, such as
/// 'égh issue create' in a UTF-8 locale, is not decided alike.
struct Forms {
    cli: Regex,
    api: Regex,
    graphql: Regex,
    http: Regex,
    script: Regex,
    action: Regex,
    path: Regex,
    get: Regex,
    post: Regex,
    field: Regex,
    data: Regex,
}

/// `word(w)` of the awk: the pattern with no letter, digit, '_', or '-' on either side.
fn word(pattern: &str) -> String {
    format!("(?-u)(^|[^[:alnum:]_-]){pattern}([^[:alnum:]_-]|$)")
}

fn forms() -> &'static Forms {
    static FORMS: OnceLock<Forms> = OnceLock::new();
    FORMS.get_or_init(|| {
        let re = |pattern: &str| Regex::new(pattern).expect("a valid pattern");
        Forms {
            cli: re(&word("gh[[:space:]]+issue[[:space:]]+(create|new)")),
            api: re(&word("gh[[:space:]]+api")),
            graphql: re(r"(?-u)(^|[^[:alnum:]_])createIssue[[:space:]]*[(]"),
            http: re(&word("(curl|wget)")),
            script: re(r"(?-u)(^|[^[:alnum:]_])issues\.create[[:space:]]*[(]"),
            action: re(r"(?-u)uses:[[:space:]]*[^[:space:]]*create-(an-)?issue"),
            path: re("(?-u)repos/[^[:space:]]*/issues([[:space:]\"'`]|$)"),
            get: re("(?-u)(-X|--method|--request)[[:space:]=]*GET"),
            post: re("(?-u)(-X|--method|--request)[[:space:]=]*POST"),
            field: re("(?-u)[[:space:]](-f|-F|--field|--raw-field|--input)([[:space:]=]|$)"),
            data: re(
                "(?-u)[[:space:]](-d|--data[a-z-]*|--json|--post-data|--post-file)([[:space:]=]|$)",
            ),
        }
    })
}

/// The form by which a command opens an issue, as the awk's `form` names it, or none.
fn form(command: &[u8]) -> Option<&'static str> {
    let f = forms();
    let to_issues = f.path.is_match(command);
    if f.cli.is_match(command) {
        Some("cli")
    } else if f.api.is_match(command)
        && to_issues
        && !f.get.is_match(command)
        && (f.post.is_match(command) || f.field.is_match(command))
    {
        Some("api")
    } else if f.graphql.is_match(command) {
        Some("graphql")
    } else if f.http.is_match(command)
        && to_issues
        && (f.post.is_match(command) || f.data.is_match(command))
    {
        Some("http")
    } else if f.script.is_match(command) || f.action.is_match(command) {
        Some("script")
    } else {
        None
    }
}

/// Each command of the text that opens an issue, by the line it starts on, as the awk reads it: a
/// line ending in a backslash goes on in the next, its backslash replaced by a space; a line that
/// opens with '#' is not read where no command goes on; a command a file ends in the middle of is
/// not read.
pub fn commands(text: &[u8]) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    let mut command: Vec<u8> = Vec::new();
    let mut at = 0;
    for (i, line) in bash::awk_lines(text).into_iter().enumerate() {
        if command.is_empty() {
            let indent = line.iter().take_while(|&&b| bash::is_space(b)).count();
            if line.get(indent) == Some(&b'#') {
                continue;
            }
            at = i + 1;
        }
        if let Some(head) = line.strip_suffix(b"\\") {
            command.extend_from_slice(head);
            command.push(b' ');
            continue;
        }
        command.extend_from_slice(line);
        if let Some(reason) = form(&command) {
            found.push((at, reason));
        }
        command.clear();
    }
    found
}

/// The finding of `rule`, `docs/opens-no-issue` or `github/opens-no-issue`, on a command of the
/// file that opens an issue, at the line it starts on, by the form `reason` names.
pub fn opener(rule: &'static str, path: &str, line: usize, reason: &'static str) -> Finding {
    Finding {
        rule,
        reason,
        file: path.to_owned(),
        line: Some(line),
        message: format!(
            "opens an issue on its own ({reason}) — only a human sends a finding, and no file of \
             the template sends anything (NUC-template-learns-from-projects §4)"
        ),
    }
}
