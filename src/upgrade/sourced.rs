//! The commands of a script that may source a file, as `nuc upgrade` reads them
//! (API-upgrade-drops-unchanged-template-tables): a line ending in `\` is joined to the next, and
//! the
//! joined line is split into commands at each `&&`, `||`, and `;`, reading no quote, heredoc, or
//! comment, so that the reader errs toward keeping a file. A command whose first word is `then`,
//! `do`, `else`, or `{` is read from its next word.

/// Each command of the text with the 1-based line its first word stands on. Where lines were
/// joined, each of them is read on its own as well, since bash does not join a comment, a quote,
/// or an escaped `\\` that ends in `\`, and the reader errs toward keeping a file.
pub fn commands(text: &[u8]) -> Vec<(usize, String)> {
    let lines = crate::bash::awk_lines(text);
    let mut out = Vec::new();
    let mut n = 0;
    while n < lines.len() {
        // The joined line, and for each of its bytes the line it came from.
        let mut joined = String::new();
        let mut from: Vec<usize> = Vec::new();
        let first = n;
        loop {
            let line = String::from_utf8_lossy(lines[n]);
            let line = line.strip_suffix('\r').unwrap_or(&line);
            let (body, continued) = match line.strip_suffix('\\') {
                Some(body) if n + 1 < lines.len() => (body, true),
                _ => (line, false),
            };
            joined.push_str(body);
            from.extend(std::iter::repeat_n(n + 1, body.len()));
            n += 1;
            if !continued {
                break;
            }
        }
        split(&joined, &from, &mut out);
        if n - first > 1 {
            for (k, line) in lines.iter().enumerate().take(n).skip(first) {
                let line = String::from_utf8_lossy(line);
                let line = line.strip_suffix('\r').unwrap_or(&line);
                split(line, &vec![k + 1; line.len()], &mut out);
            }
        }
    }
    out
}

/// The commands of the line, split at each `&&`, `||`, and `;`, each with the line of `from` its
/// first word came from.
fn split(joined: &str, from: &[usize], out: &mut Vec<(usize, String)>) {
    let cut = |start: usize, end: usize, out: &mut Vec<(usize, String)>| {
        if let Some(command) = command(&joined[start..end]) {
            // The command is a suffix of the text it was cut from, and no command is empty.
            out.push((from[end - command.len()], command));
        }
    };
    let bytes = joined.as_bytes();
    let (mut start, mut i) = (0, 0);
    while i < bytes.len() {
        let two = bytes.get(i..i + 2);
        if two == Some(b"&&") || two == Some(b"||") {
            cut(start, i, out);
            i += 2;
            start = i;
        } else if bytes[i] == b';' {
            cut(start, i, out);
            i += 1;
            start = i;
        } else {
            i += 1;
        }
    }
    cut(start, bytes.len(), out);
}

/// The command as read: its indentation dropped, and each leading `then`, `do`, `else`, or `{`.
fn command(text: &str) -> Option<String> {
    let mut rest = text.trim_start();
    loop {
        let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        match &rest[..word_end] {
            "then" | "do" | "else" | "{" => rest = rest[word_end..].trim_start(),
            "" => return None,
            _ => return Some(rest.to_owned()),
        }
    }
}

/// The path from the root that a line of the script at `script` sources: its first word is
/// `source` or `.`, and its next word a path from the root, a path behind
/// `"$(dirname "${BASH_SOURCE[0]}")/"` from the script's directory, or a path behind `"$ROOT/"` or
/// `"${ROOT}/"` from the root, quotes dropped and `.` and `..` folded. None for a word of any other
/// form, or a quote it opens left open; an unquoted word may end in the quote that closes a string
/// it stands in.
pub fn sourced_path(script: &str, line: &str) -> Option<String> {
    let line = line.trim_start();
    let rest = line
        .strip_prefix("source")
        .or_else(|| line.strip_prefix('.'))?;
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let rest = rest.trim_start();
    let ends_word = |after: &str| {
        after.is_empty()
            || after.starts_with(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|'))
    };
    let (base, path) = if let Some(inner) = rest.strip_prefix('\'') {
        let end = inner.find('\'')?;
        ends_word(&inner[end + 1..]).then_some(("", &inner[..end]))?
    } else {
        let (word, quoted) = match rest.strip_prefix('"') {
            Some(inner) => (inner, true),
            None => (rest, false),
        };
        let (base, tail) =
            if let Some(tail) = word.strip_prefix("$(dirname \"${BASH_SOURCE[0]}\")/") {
                (script.rsplit_once('/').map_or("", |(dir, _)| dir), tail)
            } else if let Some(tail) = word
                .strip_prefix("$ROOT/")
                .or_else(|| word.strip_prefix("${ROOT}/"))
            {
                ("", tail)
            } else {
                ("", word)
            };
        let (end, after) = if quoted {
            let end = tail.find('"')?;
            (end, &tail[end + 1..])
        } else {
            let end = tail
                .find(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|'))
                .unwrap_or(tail.len());
            (end, &tail[end..])
        };
        if !ends_word(after) {
            return None;
        }
        // A word unquoted that closes a string it stands in, as `echo "a; source L"`, drops the
        // quote that closes it.
        let word = &tail[..end];
        let word = if quoted {
            word
        } else {
            word.strip_suffix(['"', '\'']).unwrap_or(word)
        };
        (base, word)
    };
    if path.is_empty()
        || path.starts_with('/')
        || path.contains(['$', '`', '\\', '"', '\'', '*', '?', '['])
    {
        return None;
    }
    let mut folded: Vec<&str> = if base.is_empty() {
        Vec::new()
    } else {
        base.split('/').collect()
    };
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                folded.pop()?;
            }
            name => folded.push(name),
        }
    }
    (!folded.is_empty()).then(|| folded.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies: API-upgrade-drops-unchanged-template-tables
    #[test]
    fn a_command_stands_at_the_line_of_its_first_word() {
        let text = b"a && \\\nsource x\r\nif y; then . z; fi\nsource \\\n  w\n";
        assert_eq!(
            commands(text),
            [
                (1, "a ".to_owned()),
                (2, "source x".to_owned()),
                (1, "a ".to_owned()),
                (1, "\\".to_owned()),
                (2, "source x".to_owned()),
                (3, "if y".to_owned()),
                (3, ". z".to_owned()),
                (3, "fi".to_owned()),
                (4, "source   w".to_owned()),
                (4, "source \\".to_owned()),
                (5, "w".to_owned()),
            ]
        );
        // A last line that ends in `\` joins nothing.
        assert_eq!(commands(b"source x \\"), [(1, "source x \\".to_owned())]);
        assert_eq!(commands(b"{ then\n"), []);
        // A comment that ends in `\` is read joined and on its own line too.
        let read: Vec<(usize, String)> = commands(b"# note \\\nsource x\n");
        assert!(read.contains(&(2, "source x".to_owned())), "{read:?}");
        // A word that ends in the quote closing its string, double or single.
        for line in ["echo \"a; source lib/a.sh\"", "echo 'a; source lib/a.sh'"] {
            let at: Vec<String> = commands(line.as_bytes())
                .into_iter()
                .filter_map(|(_, command)| sourced_path("own.sh", &command))
                .collect();
            assert_eq!(at, ["lib/a.sh"], "{line}");
        }
    }
}
