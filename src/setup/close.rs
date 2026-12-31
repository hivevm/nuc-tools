//! The core's part of `nuc setup --close`, as the template's `.agents/skills/setup-project/setup.sh
//! --close` of v0.18.0 did it: it removes the setup file and what exists only for it
//! (API-setup-close-removes-budget-list §6). It takes the files it edits, the listing of
//! `docs/plan/` and `docs/backlog/`, and the paths the commit of the setup file added, as values,
//! and returns its edits and removals as a [`Plan`], which the shell writes (§9). It refuses the
//! template's title and a setup file no commit holds before the plan (§8). It names no file of
//! the host (NUC-host-is-an-adapter §5). On a tree without the template's budget ADR it removes
//! the budget list too (API-setup-close-removes-budget-list §6).
//!
//! The script's awk and sed read bytes, so every reading here is of bytes, as in the C locale.

use crate::bash::{awk_lines, contains, is_space};

use super::{Mode, SETUP_FILE};

/// The README, whose notes the close removes and whose title refuses it.
pub const README: &str = "README.md";

/// The guide whose Project Layout names the setup file.
pub const CONTRIBUTING: &str = "CONTRIBUTING.md";

/// The two directories whose files the commit of the setup file added go.
pub const WORK: [&str; 2] = ["docs/plan", "docs/backlog"];

/// The setup skill, and its pointer.
pub const SKILL: [&str; 2] = [
    ".agents/skills/setup-project",
    ".claude/skills/setup-project",
];

/// The template's budget list, which the close removes on a tree without the budget ADR
/// (API-setup-close-removes-budget-list §6).
pub const BUDGET_LIST: &str = crate::budget::LIST;

/// The template's budget ADR, whose presence, read without following a link, marks a tree before
/// the cut of v0.19.0, which keeps the list.
pub const BUDGET_ADR: &str = concat!("docs/adr/NUC-", "rule-text-is-budgeted", ".md");

/// The directory of [`BUDGET_ADR`], which the close resolves inside the repository before it reads
/// what stands there (Q-12).
pub const BUDGET_ADR_DIR: &str = "docs/adr";

/// The reasons of the refusals of the close beside the scripts': the template's title, no commit
/// that holds the setup file, a path outside the repository, and a write that failed.
pub const TITLE_REASON: &str = "title";
pub const COMMIT_REASON: &str = "commit";
pub const OUTSIDE_REASON: &str = "outside";
pub const WRITE_REASON: &str = "write";

/// The line that opens the listing of the plan and the backlog, the script's.
pub const WORK_HEADER: &str =
    "The template's plan and backlog, under docs/plan/ and docs/backlog/:";

/// The line the close ends with (API-setup-close-removes-budget-list §10).
pub const CLOSED: &str = "Template setup closed. Run the checks: the rule docs/template-identity \
                          names what the setup left open.";

/// What stands at a path of the listing, read without following a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Dir,
    /// A regular file, which `find -type f` lists.
    Regular,
    /// A symbolic link or anything else, which neither `find -type f` nor `-type d` lists.
    Other,
}

/// What the close reads, each value read by the shell from the repository.
#[derive(Debug, Default, Clone, Copy)]
pub struct Inputs<'a> {
    /// The bytes of the README, `CONTRIBUTING.md`, and `nuc.toml`, each none where it is no file.
    pub readme: Option<&'a [u8]>,
    pub contributing: Option<&'a [u8]>,
    pub config: Option<&'a [u8]>,
    /// Each path under `docs/plan/` and `docs/backlog/` that the first commit which added the
    /// setup file added, in git's order, with whether something stands there that `-e` finds and
    /// that is no directory; none where no commit holds the setup file.
    pub added: Option<&'a [(String, bool)]>,
    /// Each entry of `docs/plan` and `docs/backlog`, the two included, and each entry below a
    /// directory among them, no link followed.
    pub listing: &'a [(String, Kind)],
    /// Whether something stands at [`BUDGET_ADR`], read without following a link.
    pub budget_adr: bool,
}

/// One step of the plan, a path from the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Remove the file or the link there, as `rm -f` does; nothing where none stands.
    Remove(String),
    /// Write the file whole with these bytes.
    Write(&'static str, Vec<u8>),
    /// Remove the directory there, which the steps before leave empty.
    RemoveDir(String),
    /// Remove what stands there, a directory with all below it, as `rm -rf` does.
    RemoveTree(&'static str),
}

/// The close as a plan: its steps in the script's order, and the lines it prints once they are
/// written.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Plan {
    pub steps: Vec<Step>,
    pub lines: Vec<Vec<u8>>,
}

/// The refusal of the close with its reason, keyed `[setup/close:<reason>]`.
pub fn refusal(reason: &str, message: &str) -> String {
    format!("{message} [{}:{reason}]", Mode::Close.key())
}

/// The close planned, or its refusal: the template's title in the README, then no commit that
/// holds the setup file (API-setup-close-removes-budget-list §8). The steps are the script's:
/// the setup file, the README's notes, the Project Layout's row, the setup's checks, the
/// template's plan and backlog with each directory left empty, and the skill with its pointer;
/// then the budget list, where nothing stands at the budget ADR
/// (API-setup-close-removes-budget-list §6).
pub fn plan(inputs: &Inputs) -> Result<Plan, String> {
    title(inputs.readme)?;
    let Some(added) = inputs.added else {
        return Err(refusal(
            COMMIT_REASON,
            "no commit holds the copy of the template — commit it first, so the close can tell \
             the template's plan and backlog from the project's.",
        ));
    };
    let mut steps = vec![Step::Remove(SETUP_FILE.to_owned())];
    let edits = [
        (README, inputs.readme.map(readme_without_notes)),
        (CONTRIBUTING, inputs.contributing.map(layout_without_row)),
        (super::CONFIG, inputs.config.map(config_without_checks)),
    ];
    let originals = [inputs.readme, inputs.contributing, inputs.config];
    for ((path, edited), original) in edits.into_iter().zip(originals) {
        if let Some(edited) = edited.filter(|edited| Some(edited.as_slice()) != original) {
            steps.push(Step::Write(path, edited));
        }
    }
    let (work, lines) = template_work(added, inputs.listing);
    steps.extend(work);
    steps.extend(SKILL.map(Step::RemoveTree));
    // The budget list goes last, on a tree from the cut of v0.19.0 on, and no line names it
    // (API-setup-close-removes-budget-list §6, §10).
    if !inputs.budget_adr {
        steps.push(Step::Remove(BUDGET_LIST.to_owned()));
    }
    Ok(Plan { steps, lines })
}

/// The refusal of the close while the README, `readme`, carries the template's title, in the
/// script's words, so that the template's own tree stays.
fn title(readme: Option<&[u8]>) -> Result<(), String> {
    if readme.is_some_and(carries_title) {
        return Err(refusal(
            TITLE_REASON,
            "the README still carries the template's title — close the setup after step 1.",
        ));
    }
    Ok(())
}

/// Whether a line of the README starts with the template's title, as `grep -q '^# NUC — an
/// Agentic'` finds it.
fn carries_title(readme: &[u8]) -> bool {
    awk_lines(readme)
        .iter()
        .any(|line| line.starts_with("# NUC — an Agentic".as_bytes()))
}

/// The README without the setup's notes, as the script's awk and then its sed write it: the NOTE
/// block whose line after `> [!NOTE]` says the project still carries its template setup, through
/// the blank line that ends it, and each paragraph from a line that starts `> Setting the project
/// up` through the next blank line. Another NOTE block stays. The awk ends every line with a
/// newline.
fn readme_without_notes(readme: &[u8]) -> Vec<u8> {
    let mut kept: Vec<&[u8]> = Vec::new();
    let (mut held, mut skip) = (None, false);
    for line in awk_lines(readme) {
        if let Some(note) = held.take() {
            if contains(line, b"still carries its template setup") {
                skip = true;
            } else {
                kept.push(note);
            }
        }
        if skip {
            skip = !line.is_empty();
            continue;
        }
        if line == b"> [!NOTE]" {
            held = Some(line);
            continue;
        }
        kept.push(line);
    }
    kept.extend(held);
    let mut inside = false;
    let mut out = Vec::new();
    for line in kept {
        if inside {
            inside = !line.is_empty();
        } else if line.starts_with(b"> Setting the project up") {
            inside = true;
        } else {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

/// `CONTRIBUTING.md` without the setup file's row in the Project Layout, as
/// `sed '/^TEMPLATE-SETUP\.md /d'` writes it: each line that starts with the setup file's name and
/// a space goes, and a last line without a newline stays without one.
fn layout_without_row(contributing: &[u8]) -> Vec<u8> {
    let row = [SETUP_FILE.as_bytes(), b" "].concat();
    let lines = awk_lines(contributing);
    let mut out = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if line.starts_with(&row) {
            continue;
        }
        out.extend_from_slice(line);
        if at + 1 < lines.len() || contributing.ends_with(b"\n") {
            out.push(b'\n');
        }
    }
    out
}

/// `nuc.toml` without the setup's checks, as the script's awk writes it: each `[[check]]` table
/// whose label starts with `Setup `, from its `[[check]]` line through the line that closes its
/// `run` array, with the comment lines directly above it and the blank line before those. Every
/// other line stays, each ended with a newline.
fn config_without_checks(config: &[u8]) -> Vec<u8> {
    let lines = awk_lines(config);
    let mut dropped = vec![false; lines.len()];
    for (i, &line) in lines.iter().enumerate() {
        if line != b"[[check]]" {
            continue;
        }
        let (mut setup, mut end) = (false, None);
        for (j, &next) in lines.iter().enumerate().skip(i + 1) {
            if after_space(next).starts_with(b"[") {
                break;
            }
            if is_setup_label(next) {
                setup = true;
            }
            if end.is_none() && is_run(next) {
                let last = lines.len() - 1;
                end = Some(
                    (j..last)
                        .find(|&at| closes_array(lines[at]))
                        .unwrap_or(last),
                );
            }
        }
        let Some(end) = end.filter(|_| setup) else {
            continue;
        };
        let mut start = i;
        while start > 0 && lines[start - 1].starts_with(b"#") {
            start -= 1;
        }
        if start > 0 && lines[start - 1].is_empty() {
            start -= 1;
        }
        dropped[start..=end].fill(true);
    }
    let mut out = Vec::new();
    for (line, dropped) in lines.into_iter().zip(dropped) {
        if !dropped {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

/// The line without the POSIX space that leads it.
fn after_space(line: &[u8]) -> &[u8] {
    let start = line
        .iter()
        .position(|&b| !is_space(b))
        .unwrap_or(line.len());
    &line[start..]
}

/// Whether the line is `label`, space, `=`, space, and `"Setup `, as
/// `/^label[[:space:]]*=[[:space:]]*"Setup /` matches it.
fn is_setup_label(line: &[u8]) -> bool {
    line.strip_prefix(b"label")
        .map(after_space)
        .and_then(|rest| rest.strip_prefix(b"="))
        .is_some_and(|rest| after_space(rest).starts_with(b"\"Setup "))
}

/// Whether the line is `run`, space, and `=`, as `/^run[[:space:]]*=/` matches it.
fn is_run(line: &[u8]) -> bool {
    line.strip_prefix(b"run")
        .is_some_and(|rest| after_space(rest).starts_with(b"="))
}

/// Whether a `]` of the line is followed by space alone, or by space and a comment, as
/// `/\][[:space:]]*(#.*)?$/` matches it.
fn closes_array(line: &[u8]) -> bool {
    line.iter().enumerate().any(|(at, &b)| {
        let rest = after_space(&line[at + 1..]);
        b == b']' && (rest.is_empty() || rest.starts_with(b"#"))
    })
}

/// The steps and the lines of the template's plan and backlog, as the script's
/// `close_template_work` takes them: each path the commit added where something stands, removed
/// and named; then each directory of the listing that holds nothing but directories once they
/// are removed, the deepest first, as `find -depth -type d -empty -delete` removes them; then each
/// regular file that stays, named as kept, in the order of its bytes, as `sort` in the C locale
/// orders them.
fn template_work(
    added: &[(String, bool)],
    listing: &[(String, Kind)],
) -> (Vec<Step>, Vec<Vec<u8>>) {
    let mut steps = Vec::new();
    let mut lines = vec![WORK_HEADER.as_bytes().to_vec()];
    let mut removed: Vec<&str> = Vec::new();
    for (path, present) in added {
        if *present {
            steps.push(Step::Remove(path.clone()));
            lines.push(format!("  removed: {path}").into_bytes());
            removed.push(path);
        }
    }
    let left: Vec<&str> = listing
        .iter()
        .filter(|(path, kind)| *kind != Kind::Dir && !removed.contains(&path.as_str()))
        .map(|(path, _)| path.as_str())
        .collect();
    let mut dirs: Vec<&str> = listing
        .iter()
        .filter(|(_, kind)| *kind == Kind::Dir)
        .map(|(path, _)| path.as_str())
        .filter(|dir| {
            !left.iter().any(|path| {
                path.strip_prefix(dir)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
        })
        .collect();
    dirs.sort_unstable_by(|a, b| b.cmp(a));
    steps.extend(dirs.into_iter().map(|dir| Step::RemoveDir(dir.to_owned())));
    let mut kept: Vec<&str> = listing
        .iter()
        .filter(|(path, kind)| *kind == Kind::Regular && !removed.contains(&path.as_str()))
        .map(|(path, _)| path.as_str())
        .collect();
    kept.sort_unstable();
    lines.extend(
        kept.into_iter()
            .map(|path| format!("  kept: {path}").into_bytes()),
    );
    lines.push(CLOSED.as_bytes().to_vec());
    (steps, lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(bytes: &[u8]) -> &str {
        std::str::from_utf8(bytes).expect("UTF-8")
    }

    // The title refuses before the commit, and no commit refuses, each under its key.
    #[test]
    fn the_title_and_then_no_commit_refuse_the_close() {
        let title = b"x\n# NUC \xe2\x80\x94 an Agentic, Specification-Oriented Starter Template\n";
        let refused = plan(&Inputs {
            readme: Some(title),
            ..Inputs::default()
        })
        .expect_err("refused");
        assert!(refused.ends_with("[setup/close:title]"), "{refused}");
        let refused = plan(&Inputs {
            readme: Some(b"# NUC \xe2\x80\x94 an Agentic"),
            added: Some(&[]),
            ..Inputs::default()
        })
        .expect_err("refused");
        assert!(refused.ends_with("[setup/close:title]"), "{refused}");
        let refused = plan(&Inputs {
            readme: Some(b" # NUC \xe2\x80\x94 an Agentic\n"),
            ..Inputs::default()
        })
        .expect_err("refused");
        assert!(refused.ends_with("[setup/close:commit]"), "{refused}");
        assert!(
            plan(&Inputs {
                added: Some(&[]),
                ..Inputs::default()
            })
            .is_ok()
        );
    }

    // The setup's NOTE block goes through its blank line, another NOTE stays, a NOTE that ends the
    // file stays, and the paragraph 'Setting the project up' goes through the next blank line;
    // every line ends with a newline after.
    #[test]
    fn the_readme_loses_the_setup_s_note_and_paragraph_alone() {
        let readme = "# F\n\n> [!NOTE]\n> **This project still carries its template setup.** x\n\
                      > more\n\n## Next\n> [!NOTE]\n> own\n\n> Setting the project up? y\n> z\n\n\
                      after\n> [!NOTE]\n> [!NOTE]\n> still carries its template setup\nend\n\n\
                      tail\n> [!NOTE]";
        assert_eq!(
            text(&readme_without_notes(readme.as_bytes())),
            "# F\n\n## Next\n> [!NOTE]\n> own\n\nafter\n> [!NOTE]\ntail\n> [!NOTE]\n"
        );
        assert_eq!(readme_without_notes(b""), b"");
        assert_eq!(
            text(&readme_without_notes(b"> Setting the project up\nall\n")),
            ""
        );
    }

    // The row of the setup file goes, with its space; a last line keeps its missing newline.
    #[test]
    fn the_layout_loses_the_row_of_the_setup_file() {
        let layout = "a\nTEMPLATE-SETUP.md     # one-time\nTEMPLATE-SETUP.md\nb";
        assert_eq!(
            text(&layout_without_row(layout.as_bytes())),
            "a\nTEMPLATE-SETUP.md\nb"
        );
        assert_eq!(text(&layout_without_row(b"a\nTEMPLATE-SETUP.md x")), "a\n");
        assert_eq!(text(&layout_without_row(b"\n")), "\n");
    }

    // A table labelled 'Setup ' goes from its comment and blank line through its run array, which
    // may span lines or close with a comment; a table without a run, or of another label, stays.
    #[test]
    fn the_config_loses_the_setup_s_tables_alone() {
        let config = "a = 1\n\n# own\n[[check]]\nlabel = \"Own\"\nrun = [\"x\"]\n\n# one\n# two\n\
                      [[check]]\nlabel=\"Setup x\"\nrun = [\n  \"y\",\n] # done\nafter = 1\n\n\
                      [[check]]\nlabel = \"Setup none\"\n\n[[check]]\nlabel = \"Setupx\"\n\
                      run = [\"z\"]\n[[check]]\n  run  =  [\"w\",\nlabel = \"Setup open\"";
        assert_eq!(
            text(&config_without_checks(config.as_bytes())),
            "a = 1\n\n# own\n[[check]]\nlabel = \"Own\"\nrun = [\"x\"]\nafter = 1\n\n\
             [[check]]\nlabel = \"Setup none\"\n\n[[check]]\nlabel = \"Setupx\"\nrun = [\"z\"]\n\
             [[check]]\n  run  =  [\"w\",\nlabel = \"Setup open\"\n"
        );
        let open = "[[check]]\nlabel = \"Setup a\"\nrun = [\"w\",\n\"v\"";
        assert_eq!(text(&config_without_checks(open.as_bytes())), "");
        assert!(closes_array(b"] \t# c") && closes_array(b"a]]") && !closes_array(b"] x"));
    }

    // The commit's files that stand are removed and named; a directory left with nothing but
    // directories goes, the deepest first; each regular file that stays is named, sorted.
    #[test]
    fn the_template_s_work_goes_and_the_project_s_stays() {
        let added = [
            ("docs/plan/t/01.md".to_owned(), true),
            ("docs/plan/gone.md".to_owned(), false),
            ("docs/backlog/b.md".to_owned(), true),
        ];
        let listing = [
            ("docs/plan".to_owned(), Kind::Dir),
            ("docs/plan/t".to_owned(), Kind::Dir),
            ("docs/plan/t/01.md".to_owned(), Kind::Regular),
            ("docs/plan/t/e".to_owned(), Kind::Dir),
            ("docs/plan/own".to_owned(), Kind::Dir),
            ("docs/plan/own/z.md".to_owned(), Kind::Regular),
            ("docs/plan/own/a.md".to_owned(), Kind::Regular),
            ("docs/plan/l".to_owned(), Kind::Dir),
            ("docs/plan/l/link".to_owned(), Kind::Other),
            ("docs/backlog".to_owned(), Kind::Dir),
            ("docs/backlog/b.md".to_owned(), Kind::Regular),
        ];
        let (steps, lines) = template_work(&added, &listing);
        assert_eq!(
            steps,
            [
                Step::Remove("docs/plan/t/01.md".to_owned()),
                Step::Remove("docs/backlog/b.md".to_owned()),
                Step::RemoveDir("docs/plan/t/e".to_owned()),
                Step::RemoveDir("docs/plan/t".to_owned()),
                Step::RemoveDir("docs/backlog".to_owned()),
            ]
        );
        let lines: Vec<&str> = lines.iter().map(|line| text(line)).collect();
        assert_eq!(
            lines,
            [
                WORK_HEADER,
                "  removed: docs/plan/t/01.md",
                "  removed: docs/backlog/b.md",
                "  kept: docs/plan/own/a.md",
                "  kept: docs/plan/own/z.md",
                CLOSED,
            ]
        );
    }

    // The plan's steps in the script's order, a file written only where its bytes change.
    #[test]
    fn the_plan_takes_the_script_s_order() {
        let plan = plan(&Inputs {
            readme: Some(b"# F\n"),
            contributing: Some(b"TEMPLATE-SETUP.md  # x\n"),
            config: Some(b"[[check]]\nlabel = \"Setup a\"\nrun = []\n"),
            added: Some(&[("docs/plan/a.md".to_owned(), true)]),
            listing: &[],
            budget_adr: false,
        })
        .expect("planned");
        assert_eq!(
            plan.steps,
            [
                Step::Remove(SETUP_FILE.to_owned()),
                Step::Write(CONTRIBUTING, Vec::new()),
                Step::Write(super::super::CONFIG, Vec::new()),
                Step::Remove("docs/plan/a.md".to_owned()),
                Step::RemoveTree(SKILL[0]),
                Step::RemoveTree(SKILL[1]),
                Step::Remove(BUDGET_LIST.to_owned()),
            ]
        );
    }

    // Verifies: API-setup-close-removes-budget-list
    // The budget list goes as the last step of the core's part where nothing stands at the budget
    // ADR, and stays where something does; the lines stay the same either way.
    #[test]
    fn the_budget_list_goes_last_where_no_budget_adr_stands() {
        let inputs = |budget_adr| Inputs {
            added: Some(&[]),
            budget_adr,
            ..Inputs::default()
        };
        let gone = plan(&inputs(false)).expect("planned");
        assert_eq!(
            gone.steps.last(),
            Some(&Step::Remove(BUDGET_LIST.to_owned()))
        );
        let kept = plan(&inputs(true)).expect("planned");
        assert_eq!(kept.steps.last(), Some(&Step::RemoveTree(SKILL[1])));
        assert!(!kept.steps.contains(&Step::Remove(BUDGET_LIST.to_owned())));
        assert_eq!(gone.lines, kept.lines);
    }
}
