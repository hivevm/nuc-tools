//! `nuc setup --open|--close`: the template setup's two acts that the template's setup scripts of
//! v0.18.0 did, the core's `.agents/skills/setup-project/setup.sh` and then the GitHub adapter's
//! (API-setup-reads-the-repository-itself, G-13). This module is the core's part: the arguments,
//! the refusal of a tree that still ships a script, and what `--open` lists of the core's steps,
//! read from values the shell hands it; [`close`] plans the core's part of `--close`. It names no
//! file of the host (NUC-host-is-an-adapter §5); the adapter's part is [`github`], which the shell
//! runs after this one.
//!
//! The script's awk, grep, and sed read bytes, so every reading here is of bytes, as in the C
//! locale: a byte of no UTF-8 passes through as it was.

pub mod close;
pub mod github;

use crate::bash::{awk_lines, sed_lines};

/// The setup file: while it exists the setup still runs.
pub const SETUP_FILE: &str = "TEMPLATE-SETUP.md";

/// The core's setup script, which a tree `nuc setup` runs on no longer ships.
pub const SCRIPT: &str = ".agents/skills/setup-project/setup.sh";

/// The file whose rules name the areas `--open` lists the findings of.
pub const CONFIG: &str = "nuc.toml";

/// The specification, whose sections still reading `…` `--open` lists.
pub const SPECIFICATION: &str = "docs/SPECIFICATION.md";

/// The overview, whose *Building blocks* step 7 reads for a golden path.
pub const OVERVIEW: &str = "docs/ARCHITECTURE.md";

/// The usage of the command.
pub const USAGE: &str = "usage: nuc setup --open|--close [--repo <path>]";

/// The reason of the refusal of a tree that still ships a setup script.
pub const SCRIPT_REASON: &str = "script";

/// The line `--open` prints once the setup file is gone, the script's.
pub const DONE: &str =
    "Template setup: TEMPLATE-SETUP.md is gone, the setup is done — nothing to list.";

/// The line of step 7, the script's.
pub const STEP_7: &str =
    "  - step 7: docs/ARCHITECTURE.md names no golden path under Building blocks";

/// The two acts of the setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `--open`: list what the setup still leaves open, and change nothing.
    Open,
    /// `--close`: remove the setup file and what exists only for it.
    Close,
}

impl Mode {
    /// The mode as its key names it, `open` or `close`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Close => "close",
        }
    }

    /// The rule ID of the keys of the mode's refusals, `setup/<mode>`.
    pub fn key(self) -> String {
        format!("setup/{}", self.name())
    }

    /// The reasons of the mode's refusals, each under [`Mode::key`].
    pub fn reasons(self) -> &'static [&'static str] {
        match self {
            Self::Open => &[SCRIPT_REASON],
            Self::Close => &[
                SCRIPT_REASON,
                close::TITLE_REASON,
                close::COMMIT_REASON,
                close::OUTSIDE_REASON,
                close::WRITE_REASON,
            ],
        }
    }
}

/// The arguments of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arguments<'a> {
    pub mode: Mode,
    /// The repository `--repo` names, none for the one the working directory is in.
    pub repo: Option<&'a str>,
}

/// The arguments read in any order: exactly one of `--open` and `--close`, and `--repo <path>` at
/// most once; none, the usage error, for no mode, two modes, or any other argument
/// (API-setup-reads-the-repository-itself §1).
pub fn arguments<'a>(args: &[&'a str]) -> Option<Arguments<'a>> {
    let (mut mode, mut repo) = (None, None);
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        match arg {
            "--open" if mode.is_none() => mode = Some(Mode::Open),
            "--close" if mode.is_none() => mode = Some(Mode::Close),
            "--repo" if repo.is_none() => repo = Some(*rest.next()?),
            _ => return None,
        }
    }
    Some(Arguments { mode: mode?, repo })
}

/// The refusal of a tree that ships one of the template's setup scripts, `present`, each named;
/// none where it ships neither (API-setup-reads-the-repository-itself §2).
pub fn refused(mode: Mode, present: &[&str]) -> Option<String> {
    if present.is_empty() {
        return None;
    }
    let (noun, pronoun) = if present.len() == 1 {
        ("script", "it")
    } else {
        ("scripts", "them")
    };
    Some(format!(
        "the tree still ships the template's setup {noun} {}, which nuc setup replaces; a tree \
         runs one implementation of a step, so nuc setup runs once the template's release deletes \
         {pronoun} (API-setup-reads-the-repository-itself §2) [{}:{SCRIPT_REASON}]",
        present.join(" and "),
        mode.key()
    ))
}

/// What the core's part of `--open` lists while the setup file exists, one line each, in the
/// script's order: the findings of the rules on the view without the setup file, then each
/// section of the specification still reading `…`, then step 7
/// (API-setup-reads-the-repository-itself §4). `findings` is what `nuc check` writes in text on
/// that view, `config` the bytes of `nuc.toml`, `specification` and `overview` those of the two
/// documents, each none where it is no file.
pub fn open(
    findings: &[u8],
    config: Option<&[u8]>,
    specification: Option<&[u8]>,
    overview: Option<&[u8]>,
) -> Vec<Vec<u8>> {
    let mut lines = listed(findings, &areas(config));
    lines.extend(unwritten(specification));
    lines.extend(no_golden_path(overview).then(|| STEP_7.as_bytes().to_vec()));
    lines
}

/// The areas whose findings `--open` lists: `docs`, then each area of a
/// `"<area>/template-identity"` that `nuc.toml` holds anywhere, as `grep -oE
/// '"[a-z]+/template-identity"'` finds it, a comment included, `docs` not twice.
fn areas(config: Option<&[u8]>) -> Vec<Vec<u8>> {
    static NAMED: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
    let named = NAMED.get_or_init(|| {
        regex::bytes::Regex::new(r#"(?-u)"([a-z]+)/template-identity""#).expect("a valid pattern")
    });
    let mut areas = vec![b"docs".to_vec()];
    for line in config.map(sed_lines).into_iter().flatten() {
        for found in named.captures_iter(line) {
            let area = &found[1];
            if area != b"docs" {
                areas.push(area.to_vec());
            }
        }
    }
    areas
}

/// The lines of `findings` that end in the key of an area of `areas`, `[<area>/<name>:<reason>]`
/// with a name of lower-case letters and hyphens and a reason of lower-case letters, and that do
/// not name the setup file, each after `  - `, as the script's `grep -E`, `grep -v`, and `sed`
/// keep them.
fn listed(findings: &[u8], areas: &[Vec<u8>]) -> Vec<Vec<u8>> {
    sed_lines(findings)
        .filter(|line| ends_in_key(line, areas))
        .filter(|line| !crate::bash::contains(line, SETUP_FILE.as_bytes()))
        .map(|line| [b"  - ", line].concat())
        .collect()
}

/// Whether the line ends in `[<area>/<name>:<reason>]` for an area of `areas`, as
/// `\[(<areas>)/[a-z-]+:[a-z]+\]$` matches it.
fn ends_in_key(line: &[u8], areas: &[Vec<u8>]) -> bool {
    let Some(inner) = line.strip_suffix(b"]") else {
        return false;
    };
    let Some(colon) = inner.iter().rposition(|&b| b == b':') else {
        return false;
    };
    let reason = &inner[colon + 1..];
    if reason.is_empty() || !reason.iter().all(u8::is_ascii_lowercase) {
        return false;
    }
    let before = &inner[..colon];
    let name_len = before
        .iter()
        .rev()
        .take_while(|&&b| b.is_ascii_lowercase() || b == b'-')
        .count();
    if name_len == 0 {
        return false;
    }
    let Some(head) = before[..before.len() - name_len].strip_suffix(b"/") else {
        return false;
    };
    areas.iter().any(|area| {
        head.strip_suffix(area.as_slice())
            .is_some_and(|open| open.ends_with(b"["))
    })
}

/// Each section of the specification with a line that still reads `…`, once, in the order of the
/// first such line, as the script's awk finds them: a section is the text after `## ` of the last
/// heading line before, empty before the first, and a line reads `…` where it is `…` or ends in
/// ` …` or `*…`.
fn unwritten(specification: Option<&[u8]>) -> Vec<Vec<u8>> {
    let ellipsis = "…".as_bytes();
    let mut section: &[u8] = b"";
    let mut seen: Vec<&[u8]> = Vec::new();
    let mut lines = Vec::new();
    for line in specification.map(awk_lines).unwrap_or_default() {
        if let Some(heading) = line.strip_prefix(b"## ") {
            section = heading;
            continue;
        }
        let Some(before) = line.strip_suffix(ellipsis) else {
            continue;
        };
        let reads = before.is_empty() || before.ends_with(b" ") || before.ends_with(b"*");
        if reads && !seen.contains(&section) {
            seen.push(section);
            lines.push(
                [
                    b"  - docs/SPECIFICATION.md: the section '".as_slice(),
                    section,
                    "' still reads '…'".as_bytes(),
                ]
                .concat(),
            );
        }
    }
    lines
}

/// Whether step 7 is open: the overview exists, and no line of its *Building blocks* is an entry
/// that names a golden path. As the script reads it, `sed -n '/^## Building blocks/,/^## [^B]/p'`
/// prints each range from a line that starts `## Building blocks` to the next that starts `## `
/// and a byte other than `B`, or to the end; `grep -qiE '^- .*golden path'` matches a printed line
/// that starts `- ` and holds `golden path` in any case. The command substitution between them
/// drops each NUL byte.
fn no_golden_path(overview: Option<&[u8]>) -> bool {
    let Some(text) = overview else {
        return false;
    };
    let mut inside = false;
    for line in sed_lines(text) {
        let printed = if inside {
            if line.starts_with(b"## ") && line.get(3).is_some_and(|&b| b != b'B') {
                inside = false;
            }
            true
        } else if line.starts_with(b"## Building blocks") {
            inside = true;
            true
        } else {
            false
        };
        if printed && names_golden_path(line) {
            return false;
        }
    }
    true
}

/// Whether the line, its NUL bytes dropped, starts with `- ` and holds `golden path` in any case
/// of its ASCII letters.
fn names_golden_path(line: &[u8]) -> bool {
    let line: Vec<u8> = line
        .iter()
        .filter(|&&b| b != 0)
        .map(u8::to_ascii_lowercase)
        .collect();
    line.starts_with(b"- ") && crate::bash::contains(&line[2..], b"golden path")
}

#[cfg(test)]
mod tests {
    use super::*;

    // One mode, `--repo` at most once with its path, and nothing else.
    #[test]
    fn the_arguments_are_one_mode_and_the_repository() {
        let open = |repo| {
            Some(Arguments {
                mode: Mode::Open,
                repo,
            })
        };
        assert_eq!(arguments(&["--open"]), open(None));
        assert_eq!(arguments(&["--repo", "r", "--open"]), open(Some("r")));
        assert_eq!(
            arguments(&["--close", "--repo", "r"]).map(|a| a.mode),
            Some(Mode::Close)
        );
        for args in [
            &[][..],
            &["--open", "--close"],
            &["--close", "--close"],
            &["--open", "--open"],
            &["--close", "--open"],
            &["--root"],
            &["--unknown"],
            &["--open", "--repo"],
            &["--open", "--repo", "a", "--repo", "b"],
            &["--open", "x"],
        ] {
            assert_eq!(arguments(args), None, "{args:?}");
        }
    }

    // The areas are docs and each area of a template-identity rule nuc.toml names, a comment
    // included, docs once.
    #[test]
    fn the_areas_are_docs_and_each_of_a_template_identity_rule() {
        let config = b"rules = [\"docs/template-identity\", \"github/template-identity\"]\n\
                       # \"gitlab/template-identity\" \"x/template-identity-more\" \"A/template-identity\"\n";
        assert_eq!(
            areas(Some(config)),
            [b"docs".to_vec(), b"github".to_vec(), b"gitlab".to_vec()]
        );
        assert_eq!(areas(None), [b"docs".to_vec()]);
    }

    // A line ends in the key of an area, its name of letters and hyphens and its reason of
    // letters alone, and names no setup file.
    #[test]
    fn a_finding_is_listed_by_its_key_as_the_script_s_grep_keeps_it() {
        let areas = [b"docs".to_vec(), b"github".to_vec()];
        let findings = b"a.md:3: docs/links: x [docs/links:broken]\n\
                         b: shell/mode: y [shell/mode:mode]\n\
                         c: github/template-identity: z [github/template-identity:finding]\n\
                         d: docs/x: TEMPLATE-SETUP.md [docs/links:broken]\n\
                         e: [docs/a1:b]\nf: [docs/a:b-c]\ng: [docs/a:b] \nh: [xdocs/a:b]\n\
                         i: [docs/:b]\nj: [docs/a:]\nk: [mydocs/a:b]\nl:[docs/a-b:c]";
        assert_eq!(
            listed(findings, &areas),
            [
                b"  - a.md:3: docs/links: x [docs/links:broken]".to_vec(),
                b"  - c: github/template-identity: z [github/template-identity:finding]".to_vec(),
                b"  - l:[docs/a-b:c]".to_vec(),
            ]
        );
    }

    // Each section still reading '…' once, in the order of its first such line; a line that ends
    // in a word before the sign does not read it.
    #[test]
    fn each_unwritten_section_is_listed_once() {
        let spec = "…\n## Goals\n\n- **G-1** — …\n- **G-2** — …\n## Criteria\n*…\nx…\n\
                    ## Goals\n…\n## Done\ntext\n## Last\n …";
        let listed: Vec<String> = unwritten(Some(spec.as_bytes()))
            .into_iter()
            .map(|line| String::from_utf8(line).expect("UTF-8"))
            .collect();
        assert_eq!(
            listed,
            [
                "  - docs/SPECIFICATION.md: the section '' still reads '…'",
                "  - docs/SPECIFICATION.md: the section 'Goals' still reads '…'",
                "  - docs/SPECIFICATION.md: the section 'Criteria' still reads '…'",
                "  - docs/SPECIFICATION.md: the section 'Last' still reads '…'",
            ]
        );
        assert!(unwritten(None).is_empty());
    }

    // Step 7 is open on the scaffold and closes by an entry under Building blocks that names a
    // golden path, in any case, also in a second such section; not outside it, nor without the
    // overview.
    #[test]
    fn step_7_reads_the_building_blocks_as_the_script_s_sed_and_grep() {
        let scaffold =
            b"## Building blocks\n\n- **<Part>** \xe2\x80\x94 what it does.\n\n## Decisions\n";
        assert!(no_golden_path(Some(scaffold)));
        assert!(!no_golden_path(None));
        for (text, open) in [
            (
                &b"## Building blocks\n- **G** - the Golden Path.\n"[..],
                false,
            ),
            (b"## Building blocks\n- the golden\0 path\n", false),
            (b"## Building blocks\nthe golden path\n", true),
            (b"## Building blocks\n## Decisions\n- golden path\n", true),
            (b"## Building blocks\n## Bits\n- golden path\n", false),
            (b"## Building blocksX\n- golden path\n", false),
            (b"## Decisions\n- golden path\n", true),
            (
                b"## Building blocks\n## D\n- x\n## Building blocks\n- golden path\n",
                false,
            ),
            (b"", true),
        ] {
            assert_eq!(
                no_golden_path(Some(text)),
                open,
                "{}",
                String::from_utf8_lossy(text)
            );
        }
    }

    // The refusal names each script present under the mode's key, and none is no refusal.
    #[test]
    fn the_refusal_names_each_script_under_the_mode_s_key() {
        assert_eq!(refused(Mode::Open, &[]), None);
        let one = refused(Mode::Close, &[SCRIPT]).expect("refused");
        assert!(
            one.contains(&format!("setup script {SCRIPT},"))
                && one.contains("deletes it ")
                && one.ends_with("[setup/close:script]"),
            "{one}"
        );
        let two = refused(Mode::Open, &[SCRIPT, "b.sh"]).expect("refused");
        assert!(
            two.contains(&format!("setup scripts {SCRIPT} and b.sh,"))
                && two.contains("deletes them ")
                && two.ends_with("[setup/open:script]"),
            "{two}"
        );
    }
}
