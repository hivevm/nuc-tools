//! The structural test of the shape of the code. Verifies: ARCH-rules-hooks-plans-with-findings
//! Verifies: API-sensors-revision-due-departs
//! Verifies: ARCH-branch-cores-act-through-shell
//!
//! The library outside `src/shell/` names nothing of `functional_core.forbidden`, the list kept
//! beside this test, and `src/main.rs` does nothing but call the shell. The source is read as
//! text: comments and literals are dropped, and the paths of a grouped `use` are expanded, so
//! `use std::{fs, io::stdout}` names `std::fs` and `std::io::stdout`. An opening, a glob as
//! `use std::*` or a rename as `use std as s`, counts as naming every entry it can bring into
//! scope. A rename inside a group, as `use std::{fs as f}`, is read as the path it renames.
//!
//! Inside `src/shell/`, a call that reads a file, lists a directory, or resolves a path, as
//! `functional_core.reads` lists them, stands only in a function `functional_core.guarded` names
//! for that call: those that resolve the path through `Tree::resolve` first, so that nothing
//! outside the repository is read (Q-12). A test of existence reads nothing and is free. A call
//! that writes, renames, creates, or removes a file or directory, as `functional_core.writes`
//! lists them, stands only in a function `functional_core.writers` names for that call, with the
//! paths it writes in a comment, and no source under `src/` names the system's temporary
//! directory: every write stays inside the repository and its git directory (Q-8).
//!
//! The readings of the bash's tools that `functional_core.bash` names, as `awk_lines` and
//! `is_space`, are defined in `src/bash.rs` and nowhere else, so that no port writes a copy of its
//! own that reads a byte otherwise than the bash (Q-2). The test reads names: a copy under another
//! name, or a closure, passes it.
//!
//! The shell carries out every rule's outcome alike: no source of `src/shell/` names what
//! `functional_core.outcomes` lists on a rule module, as its `RULE`, whose check it would call by
//! name. It may name a rule module for the types of its inputs and for the reading of them.
//!
//! Each module under `src/rules/` is one rule: it declares exactly one `RULE_ID`, an
//! `area/name` unique across the crate, and the list of every rule names its `RULE`.

mod support;

use std::fs;

use support::sources::{root, rule_id, rule_modules, rust_files};

const FORBIDDEN: &str = include_str!("functional_core.forbidden");
const READS: &str = include_str!("functional_core.reads");
const GUARDED: &str = include_str!("functional_core.guarded");
const WRITES: &str = include_str!("functional_core.writes");
const WRITERS: &str = include_str!("functional_core.writers");
const BASH_READERS: &str = include_str!("functional_core.bash");
const OUTCOMES: &str = include_str!("functional_core.outcomes");

/// The forms `src/main.rs` may take, with comments and whitespace removed.
const MAIN_FORMS: [&str; 2] = [
    "usestd::process::ExitCode;fnmain()->ExitCode{nuc::shell::main()}",
    "fnmain()->std::process::ExitCode{nuc::shell::main()}",
];

/// The entries of the forbidden list: its lines without comments and blank lines.
fn entries(list: &str) -> Vec<&str> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// The source with comments, string literals, and character literals replaced by a space.
fn code(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        let skipped = skip_comment(&chars, i)
            .or_else(|| skip_string(&chars, i))
            .or_else(|| skip_char(&chars, i));
        match skipped {
            Some(end) => {
                out.push(' ');
                i = end;
            }
            None => {
                out.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

/// The index after a line or block comment that starts at `i`, if one does.
fn skip_comment(chars: &[char], i: usize) -> Option<usize> {
    match (chars.get(i), chars.get(i + 1)) {
        (Some('/'), Some('/')) => Some(
            (i..chars.len())
                .find(|&j| chars[j] == '\n')
                .unwrap_or(chars.len()),
        ),
        (Some('/'), Some('*')) => {
            let mut depth = 0;
            let mut j = i;
            while j < chars.len() {
                match (chars[j], chars.get(j + 1)) {
                    ('/', Some('*')) => (depth, j) = (depth + 1, j + 2),
                    ('*', Some('/')) => (depth, j) = (depth - 1, j + 2),
                    _ => j += 1,
                }
                if depth == 0 {
                    return Some(j);
                }
            }
            Some(chars.len())
        }
        _ => None,
    }
}

/// The index after a string literal, plain, byte, C, or raw, that starts at `i`, if one does.
fn skip_string(chars: &[char], i: usize) -> Option<usize> {
    let ident_before = i > 0 && is_ident(chars[i - 1]);
    let mut j = i;
    if matches!(chars.get(j), Some('b' | 'c')) {
        j += 1;
    }
    let raw = chars.get(j) == Some(&'r');
    if raw {
        j += 1;
    }
    let hashes = chars[j.min(chars.len())..]
        .iter()
        .take_while(|&&c| c == '#')
        .count();
    j += hashes;
    if chars.get(j) != Some(&'"') || (ident_before && j > i) || (!raw && hashes > 0) {
        return None;
    }
    j += 1;
    while j < chars.len() {
        match chars[j] {
            '\\' if !raw => j += 2,
            '"' if chars[j + 1..].iter().take_while(|&&c| c == '#').count() >= hashes => {
                return Some(j + 1 + hashes);
            }
            _ => j += 1,
        }
    }
    Some(chars.len())
}

/// The index after a character literal that starts at `i`, if one does; a lifetime is none.
fn skip_char(chars: &[char], i: usize) -> Option<usize> {
    if chars.get(i) != Some(&'\'') {
        return None;
    }
    match chars.get(i + 1) {
        Some('\\') => (i + 2..chars.len())
            .find(|&j| chars[j] == '\'')
            .map(|j| j + 1),
        Some(_) if chars.get(i + 2) == Some(&'\'') => Some(i + 3),
        _ => None,
    }
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Every path the code names, the paths of a grouped `use` expanded with their prefix, a
/// trailing `::self` dropped.
fn paths(code: &str) -> Vec<String> {
    let compact: Vec<char> = code.chars().collect();
    let mut found = Vec::new();
    // One frame per open brace: the prefix of a `use` group, or None for any other block.
    let mut frames: Vec<Option<String>> = Vec::new();
    let mut current = String::new();
    let mut i = 0;
    while i < compact.len() {
        let c = compact[i];
        if c.is_whitespace() {
            // Whitespace beside `::` lies inside a path; anywhere else it ends one.
            let next = (i..compact.len())
                .find(|&k| !compact[k].is_whitespace())
                .unwrap_or(compact.len());
            let joins = current.ends_with("::")
                || (compact.get(next) == Some(&':') && compact.get(next + 1) == Some(&':'));
            if !joins {
                emit(
                    &mut found,
                    frames.last().cloned().flatten().as_deref(),
                    &current,
                );
                current.clear();
            }
            i = next;
            continue;
        }
        if is_ident(c) || (c == ':' && compact.get(i + 1) == Some(&':')) {
            let step = if c == ':' { 2 } else { 1 };
            current.extend(&compact[i..i + step]);
            i += step;
            continue;
        }
        let prefix = frames.last().cloned().flatten();
        if c == '{' && current.ends_with("::") {
            let group = format!("{}{current}", prefix.unwrap_or_default());
            frames.push(Some(group));
        } else {
            emit(&mut found, prefix.as_deref(), &current);
            match c {
                '{' => frames.push(None),
                '}' => drop(frames.pop()),
                _ => {}
            }
        }
        current.clear();
        i += 1;
    }
    emit(&mut found, None, &current);
    found
}

fn emit(found: &mut Vec<String>, prefix: Option<&str>, path: &str) {
    if path.is_empty() {
        return;
    }
    // A rename keeps its keyword, unprefixed, so that the path before it reads as an opening.
    if path == "as" {
        found.push(path.to_owned());
        return;
    }
    let full = format!("{}{path}", prefix.unwrap_or_default());
    found.push(full.strip_suffix("::self").unwrap_or(&full).to_owned());
}

/// Whether the segments of `entry` appear, in order and adjacent, among those of `path`.
fn names(path: &str, entry: &str) -> bool {
    let path: Vec<&str> = path.split("::").collect();
    let entry: Vec<&str> = entry.split("::").collect();
    path.windows(entry.len())
        .any(|window| window == entry.as_slice())
}

/// Whether an opening, a glob `path::*` or a rename `path as x`, can bring the entry into scope
/// under a shorter or another name: the entry starts with the last segments of the path.
fn opens(path: &str, entry: &str) -> bool {
    let path: Vec<&str> = path.trim_end_matches("::").split("::").collect();
    let entry: Vec<&str> = entry.trim_end_matches('!').split("::").collect();
    (1..=path.len().min(entry.len())).any(|k| entry[..k] == path[path.len() - k..])
}

/// The openings among the paths: each glob, and each path a rename follows.
fn openings(paths: &[String]) -> Vec<&str> {
    paths
        .iter()
        .enumerate()
        .filter(|(i, path)| path.ends_with("::") || paths.get(i + 1).is_some_and(|n| n == "as"))
        .map(|(_, path)| path.as_str())
        .collect()
}

/// Whether the code invokes the macro, as `name!` with no identifier character before it.
fn invokes(code: &str, mac: &str) -> bool {
    code.match_indices(mac)
        .any(|(at, _)| !code[..at].chars().next_back().is_some_and(is_ident))
}

/// The entries of the list the source names.
fn violations(source: &str, list: &str) -> Vec<String> {
    let code = code(source);
    let paths = paths(&code);
    let openings = openings(&paths);
    entries(list)
        .into_iter()
        .filter(|entry| {
            let named = match entry.strip_suffix('!') {
                Some(_) => invokes(&code, entry),
                None => paths.iter().any(|path| names(path, entry)),
            };
            named || openings.iter().any(|opening| opens(opening, entry))
        })
        .map(str::to_owned)
        .collect()
}

/// Whether `src/main.rs` does nothing but call the shell.
fn main_is_thin(source: &str) -> bool {
    let compact: String = code(source)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    MAIN_FORMS.contains(&compact.as_str())
}

/// What is wrong with a rule module's ID: how many `RULE_ID` constants its code declares, and
/// whether the one it declares is an `area/name`. `None` when it declares one well-formed ID.
fn rule_id_problem(source: &str) -> Option<String> {
    let compact: String = code(source)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let declared = compact.matches("constRULE_ID:").count();
    if declared != 1 {
        return Some(format!("declares {declared} RULE_ID constants, not one"));
    }
    let id = rule_id(source).unwrap_or_default();
    (!is_area_name(&id)).then(|| format!("declares the rule ID '{id}', which is no area/name"))
}

/// Whether the ID is two lowercase segments, `area/name`, the name in kebab case.
fn is_area_name(id: &str) -> bool {
    let word = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    };
    match id.split_once('/') {
        Some((area, name)) => word(area) && name.split('-').all(word),
        None => false,
    }
}

/// Whether the list of every rule, the code of `src/rules/mod.rs` without whitespace, has the
/// entry `<module>::RULE`, compared entry by entry.
fn listed(list: &str, module: &str) -> bool {
    let entries = list
        .split_once("ALL:&[Rule]=&[")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map_or("", |(entries, _)| entries);
    entries
        .split(',')
        .any(|entry| entry == format!("{module}::RULE"))
}

/// Whether the word stands at `i` in the code, with no identifier character on either side.
fn word_at(chars: &[char], i: usize, word: &str) -> bool {
    let len = word.chars().count();
    chars
        .get(i..i + len)
        .is_some_and(|w| w.iter().copied().eq(word.chars()))
        && !(i > 0 && is_ident(chars[i - 1]))
        && !chars.get(i + len).copied().is_some_and(is_ident)
}

/// The identifier that starts at the first non-space character from `i`, and the index after it.
fn ident_from(chars: &[char], i: usize) -> Option<(String, usize)> {
    let start = (i..chars.len()).find(|&k| !chars[k].is_whitespace())?;
    let end = (start..chars.len())
        .find(|&k| !is_ident(chars[k]))
        .unwrap_or(chars.len());
    (end > start).then(|| (chars[start..end].iter().collect(), end))
}

/// The type an `impl` block is for, from the text between `impl` and its brace: the type after
/// `for` when it implements a trait, without its generics, references, and lifetimes.
fn impl_type(header: &str) -> String {
    // The header with every generic list, however nested, left out.
    let mut flat = String::new();
    let mut depth = 0usize;
    for c in header.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => flat.push(c),
            _ => {}
        }
    }
    let ty = flat.rsplit(" for ").next().unwrap_or(&flat);
    ty.split_whitespace()
        .map(|word| word.trim_start_matches('&'))
        .find(|word| {
            !word.is_empty() && !word.starts_with('\'') && *word != "mut" && *word != "dyn"
        })
        .unwrap_or_default()
        .split(|c: char| !is_ident(c) && c != ':')
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// The code of each function of the source, its signature and body, by its name: `Type::name`
/// inside an `impl Type` block, the bare name elsewhere. The code of a nested function is its
/// own; the code outside every function is under `<module>`.
fn functions(source: &str) -> Vec<(String, String)> {
    enum Block {
        Impl(String),
        Fn(String),
        Other,
    }
    let chars: Vec<char> = code(source).chars().collect();
    let mut found: Vec<(String, String)> = vec![("<module>".to_owned(), String::new())];
    let mut stack: Vec<Block> = Vec::new();
    // The function whose signature is being read, the brackets open in it, and where an `impl`
    // header started.
    let mut pending: Option<String> = None;
    let mut open = 0usize;
    let mut header: Option<usize> = None;
    let mut i = 0;
    while i < chars.len() {
        let owner = |stack: &[Block], pending: &Option<String>| {
            pending.clone().or_else(|| {
                stack.iter().rev().find_map(|block| match block {
                    Block::Fn(name) => Some(name.clone()),
                    _ => None,
                })
            })
        };
        if word_at(&chars, i, "fn")
            && let Some((name, end)) = ident_from(&chars, i + 2)
        {
            let name = match stack.last() {
                Some(Block::Impl(ty)) => format!("{ty}::{name}"),
                _ => name,
            };
            found.push((name.clone(), String::new()));
            pending = Some(name);
            open = 0;
            i = end;
            continue;
        }
        if pending.is_none() && word_at(&chars, i, "impl") {
            header = Some(i + 4);
        }
        match chars[i] {
            '{' => {
                stack.push(if let Some(name) = pending.take() {
                    Block::Fn(name)
                } else if let Some(start) = header {
                    Block::Impl(impl_type(&chars[start..i].iter().collect::<String>()))
                } else {
                    Block::Other
                });
                header = None;
            }
            '}' => drop(stack.pop()),
            '(' | '[' if pending.is_some() => open += 1,
            ')' | ']' if pending.is_some() => open = open.saturating_sub(1),
            // A declaration without a body ends at its `;`; one inside `[u8; 4]` is no end.
            ';' if open == 0 => pending = None,
            _ => {}
        }
        let name = owner(&stack, &pending).unwrap_or_else(|| "<module>".to_owned());
        if let Some((_, code)) = found.iter_mut().rev().find(|(n, _)| *n == name) {
            code.push(chars[i]);
        }
        i += 1;
    }
    found
}

/// The entries of the guarded list: the file, the function, and the calls it may make.
fn guarded_entries(guarded: &str) -> Vec<(&str, &str, Vec<&str>)> {
    entries(guarded)
        .into_iter()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?, words.next()?, words.collect()))
        })
        .collect()
}

/// The calls of a source under `src/shell/`, named `file` there, that read, list, or resolve
/// in a function the guarded list does not allow them, each with its function.
fn unguarded(file: &str, source: &str, guarded: &str) -> Vec<String> {
    outside(file, source, guarded, READS)
}

/// The calls of `list` in a source under `src/shell/`, named `file` there, in a function the
/// `allowed` list does not allow them, each with its function.
fn outside(file: &str, source: &str, allowed: &str, list: &str) -> Vec<String> {
    let allowed = guarded_entries(allowed);
    functions(source)
        .into_iter()
        .flat_map(|(name, code)| {
            let may: Vec<&str> = allowed
                .iter()
                .filter(|(f, n, _)| *f == file && *n == name)
                .flat_map(|(_, _, calls)| calls.iter().copied())
                .collect();
            violations(&code, list)
                .into_iter()
                .filter(move |entry| !may.contains(&entry.as_str()))
                .map(move |entry| format!("{file}: {name} calls '{entry}'"))
        })
        .collect()
}

#[test]
fn every_rule_module_declares_one_unique_rule_id_and_is_listed() {
    let rules = root().join("src/rules");
    let list = fs::read_to_string(rules.join("mod.rs")).expect("src/rules/mod.rs is readable");
    let list: String = code(&list).chars().filter(|c| !c.is_whitespace()).collect();
    let modules = rule_modules();
    assert!(!modules.is_empty(), "no rule module under src/rules/");
    let mut seen: Vec<String> = Vec::new();
    let mut problems = Vec::new();
    for path in &modules {
        let source = fs::read_to_string(path).expect("a rule module is readable");
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if let Some(problem) = rule_id_problem(&source) {
            problems.push(format!("{}: {problem}", path.display()));
        } else if let Some(id) = rule_id(&source) {
            if seen.contains(&id) {
                problems.push(format!(
                    "{}: the rule ID '{id}' is used twice",
                    path.display()
                ));
            }
            seen.push(id);
        }
        if !listed(&list, stem) {
            problems.push(format!("{}: not in the list of every rule", path.display()));
        }
    }
    assert!(
        problems.is_empty(),
        "the rules break their shape:\n{}",
        problems.join("\n")
    );
}

#[test]
fn a_rule_module_without_exactly_one_well_formed_id_is_found() {
    assert_eq!(
        rule_id_problem("pub const RULE_ID: &str = \"docs/template-release\";"),
        None
    );
    for source in [
        "pub const OTHER: &str = \"docs/x\";",
        "pub const RULE_ID: &str = \"docs/a\";\npub const RULE_ID: &str = \"docs/b\";",
        "pub const RULE_ID: &str = \"Docs/A\";",
        "pub const RULE_ID: &str = \"template-release\";",
        "pub const RULE_ID: &str = \"docs/template--release\";",
        "// pub const RULE_ID: &str = \"docs/a\";",
    ] {
        assert!(rule_id_problem(source).is_some(), "not found in: {source}");
    }
}

/// Verifies: API-upgrade-leaves-clean-merges
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn the_core_names_no_effect() {
    let src = root().join("src");
    let mut files = rust_files(&src, Some(&src.join("shell")));
    files.retain(|path| path != &src.join("main.rs"));
    assert!(!files.is_empty(), "no library source outside src/shell/");
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(path).expect("a source is readable");
            violations(&source, FORBIDDEN)
                .into_iter()
                .map(move |entry| format!("{}: names '{entry}'", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "the core has effects only src/shell/ may have:\n{}",
        found.join("\n")
    );
}

/// The lines of a source that are no comment: a line that opens with `//` after any blanks is
/// dropped, and a line is cut where ` //` starts a trailing comment.
fn uncommented(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| line.find(" //").map_or(line, |at| &line[..at]))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The core of `nuc setup` has no effect, and its core's part names no path of the host: no
/// string of `src/setup.rs` or of `src/setup/close.rs` holds `.github`, and their code calls
/// nothing of the adapter's module, which the shell runs after it (NUC-host-is-an-adapter §5).
/// Verifies: G-13, API-setup-close-removes-budget-list
#[test]
fn the_core_of_setup_has_no_effect_and_its_core_s_part_names_no_host() {
    let src = root().join("src");
    for file in ["setup.rs", "setup/close.rs", "setup/github.rs"] {
        let source = fs::read_to_string(src.join(file)).expect("a source is readable");
        assert_eq!(
            violations(&source, FORBIDDEN),
            Vec::<String>::new(),
            "{file}"
        );
    }
    for file in ["setup.rs", "setup/close.rs"] {
        let core = fs::read_to_string(src.join(file)).expect("the core's part is readable");
        assert!(
            !uncommented(&core).contains(".github"),
            "{file} names a path of the host"
        );
        assert!(
            !code(&core).contains("github::"),
            "{file} calls into the adapter's part"
        );
    }
    let adapter = fs::read_to_string(src.join("setup/github.rs")).expect("the adapter's part");
    assert!(uncommented(&adapter).contains(".github/scripts/setup.sh"));
}

/// Each setup part is named once, by `nuc setup`: no source under `src/` writes its path as a
/// whole string literal a second time, and `upgrade::is_setup_part` holds every path
/// `nuc setup --close` removes of the setup parts or refuses, the issue form of a template finding
/// included. The scan reads the unit tests under `src/` too, so a unit test takes an expected path
/// from the constant. The budget list and the template's plan and backlog, which the close removes
/// too, are no setup parts, so the plan is taken where the plan and the backlog stay, and the
/// budget list, which the close removes on every tree, is left out.
/// Verifies: API-upgrade-leaves-clean-merges, API-close-always-removes-budget-list
#[test]
fn each_setup_part_is_named_once_and_upgrade_leaves_out_what_setup_removes() {
    use nuc::setup::{self, close, github};
    let [skill, pointer] = close::SKILL;
    let parts = [
        setup::SETUP_FILE,
        setup::SCRIPT,
        skill,
        pointer,
        github::SCRIPT,
        github::SELF_TEST,
        github::FINDING_FORM,
    ];
    let sources: Vec<String> = rust_files(&root().join("src"), None)
        .iter()
        .map(|file| uncommented(&fs::read_to_string(file).expect("a source is readable")))
        .collect();
    for part in parts {
        let literal = format!("\"{part}\"");
        let count: usize = sources.iter().map(|s| s.matches(&literal).count()).sum();
        assert_eq!(count, 1, "{part} is written {count} times under src/");
    }

    let core = close::plan(&close::Inputs {
        added: Some(&[]),
        ..close::Inputs::default()
    })
    .expect("planned");
    let mut removed: Vec<String> = github::SCRIPTS.map(str::to_owned).to_vec();
    for step in core.steps.iter().chain(&github::close().steps) {
        match step {
            close::Step::Remove(path) if path == nuc::budget::LIST => {}
            close::Step::Remove(path) => removed.push(path.clone()),
            close::Step::RemoveTree(dir) => removed.push(format!("{dir}/SKILL.md")),
            other => panic!("a step the test does not map: {other:?}"),
        }
    }
    removed.push(pointer.to_owned());
    assert!(removed.contains(&github::FINDING_FORM.to_owned()));
    // The adapter's self-test is neither removed nor refused by `nuc setup`; it is a setup part
    // only for `nuc upgrade` (API-upgrade-leaves-clean-merges).
    removed.push(github::SELF_TEST.to_owned());
    for path in removed {
        assert!(
            nuc::upgrade::is_setup_part(&path),
            "{path} is no setup part"
        );
    }
}

/// The names of the traits the code declares, `trait <name>`.
fn declared_traits(code: &str) -> Vec<String> {
    let chars: Vec<char> = code.chars().collect();
    (0..chars.len())
        .filter(|&i| word_at(&chars, i, "trait"))
        .filter_map(|i| ident_from(&chars, i + "trait".len()).map(|(name, _)| name))
        .collect()
}

/// The ranges of the code inside a `#[cfg(test)]` module, from its `mod` to its closing brace: an
/// attribute counts only where `mod` follows it, past whitespace and other attributes.
fn test_modules(code: &str) -> Vec<std::ops::Range<usize>> {
    let chars: Vec<char> = code.chars().collect();
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..]
            .iter()
            .take(40)
            .filter(|c| !c.is_whitespace())
            .collect();
        if rest.starts_with("#[cfg(test)]") {
            // The `mod <name> {` the attribute stands on, and its matching brace.
            if let Some(m) = attributed_item(&chars, i)
                && word_at(&chars, m, "mod")
                && let Some(open) = (m..chars.len()).find(|&k| chars[k] == '{' || chars[k] == ';')
                && chars[open] == '{'
            {
                let mut depth = 0usize;
                let mut end = chars.len();
                for (k, c) in chars.iter().enumerate().skip(open) {
                    match c {
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                end = k + 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                ranges.push(m..end);
                i = end;
                continue;
            }
        }
        i += 1;
    }
    ranges
}

/// The index of the item the attribute that starts at `i` stands on: past the attribute's brackets,
/// whitespace, and any further attributes.
fn attributed_item(chars: &[char], mut i: usize) -> Option<usize> {
    loop {
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        if chars.get(i) != Some(&'#') {
            return (i < chars.len()).then_some(i);
        }
        let open = (i..chars.len()).find(|&k| chars[k] == '[')?;
        let mut depth = 0usize;
        let mut end = None;
        for (k, c) in chars.iter().enumerate().skip(open) {
            match c {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(k + 1);
                        break;
                    }
                }
                _ => {}
            }
        }
        i = end?;
    }
}

/// The traits the code implements outside a `#[cfg(test)]` module, `impl <Trait> for <Type>`, by
/// the last segment of the trait's path.
fn implemented_traits(code: &str) -> Vec<String> {
    let chars: Vec<char> = code.chars().collect();
    let tests = test_modules(code);
    let mut found = Vec::new();
    for i in (0..chars.len()).filter(|&i| word_at(&chars, i, "impl")) {
        if tests.iter().any(|range| range.contains(&i)) {
            continue;
        }
        let Some(end) = (i..chars.len()).find(|&k| chars[k] == '{' || chars[k] == ';') else {
            continue;
        };
        let header: Vec<char> = chars[i + "impl".len()..end].to_vec();
        // The header with every generic list left out, an arrow's `>` no end of one, and its
        // whitespace, line breaks included, read as one space.
        let mut flat = String::new();
        let mut depth = 0usize;
        for (k, &c) in header.iter().enumerate() {
            match c {
                '<' => depth += 1,
                '>' if k > 0 && header[k - 1] == '-' => {}
                '>' => depth = depth.saturating_sub(1),
                c if depth == 0 && c.is_whitespace() => flat.push(' '),
                _ if depth == 0 => flat.push(c),
                _ => {}
            }
        }
        let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some((trait_path, _)) = flat.split_once(" for ") {
            let name = trait_path.trim().rsplit("::").next().unwrap_or_default();
            found.push(name.trim_start_matches('!').to_owned());
        }
    }
    found
}

/// Each trait the sensors' core declares, in `src/sense.rs` or under `src/sense/`, is implemented
/// only in `src/shell/` or in the core's test code, a `tests.rs` or a `#[cfg(test)]` module: a core
/// that asks the shell is found by its implementation there.
/// Verifies: API-sensors-revision-due-departs
#[test]
fn a_trait_of_the_sensors_core_is_implemented_only_by_the_shell() {
    implemented_only_by_the_shell("sense");
}

/// Each trait the core of `nuc branch` declares, in `src/branch.rs` or under `src/branch/`, is
/// implemented only in `src/shell/` or in the core's test code: the core asks and acts through it,
/// and only the shell takes the steps.
/// Verifies: ARCH-branch-cores-act-through-shell
#[test]
fn a_trait_of_the_branch_core_is_implemented_only_by_the_shell() {
    implemented_only_by_the_shell("branch");
}

/// Each trait the core `src/<core>.rs` and `src/<core>/` declares, one named `Repo` among them, is
/// implemented only in `src/shell/`, in a `tests.rs`, or in a `#[cfg(test)]` module.
fn implemented_only_by_the_shell(core: &str) {
    let src = root().join("src");
    let mut files = rust_files(&src.join(core), None);
    files.push(src.join(format!("{core}.rs")));
    let mut traits = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file).expect("a source is readable");
        traits.extend(declared_traits(&code(&source)));
    }
    assert!(
        traits.iter().any(|t| t == "Repo"),
        "the test finds no trait of the core {core}: {traits:?}"
    );
    let shell = src.join("shell");
    let mut misplaced = Vec::new();
    for file in rust_files(&src, None) {
        if file.starts_with(&shell) || file.file_name().is_some_and(|name| name == "tests.rs") {
            continue;
        }
        let source = fs::read_to_string(&file).expect("a source is readable");
        for name in implemented_traits(&code(&source)) {
            if traits.contains(&name) {
                misplaced.push(format!("{}: impl {name}", file.display()));
            }
        }
    }
    assert!(
        misplaced.is_empty(),
        "a trait of the core {core} implemented outside the shell: {misplaced:?}"
    );
}

/// The reading finds a trait implemented outside a test module, and leaves one inside it.
#[test]
fn an_implementation_outside_a_test_module_is_found() {
    let source = "pub trait Repo { fn x(&self); }\nimpl Repo for Real { fn x(&self) {} }\n\
                  impl<'a> crate::sense::Repo for Other<'a> {}\n\
                  #[cfg(test)]\nmod tests { impl Repo for Fake {} }\nimpl Real { fn y() {} }\n\
                  impl<F: FnMut(u8) -> u8> Repo for W<F> {}\nimpl Repo\n    for Wrapped {}\n\
                  #[cfg(test)]\nfn helper() {}\nmod inner { impl Repo for Hidden {} }\n";
    let code = code(source);
    assert_eq!(declared_traits(&code), ["Repo"]);
    assert_eq!(implemented_traits(&code), ["Repo"; 5]);
}

#[test]
fn the_binary_only_calls_the_shell() {
    let main = root().join("src/main.rs");
    let source = fs::read_to_string(main).expect("src/main.rs is readable");
    assert!(
        main_is_thin(&source),
        "src/main.rs holds more than the call into the shell"
    );
}

#[test]
fn the_list_names_the_effects_of_the_decision() {
    let list = entries(FORBIDDEN);
    for entry in [
        "std::fs",
        "std::process",
        "std::env",
        "std::net",
        "io::stdout",
        "println!",
    ] {
        assert!(list.contains(&entry), "the forbidden list lacks '{entry}'");
    }
}

#[test]
fn a_path_is_found_in_every_form() {
    for source in [
        "use std::fs;",
        "fn f() { std::fs::read(\"x\"); }",
        "use std::{collections::HashMap, fs};",
        "use std::{io::{self, Write}, fs::File};",
        "use ::std::fs::File;",
        "use std::io; fn f() { io::stdout(); }",
        "use std :: { env } ;",
        "use std::*; fn f() { fs::read(\"x\"); }",
        "use std::io::*; fn f() { stdout(); }",
        "use std as s; fn f() { s::fs::read(\"x\"); }",
        "extern crate std as s;",
        "use std::io as sio; fn f() { sio::stdout(); }",
        "use std::{fs as f};",
        "use std::println as say;",
    ] {
        assert!(
            !violations(source, FORBIDDEN).is_empty(),
            "not found in: {source}"
        );
    }
}

#[test]
fn a_macro_is_found() {
    for source in [
        "fn f() { println!(\"x\"); }",
        "fn f() { std::eprintln!(\"x\"); }",
        "fn f() { dbg!(1); }",
    ] {
        assert!(
            !violations(source, FORBIDDEN).is_empty(),
            "not found in: {source}"
        );
    }
}

#[test]
fn comments_literals_and_lookalikes_are_no_effect() {
    for source in [
        "// std::fs::read and println!\nfn f() {}",
        "/* std::process /* nested */ std::env */ fn f() {}",
        "const S: &str = \"std::fs and println!(x)\";",
        "const R: &str = r#\"std::net \"quoted\" \"#;",
        "const C: char = '\"'; fn f<'a>(x: &'a str) -> &'a str { x }",
        "use std::io::Write; use std::collections::HashMap; fn f() { sprintln(); }",
        "mod fsck {} fn f() { my::std_fs::read(); }",
        "use super::*; use std::collections::*; use crate::finding::Finding as F;",
        "fn f() { let r = io::Result::<()>::Ok(()); }",
    ] {
        assert_eq!(
            violations(source, FORBIDDEN),
            Vec::<String>::new(),
            "in: {source}"
        );
    }
}

#[test]
fn a_string_does_not_hide_the_code_after_it() {
    let source = "fn f() { let u = \"https://example.org\"; std::fs::read(u); }";
    assert_eq!(violations(source, FORBIDDEN), ["std::fs"]);
}

#[test]
fn only_the_call_into_the_shell_is_thin() {
    assert!(main_is_thin(
        "use std::process::ExitCode;\n\n// Comment.\nfn main() -> ExitCode {\n    nuc::shell::main()\n}\n"
    ));
    assert!(main_is_thin(
        "fn main() -> std::process::ExitCode { nuc::shell::main() }"
    ));
    assert!(!main_is_thin(
        "use std::process::ExitCode;\nfn main() -> ExitCode {\n    let _ = 1;\n    nuc::shell::main()\n}\n"
    ));
    assert!(!main_is_thin("fn main() { nuc::shell::main(); }"));
}

#[test]
fn a_rule_is_listed_only_by_its_own_entry() {
    let list = "pubconstALL:&[Rule]=&[docs_template_release::RULE,other::RULE];";
    assert!(listed(list, "docs_template_release"));
    assert!(listed(list, "other"));
    assert!(!listed(list, "release"));
    assert!(!listed(list, "template_release"));
    assert!(!listed("pubconstALL:&[Rule]=&[];", "other"));
}

/// The calls of `list` in `src/shell/` outside the functions `allowed` names for them, and each
/// entry of `allowed` checked: a function defined once, calling only what `list` lists.
fn shell_calls_outside(
    allowed: &str,
    allowed_name: &str,
    list: &str,
    list_name: &str,
) -> Vec<String> {
    let shell = root().join("src/shell");
    let files = rust_files(&shell, None);
    assert!(!files.is_empty(), "no source under src/shell/");
    let mut found = Vec::new();
    let mut defined = Vec::new();
    for path in &files {
        let file = path
            .strip_prefix(&shell)
            .expect("a source lies under src/shell/")
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let source = fs::read_to_string(path).expect("a source is readable");
        found.extend(outside(&file, &source, allowed, list));
        defined.extend(
            functions(&source)
                .into_iter()
                .map(|(name, _)| format!("{file} {name}")),
        );
    }
    for (file, name, calls) in guarded_entries(allowed) {
        let entry = format!("{file} {name}");
        let times = defined.iter().filter(|d| **d == entry).count();
        assert_eq!(
            times, 1,
            "{allowed_name} names '{entry}', which src/shell/ defines {times} times, not once"
        );
        for call in calls {
            assert!(
                entries(list).contains(&call),
                "{allowed_name} lets '{entry}' call '{call}', which {list_name} does not list"
            );
        }
    }
    found
}

#[test]
fn the_shell_reads_only_through_the_guard() {
    let found = shell_calls_outside(
        GUARDED,
        "functional_core.guarded",
        READS,
        "functional_core.reads",
    );
    assert!(
        found.is_empty(),
        "the shell reads past Tree::resolve:\n{}",
        found.join("\n")
    );
}

/// Verifies: Q-8, API-upgrade-leaves-clean-merges
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn the_shell_writes_only_where_its_list_says() {
    let found = shell_calls_outside(
        WRITERS,
        "functional_core.writers",
        WRITES,
        "functional_core.writes",
    );
    assert!(
        found.is_empty(),
        "the shell writes in a function functional_core.writers does not name:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_write_outside_the_listed_functions_is_found_by_its_function() {
    let writers = "hook.rs record_pending fs::write fs::rename\n";
    for (source, function, call) in [
        ("fn note() { std::fs::write(p, b); }", "note", "fs::write"),
        (
            "fn record_pending() { fs::remove_file(p); }",
            "record_pending",
            "fs::remove_file",
        ),
        (
            "fn scratch() { fs::create_dir_all(p); }",
            "scratch",
            "fs::create_dir_all",
        ),
        (
            "fn tidy() { std::fs::remove_dir_all(p); }",
            "tidy",
            "fs::remove_dir_all",
        ),
        ("use std::fs::rename;", "<module>", "fs::rename"),
    ] {
        assert_eq!(
            outside("hook.rs", source, writers, WRITES),
            [format!("hook.rs: {function} calls '{call}'")],
            "{source}"
        );
    }
    assert_eq!(
        outside(
            "hook.rs",
            "fn record_pending() { fs::write(p, b).and_then(|()| fs::rename(p, q)); }",
            writers,
            WRITES
        ),
        Vec::<String>::new()
    );
}

/// The functions the list `allowed` lets call `call`, each as `<file> <function>`.
fn allowed_to(allowed: &str, call: &str) -> Vec<String> {
    guarded_entries(allowed)
        .into_iter()
        .filter(|(_, _, calls)| calls.contains(&call))
        .map(|(file, name, _)| format!("{file} {name}"))
        .collect()
}

/// One function of the shell writes a file of the working tree whole: it makes the file beside
/// it anew, as `OpenOptions` may, and renames it over the file. `nuc blobs`, `nuc budget --lower`,
/// and `nuc setup --close` share it, so that no second writer follows a link standing beside the
/// file out of the repository (Q-8). `hook.rs record_pending` renames in the git directory; the
/// lock of `nuc gate` opens its file there. A second function that renames is found by its name.
/// Verifies: Q-8, API-blob-lists-pinned-at-floor, API-budget-silent-on-derived-trees
/// Verifies: API-setup-close-removes-budget-list
#[test]
fn one_function_alone_renames_a_file_beside_another_over_it() {
    assert_eq!(
        allowed_to(WRITERS, "fs::rename"),
        ["hook.rs record_pending", "whole.rs write"],
        "functional_core.writers lets a second function rename a file"
    );
    assert_eq!(
        allowed_to(GUARDED, "OpenOptions"),
        ["gate.rs Lock::take", "whole.rs write"],
        "functional_core.guarded lets a second function open a file to write it"
    );
    assert_eq!(
        outside(
            "blobs.rs",
            "fn write(p: &Path, b: &[u8]) { fs::write(q, b).and_then(|()| fs::rename(q, p)); }",
            WRITERS,
            WRITES
        ),
        [
            "blobs.rs: write calls 'fs::write'",
            "blobs.rs: write calls 'fs::rename'"
        ]
    );
}

/// Verifies: Q-8
#[test]
fn no_source_names_the_system_temporary_directory() {
    let src = root().join("src");
    let found: Vec<String> = rust_files(&src, None)
        .iter()
        .filter(|path| {
            let source = fs::read_to_string(path).expect("a source is readable");
            !violations(&source, "temp_dir").is_empty()
        })
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        found.is_empty(),
        "every write stays inside the repository and its git directory, yet these name temp_dir:\n{}",
        found.join("\n")
    );
    for source in [
        "fn f() { std::env::temp_dir(); }",
        "use std::env::temp_dir;",
        "fn f() { env::temp_dir().join(\"x\"); }",
    ] {
        assert!(!violations(source, "temp_dir").is_empty(), "{source}");
    }
}

#[test]
fn a_read_outside_the_guarded_functions_is_found_by_its_function() {
    let guarded = "tree.rs Tree::read_bytes fs::read\n";
    for (source, function) in [
        ("fn reader() { std::fs::read(\"x\"); }", "reader"),
        (
            "impl Tree { fn other(&self) { fs::read_dir(p); } }",
            "Tree::other",
        ),
        (
            "impl Tree { fn other(&self) { p.read_dir(); } }",
            "Tree::other",
        ),
        ("fn open() -> fs::File { todo!() }", "open"),
        ("fn f() { fn inner() { fs::canonicalize(p); } }", "inner"),
        ("use std::fs::read_to_string;", "<module>"),
        ("use std::fs::{self, read};", "<module>"),
        (
            "impl<T> Show for Tree<T> { fn read_bytes(&self) { fs::read(p); } }",
            "Tree::read_bytes",
        ),
        ("fn helper(x: [u8; 4]) { fs::read(p); }", "helper"),
        (
            "impl<T: Into<Vec<u8>>> Wrap<T> { fn get(&self) { fs::read(p); } }",
            "Wrap::get",
        ),
        (
            "impl<'a> Show for &'a Tree { fn other(&self) { fs::read(p); } }",
            "Tree::other",
        ),
    ] {
        let found = unguarded("other.rs", source, guarded);
        assert!(
            found
                .iter()
                .any(|f| f.starts_with(&format!("other.rs: {function} calls"))),
            "{function} not found in: {source}, found {found:?}"
        );
    }
    assert_eq!(
        unguarded(
            "tree.rs",
            "impl Tree { fn read_bytes(&self) { fs::read(p); } }",
            guarded
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        unguarded(
            "tree.rs",
            "impl Tree { fn read_bytes(&self) {} fn other(&self) { fs::read(p); } }",
            guarded
        ),
        ["tree.rs: Tree::other calls 'fs::read'"]
    );
    // A guarded function may make only the calls its entry names.
    assert_eq!(
        unguarded(
            "tree.rs",
            "impl Tree { fn read_bytes(&self) { fs::read(p); fs::read_dir(d); } }",
            guarded
        ),
        ["tree.rs: Tree::read_bytes calls 'read_dir'"]
    );
    // A function nested in a guarded one is not covered by its entry.
    assert_eq!(
        unguarded(
            "tree.rs",
            "impl Tree { fn read_bytes(&self) { fn h(a: [u8; 1]) { fs::read(p); } } }",
            guarded
        ),
        ["tree.rs: h calls 'fs::read'"]
    );
}

#[test]
fn a_test_of_existence_is_no_read() {
    for source in [
        "fn f() { p.is_file(); p.is_dir(); fs::metadata(p); fs::symlink_metadata(p); }",
        "fn f() { tree.read(p); tree.read_text_files(); Input::SetupFile; }",
        "fn f() { let s = \"fs::read(x)\"; } // fs::read_dir",
    ] {
        assert_eq!(
            unguarded("tree.rs", source, ""),
            Vec::<String>::new(),
            "in: {source}"
        );
    }
}

/// The functions of the source named as a reader of `functional_core.bash`, by their name: a
/// method by its last part, so that `Type::trim` counts as `trim`.
fn bash_readers(source: &str, readers: &str) -> Vec<String> {
    let names = entries(readers);
    functions(source)
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| names.contains(&name.rsplit("::").next().unwrap_or(name)))
        .collect()
}

#[test]
fn the_readings_of_the_bash_s_tools_are_defined_once() {
    let src = root().join("src");
    let files = rust_files(&src, Some(&src.join("bash.rs")));
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(path).expect("a source is readable");
            bash_readers(&source, BASH_READERS)
                .into_iter()
                .map(move |name| format!("{}: defines {name}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "a reading of the bash's tools defined outside src/bash.rs:\n{}",
        found.join("\n")
    );
    let bash = fs::read_to_string(src.join("bash.rs")).expect("src/bash.rs is readable");
    for name in entries(BASH_READERS) {
        assert_eq!(
            bash_readers(&bash, name),
            [name],
            "src/bash.rs defines no '{name}' once, which functional_core.bash names"
        );
    }
}

#[test]
fn a_reader_of_the_bash_s_tools_defined_elsewhere_is_found_by_its_name() {
    let readers = "awk_lines\nis_space\ntrim\n";
    assert_eq!(
        bash_readers("fn lines(t: &[u8]) {} fn awk_lines(t: &[u8]) {}", readers),
        ["awk_lines"]
    );
    assert_eq!(
        bash_readers("impl Text { fn trim(&self) {} }", readers),
        ["Text::trim"]
    );
    assert_eq!(
        bash_readers("fn f() { fn is_space(b: u8) -> bool { b == 32 } }", readers),
        ["is_space"]
    );
    assert!(bash_readers("fn is_spaced() {} // fn trim()", readers).is_empty());
}

/// The names of the rule modules under `src/rules/`.
fn rule_module_names() -> Vec<String> {
    rule_modules()
        .iter()
        .filter_map(|path| path.file_stem()?.to_str().map(str::to_owned))
        .collect()
}

/// The calls of the source into what a rule decides: a path that names a rule module followed by
/// one of the names `outcomes` lists, or a glob that opens a rule module.
fn decides_for_a_rule(source: &str, modules: &[String], outcomes: &str) -> Vec<String> {
    let names = entries(outcomes);
    let code = code(source);
    let paths = paths(&code);
    let openings = openings(&paths);
    let mut found: Vec<String> = paths
        .iter()
        .filter(|path| {
            let segments: Vec<&str> = path.split("::").collect();
            segments
                .windows(2)
                .any(|w| modules.iter().any(|m| m == w[0]) && names.contains(&w[1]))
        })
        .cloned()
        .collect();
    found.extend(
        openings
            .into_iter()
            .filter(|opening| {
                let last = opening.trim_end_matches("::").rsplit("::").next();
                last.is_some_and(|last| modules.iter().any(|m| m == last))
            })
            .map(str::to_owned),
    );
    found
}

#[test]
fn the_shell_calls_no_rule_by_name() {
    let shell = root().join("src/shell");
    let modules = rule_module_names();
    assert!(!modules.is_empty(), "no rule module under src/rules/");
    let files = rust_files(&shell, None);
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let source = fs::read_to_string(path).expect("a source is readable");
            decides_for_a_rule(&source, &modules, OUTCOMES)
                .into_iter()
                .map(move |call| format!("{}: {call}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "the shell calls what a rule decides, which its outcome carries:\n{}",
        found.join("\n")
    );
}

#[test]
fn a_call_into_what_a_rule_decides_is_found() {
    let modules = [
        "docs_prose_width".to_owned(),
        "traceability_coverage".to_owned(),
    ];
    let outcomes = "RULE\nundecided_lines\n";
    for source in [
        "fn f() { let notes = (crate::rules::traceability_coverage::RULE.check)(i).notes; }",
        "use crate::rules::docs_prose_width::undecided_lines;",
        "fn f() { (rules::traceability_coverage::RULE.check)(i); }",
        "use crate::rules::docs_prose_width::*;",
    ] {
        assert!(
            !decides_for_a_rule(source, &modules, outcomes).is_empty(),
            "not found in: {source}"
        );
    }
    for source in [
        "fn f() { rules::docs_prose_width::wide_lines(t); (rule.check)(i); }",
        "fn f() -> rules::docs_prose_width::Width { todo!() }",
        "// rules::traceability_coverage::pending",
    ] {
        assert_eq!(
            decides_for_a_rule(source, &modules, outcomes),
            Vec::<String>::new(),
            "in: {source}"
        );
    }
}

/// The paths a source names that start a process: `std::process::Command`, by whatever path or
/// opening brings it into scope.
fn spawns(source: &str) -> Vec<String> {
    violations(source, "std::process::Command\n")
}

/// Only three modules of `src/` start a process: `src/shell/git.rs`, which starts git alone, the
/// module of `nuc gate` in the shell, `src/shell/gate.rs`, and `src/shell/gh.rs`, which starts `gh`
/// for `nuc sense repo-settings` alone. The test reads their text, not a syntax tree. It holds the
/// rule against a slip, and proves nothing against a start written to evade it.
/// In the gate's module it decides what `resolved_only` names:
/// - `Command` stands only in a `use` or as `Command::new(`;
/// - each start takes a name bound to what `resolve(&<name>.program)` returned, the program of a
///   check `nuc.toml` declares; it starts no bash, since no tree it decides has the runner whose
///   scripts it ran (API-floor-at-v0-19-0);
/// - no string literal is a shell's command option, such as `-c`, `-ec`, or `/c`.
///
/// In the module of `gh` it decides the same, but that its one start takes a name bound to what
/// `resolve(GH)` returned, `GH` the constant `"gh"`, and that it resolves no other name.
///
/// It does not see a start or an option the text does not spell. A macro, a function of another
/// module, or an option built by `concat!` or an escape passes it.
/// Verifies: ARCH-rules-ported-gh-for-settings, SEC-checks-and-gh-spawned-directly
#[test]
fn the_processes_src_starts_are_git_and_the_one_nuc_gate_resolves() {
    let src = root().join("src");
    let shell = src.join("shell");
    let (git_rs, gate_rs, gh_rs) = (
        shell.join("git.rs"),
        shell.join("gate.rs"),
        shell.join("gh.rs"),
    );
    let found: Vec<String> = rust_files(&src, None)
        .into_iter()
        .filter(|path| ![&git_rs, &gate_rs, &gh_rs].contains(&path))
        .flat_map(|path| {
            let source = fs::read_to_string(&path).expect("a source is readable");
            spawns(&source)
                .into_iter()
                .map(move |p| format!("{}: names '{p}'", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "only src/shell/git.rs, src/shell/gate.rs, and src/shell/gh.rs start a process \
         (ARCH-rules-ported-gh-for-settings, SEC-checks-and-gh-spawned-directly):\n{}",
        found.join("\n")
    );
    let git = fs::read_to_string(&git_rs).expect("readable");
    assert!(
        !spawns(&git).is_empty(),
        "src/shell/git.rs no longer names Command"
    );
    let started = git.matches("Command::new(").count();
    assert!(
        started > 0 && started == git.matches("Command::new(\"git\")").count(),
        "src/shell/git.rs starts another program than git"
    );
    let gate = fs::read_to_string(&gate_rs).expect("readable");
    assert_eq!(
        resolved_only(&gate, Module::Gate),
        Ok(1),
        "src/shell/gate.rs"
    );
    let gh = fs::read_to_string(&gh_rs).expect("readable");
    assert!(
        gh.contains("const GH: &str = \"gh\";"),
        "src/shell/gh.rs no longer names gh as its constant"
    );
    assert_eq!(resolved_only(&gh, Module::Gh), Ok(1), "src/shell/gh.rs");
}

/// The module whose starts `resolved_only` reads: the gate's, which starts the declared checks,
/// or the one of `gh`, which imports `resolve` and starts `gh` alone.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Module {
    Gate,
    Gh,
}

impl Module {
    /// Whether the code starts with what the module may resolve.
    fn resolves(self, code: &str) -> bool {
        match self {
            Self::Gate => declared_program(code),
            Self::Gh => asks_gh(code),
        }
    }
}

/// Whether the code starts with `resolve(GH)`: `gh`, the one program of `src/shell/gh.rs`.
fn asks_gh(code: &str) -> bool {
    code.starts_with("resolve(GH)")
}

/// The program `nuc gate` resolves for a declared check comes from `nuc.toml` as `src/config.rs`
/// read it, never from a literal: outside `src/config.rs`, no code of `src/` but its tests builds a
/// `Declared` or sets its field `program`. The test reads text, as the one above.
/// Verifies: SEC-checks-and-gh-spawned-directly
#[test]
fn the_program_of_a_declared_check_is_set_by_the_parser_alone() {
    let config_rs = root().join("src/config.rs");
    let found: Vec<String> = rust_files(&root().join("src"), None)
        .into_iter()
        .filter(|path| path != &config_rs)
        .flat_map(|path| {
            let source = fs::read_to_string(&path).expect("a source is readable");
            builds_declared(&source)
                .into_iter()
                .map(move |line| format!("{}: {line}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "only src/config.rs builds a declared check (SEC-checks-and-gh-spawned-directly):\n{}",
        found.join("\n")
    );
    let config = fs::read_to_string(&config_rs).expect("readable");
    assert!(
        !builds_declared(&config).is_empty(),
        "src/config.rs no longer builds a Declared"
    );
}

/// Each line of the source's code before its tests, comments and literals dropped, that builds a
/// `Declared` or sets a field `program`.
fn builds_declared(source: &str) -> Vec<String> {
    let code = code(source);
    let code = code.split("#[cfg(test)]").next().unwrap_or_default();
    code.lines()
        .filter(|line| {
            let assigned = words(line, "program").into_iter().any(|at| {
                let after = line[at + "program".len()..].trim_start();
                (after.starts_with('=') && !after.starts_with("=="))
                    || (after.starts_with(':') && !after.starts_with("::"))
            });
            assigned || !words(line, "Declared").is_empty() && line.contains("Declared {")
        })
        .map(|line| line.trim().to_owned())
        .collect()
}

#[test]
fn a_declared_check_built_or_its_program_set_is_found() {
    for source in [
        "fn f() { let d = Declared { line: 1, label, program: p, args }; }",
        "fn f(d: &mut Declared) { d.program = \"sh\".to_owned(); }",
        "fn f() -> config::Declared { config::Declared { program, ..todo!() } }",
    ] {
        assert!(
            !builds_declared(source).is_empty(),
            "not found in: {source}"
        );
    }
    for source in [
        "fn f(d: &Declared) { resolve(&d.program); }",
        "fn f(d: &Declared) -> bool { d.program == \"x\" }",
        "// Declared { program: x }\nfn f() {}",
        "fn f() {}\n#[cfg(test)]\nmod tests { fn g() { Declared { program: p }; } }",
    ] {
        assert!(builds_declared(source).is_empty(), "found in: {source}");
    }
}

/// No file of `src/` names `unsafe` or `extern` in its code, comments and literals dropped: `nuc`
/// calls no foreign function, such as a `system` or `posix_spawn` that would start a process past
/// `Command`. The test reads text, as the one above. It refuses a function's ABI (`extern "C" fn`)
/// as well, which `src/` has no need of.
/// Verifies: ARCH-rules-ported-gh-for-settings
#[test]
fn no_source_names_unsafe_or_extern() {
    let mut found = Vec::new();
    for path in rust_files(&root().join("src"), None) {
        let source = code(&fs::read_to_string(&path).expect("a source is readable"));
        for word in ["unsafe", "extern"] {
            if !words(&source, word).is_empty() {
                found.push(format!("{}: names '{word}'", path.display()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "src/ uses no unsafe and declares no foreign function (ARCH-rules-ported-gh-for-settings):\n{}",
        found.join("\n")
    );
}

#[test]
fn unsafe_and_extern_are_found_in_code_alone() {
    let source = code("// unsafe\nlet s = \"extern\";\nunsafe extern \"C\" { fn kill(); }\n");
    assert_eq!(words(&source, "unsafe").len(), 1);
    assert_eq!(words(&source, "extern").len(), 1);
    assert!(words("unsafe_code externs", "unsafe").is_empty());
    assert!(words("unsafe_code externs", "extern").is_empty());
}

/// How many processes the source starts, each the program it resolved, read on its code with
/// comments and literals dropped. `Err` names the first start or value that breaks the rule:
/// - `Command::new` takes something other than a name, or `&` and a name, such as a literal, a
///   constant, or a path built in place;
/// - the function that starts the name binds it otherwise than once, by
///   `let Some(<name>) = resolve(..) else`, or in the module of `gh` also
///   `let <name> = resolve(..)?;`, before the start:
///   every other mention there is a use, followed by `.`, so a shadowing `let`, an assignment, or a
///   closure's parameter is refused;
/// - `Command` stands other than as `Command::new(` or in a line that starts with `use`, followed
///   by `,`, `}`, or `;`: a path passed as a function, such as `map(Command::new)`, or an alias by
///   `as` or `type` is refused;
/// - `resolve` stands other than as its definition, the start of what the module resolves, or,
///   in the module of `gh`, a line that starts with `use`: in the gate's, the program of a
///   declared check, `resolve(&<name>.program)`, so `resolve("sh")`, `resolve(BASH)`, and
///   `resolve(&name)` are refused;
/// - a string literal is a shell's command option: `/c`, `/C`, or `-` and letters among them `c`,
///   such as `-c`, `-ec`, or `-lc`.
fn resolved_only(source: &str, module: Module) -> Result<usize, String> {
    let code = code(source);
    let line = |at: usize| {
        code[at..]
            .lines()
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_owned()
    };
    for at in words(&code, "Command") {
        let after = &code[at + "Command".len()..];
        let start = code[..at].rfind('\n').map_or(0, |n| n + 1);
        let imported =
            code[start..].trim_start().starts_with("use ") && after.starts_with([',', '}', ';']);
        if !(after.starts_with("::new(") || imported) {
            return Err(format!(
                "names Command otherwise than to start a program: {}",
                line(start).trim_start()
            ));
        }
    }
    for at in words(&code, "resolve") {
        let defined = code[..at].ends_with("fn ");
        let start = code[..at].rfind('\n').map_or(0, |n| n + 1);
        let imported = module == Module::Gh && code[start..].trim_start().starts_with("use ");
        if !(defined || imported || module.resolves(&code[at..])) {
            return Err(format!(
                "resolves another program than a declared check's: {}",
                line(at)
            ));
        }
    }
    let mut started = 0;
    for (at, _) in code.match_indices("Command::new(") {
        let rest = &code[at + "Command::new(".len()..];
        let program = rest[..rest.find(')').unwrap_or(rest.len())].trim();
        let name = program.strip_prefix('&').unwrap_or(program).trim();
        let function = words(&code[..at], "fn").last().copied().unwrap_or(0);
        if !is_name(name) || !bound_once(&code[function..at], name, module) {
            return Err(format!(
                "starts a program that is no binding of what resolve returned: {}",
                line(at)
            ));
        }
        started += 1;
    }
    for literal in string_literals(source) {
        let cluster = literal.strip_prefix('-').is_some_and(|options| {
            options.contains('c') && options.bytes().all(|b| b.is_ascii_alphabetic())
        });
        if cluster || ["/c", "/C"].contains(&literal.as_str()) {
            return Err(format!(
                "passes \"{literal}\", which a shell reads as its command"
            ));
        }
    }
    Ok(started)
}

/// Whether the code starts with `resolve(&<name>.program)`: the program of a check `nuc.toml`
/// declares, the field of `config::Declared` that only `src/config.rs` sets, as
/// `the_program_of_a_declared_check_is_set_by_the_parser_alone` holds.
fn declared_program(code: &str) -> bool {
    code.strip_prefix("resolve(&")
        .and_then(|rest| rest.split_once(".program)"))
        .is_some_and(|(name, _)| is_name(name))
}

/// Whether `name` is a binding's name: lowercase letters, digits, and `_`, not led by a digit.
fn is_name(name: &str) -> bool {
    name.bytes().next().is_some_and(|b| !b.is_ascii_digit())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Whether the function's code up to a start binds `name` once, to what `resolve` returned, and
/// otherwise only uses it, each mention followed by `.`; the binding by `?` counts in the module of
/// `gh` alone.
fn bound_once(function: &str, name: &str, module: Module) -> bool {
    let mut bound = 0;
    for at in words(function, name) {
        let after = &function[at + name.len()..];
        let binding = (function[..at].ends_with("let Some(")
            && after.strip_prefix(") = ").is_some_and(|value| {
                after_call(value, "resolve(").is_some_and(|after| after.starts_with(" else"))
            }))
            || (module == Module::Gh
                && function[..at].ends_with("let ")
                && after.strip_prefix(" = ").is_some_and(|value| {
                    after_call(value, "resolve(").is_some_and(|after| after.starts_with("?;"))
                }));
        if binding {
            bound += 1;
        } else if !after.starts_with('.') {
            return false;
        }
    }
    bound == 1
}

/// The code after a call `call...)` that `code` starts with, its parentheses balanced.
fn after_call<'a>(code: &'a str, call: &str) -> Option<&'a str> {
    let mut depth = 1;
    let args = code.strip_prefix(call)?;
    for (at, c) in args.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 1 => return Some(&args[at + 1..]),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// The byte offsets where `word` stands in `code` as a whole identifier.
fn words(code: &str, word: &str) -> Vec<usize> {
    code.match_indices(word)
        .map(|(at, _)| at)
        .filter(|&at| {
            !code[..at].chars().next_back().is_some_and(is_ident)
                && !code[at + word.len()..].chars().next().is_some_and(is_ident)
        })
        .collect()
}

/// The text of each string literal of the source, outside comments, without its prefix, its
/// hashes, and its quotes; escapes are left as written.
fn string_literals(source: &str) -> Vec<String> {
    let chars: Vec<char> = source.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if let Some(end) = skip_comment(&chars, i).or_else(|| skip_char(&chars, i)) {
            i = end;
        } else if let Some(end) = skip_string(&chars, i) {
            let literal: String = chars[i..end].iter().collect();
            let open = literal.find('"').unwrap_or(0);
            let close = literal.rfind('"').unwrap_or(literal.len());
            found.push(literal[open + 1..close.max(open + 1)].to_owned());
            i = end;
        } else {
            i += 1;
        }
    }
    found
}

#[test]
fn a_start_of_a_named_program_or_a_shell_s_command_is_found() {
    let head = "use std::process::{Command, Stdio};\n\
                fn resolve(name: &str) -> Option<PathBuf> { None }\n";
    let run = "fn start(&self, declared: &Declared) {\n\
               let Some(resolved) = resolve(&declared.program) else { return };\n\
               let shown = resolved.display();\n";
    let resolved = format!("{head}{run}");
    assert_eq!(
        resolved_only(
            &format!("{resolved}Command::new(&resolved).args(&declared.args) }}"),
            Module::Gate
        ),
        Ok(1)
    );
    // Two declared checks started, each in its own function.
    assert_eq!(
        resolved_only(
            &format!(
                "{resolved}Command::new(&resolved) }}\n\
             fn g(d: &Declared) {{ let Some(path) = resolve(&d.program) else \
             {{ return }};\nCommand::new(path).args(&d.args) }}"
            ),
            Module::Gate
        ),
        Ok(2)
    );
    // A comment or a string literal that reads like code is no start, no value, and no shell.
    let prose = "// the bash found: none, Command::new(BASH), \"-c\", resolve(BASH)\n\
                 /* let resolved = BASH; */ fn m() { e(\"bash not found: {x}\", '\"'); }\n";
    assert_eq!(
        resolved_only(
            &format!("{prose}{resolved}Command::new(&resolved) }}"),
            Module::Gate
        ),
        Ok(1)
    );
    for start in [
        "Command::new(\"sh\").arg(x)",
        "Command::new( r\"cmd\")",
        "Command::new(BASH)",
        "Command::new(&program)",
        "Command::new(Path::new(resolved))",
        "Command::new(&resolved).args([\"-c\", line])",
        "Command::new(resolved).arg(r#\"/c\"#)",
        // A shadowing binding, an assignment, and a closure's parameter.
        "let resolved = BASH;\nCommand::new(resolved)",
        "let resolved: &str = BASH;\nCommand::new(&resolved)",
        "resolved = Path::new(BASH);\nCommand::new(resolved)",
        "[BASH].map(|resolved| Command::new(resolved))",
        // A binding in another function.
        "}\nfn other(resolved: &Path) { Command::new(resolved)",
        // A shell's command option in a cluster, and cmd's in either case.
        "Command::new(resolved).args([\"-ec\", line])",
        "Command::new(resolved).arg(\"-lc\")",
        "Command::new(resolved).arg(\"/C\")",
        // Another program resolved: bash, a literal, or a name other than a declared program.
        "let Some(bash) = resolve(BASH) else { return };\nCommand::new(bash)",
        "let Some(sh) = resolve(\"sh\") else { return };\nCommand::new(sh)",
        "let Some(sh) = resolve(name) else { return };\nCommand::new(sh)",
        "let Some(sh) = resolve(&name) else { return };\nCommand::new(sh)",
        "let Some(sh) = resolve(&declared.label) else { return };\nCommand::new(sh)",
        "let Some(sh) = resolve(&d.program.clone()) else { return };\nCommand::new(sh)",
        "let _ = [BASH].iter().map(|p| resolve(p));\nCommand::new(resolved)",
        // Command passed as a function, or aliased.
        "[BASH].into_iter().map(Command::new)",
        "std::process::Command::new (resolved)",
        "use std::process::Command as Cm;\nCm::new(resolved)",
        "type Cm = Command;\nCm::new(resolved)",
        // What the module of gh may write: resolve imported, and a binding by `?`.
        "use super::gate::resolve;\nCommand::new(resolved)",
        "let sh = resolve(&d.program)?;\nCommand::new(sh)",
    ] {
        let source = format!("{resolved}{start} }}");
        assert!(
            resolved_only(&source, Module::Gate).is_err(),
            "not found in: {source}"
        );
    }
    // The module of gh: its one program, imported from the gate's module, and no other.
    let gh = "use super::gate::resolve;\nuse std::process::Command;\n\
              fn ask(&self) {\nlet gh = resolve(GH)?;\n";
    assert_eq!(
        resolved_only(&format!("{gh}Command::new(&gh).args(args) }}"), Module::Gh),
        Ok(1)
    );
    for start in [
        "let Some(sh) = resolve(BASH) else { return };\nCommand::new(sh)",
        "let Some(sh) = resolve(&d.program) else { return };\nCommand::new(sh)",
        "Command::new(\"gh\")",
        "let sh = resolve(GH).unwrap_or_default();\nCommand::new(sh)",
    ] {
        let source = format!("{gh}{start} }}");
        assert!(
            resolved_only(&source, Module::Gh).is_err(),
            "not found in: {source}"
        );
    }
}

#[test]
fn a_process_started_elsewhere_is_found() {
    for source in [
        "use std::process::Command; fn f() { Command::new(\"sh\"); }",
        "fn f() { std::process::Command::new(\"sh\"); }",
        "use std::process::*;",
    ] {
        assert!(!spawns(source).is_empty(), "not found in: {source}");
    }
    assert!(spawns("use std::process::ExitCode;").is_empty());
}
