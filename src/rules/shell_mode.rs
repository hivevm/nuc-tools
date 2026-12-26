//! The rule `shell/mode` of the template's `scripts/check-shell.sh`: a tracked script
//! `scripts/*.sh`, `scripts/host/<host>/*.sh`, or a skill's
//! `.agents/skills/<name>/*.sh`, has the mode 100755 in git's index (NUC-checks-are-bash §9), and
//! so has a script of the adapter, `.github/scripts/*.sh` (API-shell-mode-holds-adapter-scripts).
//! A finding cites the clause of the ADR on the checks the record has in force, or of its successor
//! by the map of template release v0.16.0.
//! It is the one rule of `check-shell.sh` that `nuc` ports; the others run the project's scripts
//! (ARCH-rules-git-gate-runs-bash).

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;

pub const RULE_ID: &str = "shell/mode";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["exec"],
    // The successor is spelt in two parts: this repository's record lacks it, and
    // `docs/adr-refs` reads a whole identifier as a citation of the record.
    explain: concat!(
        "A tracked script of the GitHub adapter, .github/scripts/*.sh, a skill's \
         .agents/skills/<name>/*.sh, or a project's own script has the mode 100755 in git's \
         index: each is run, and a file without the executable bit refuses a direct call. A \
         project's own script is one scripts/*.sh. The mode is read from the index, so the rule \
         holds on a file system that keeps none. A file deeper below scripts/, a skill's \
         directory, or .github/scripts/, a symbolic link, a file git does not track, and a file \
         in conflict are not held. A script of a host's subdirectory, scripts/host/<host>/*.sh, \
         is held as one of scripts/, and a file below it, such as a fixture, is not. A finding \
         cites NUC-",
        "checks-run-by-nuc §6 where the tree's docs/adr/NUC-checks-are-bash.md reads superseded \
         by it, or is absent while that successor's file is in docs/adr/, and \
         NUC-checks-are-bash §9 otherwise."
    ),
    reads: &[Input::IndexModes],
    since: EARLIEST,
    check,
};

/// The directory of the GitHub adapter's scripts, from template release v0.15.0 on.
pub const ADAPTER_SCRIPTS: &str = ".github/scripts/";

/// One entry of `git ls-files -s` for the pathspecs the bash names: the path, its mode, and its
/// stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    pub path: String,
    pub mode: String,
    pub stage: String,
}

/// Whether the rule holds the path: a file directly in `scripts/` or in a host's subdirectory, as
/// `held_script` holds it, one directly in the directory of a skill under `.agents/skills/`, as
/// the bash's `${rel#…}` cut it, or a script directly in the adapter's `.github/scripts/`
/// (API-shell-mode-holds-adapter-scripts §2).
fn held(path: &str) -> bool {
    if path.starts_with("scripts/") {
        return crate::host::held_script(path);
    }
    if let Some(name) = path.strip_prefix(ADAPTER_SCRIPTS) {
        return name.ends_with(".sh") && !name.contains('/');
    }
    path.strip_prefix(".agents/skills/")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(_, file)| !file.contains('/'))
}

/// The path as the bash's `printf %q` quotes it, where it takes no quoting: letters, digits, and
/// `%+-./:=@_`; none for any other path, whose quoting this rule does not decide, among them one
/// read with U+FFFD for bytes that are no UTF-8.
fn quoted(path: &str) -> Option<&str> {
    path.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"%+-./:=@_".contains(&b))
        .then_some(path)
}

/// Whether the rule fails the entry: a path it holds, at stage 0, neither of the mode 100755 nor a
/// symbolic link.
pub fn fails(entry: &IndexEntry) -> bool {
    entry.stage == "0" && held(&entry.path) && entry.mode != "100755" && entry.mode != "120000"
}

fn check(inputs: &Inputs) -> Outcome {
    let mut findings = Vec::new();
    // Clause 9 of the ADR on the checks, or the clause of its successor it moved to.
    let cited = inputs.checks_adr.cite(9).expect("clause 9 has a successor");
    for entry in inputs.index_modes.iter().filter(|entry| fails(entry)) {
        let Some(quoted) = quoted(&entry.path) else {
            return Outcome {
                refusal: Some(format!(
                    "{}: a script's path that printf %q quotes, which shell/mode does not spell as \
                     the bash does — not decided",
                    entry.path
                )),
                ..Outcome::default()
            };
        };
        findings.push(Finding {
            rule: RULE_ID,
            reason: "exec",
            file: entry.path.clone(),
            line: None,
            message: format!(
                "is tracked with mode {}, not 100755 ({cited}), so a direct call is refused — a \
                 script is run, and git keeps its executable bit: git update-index --chmod=+x -- \
                 {quoted}",
                entry.mode
            ),
        });
    }
    findings.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str, mode: &str, stage: &str) -> IndexEntry {
        IndexEntry {
            path: path.to_owned(),
            mode: mode.to_owned(),
            stage: stage.to_owned(),
        }
    }

    fn files(entries: Vec<IndexEntry>) -> Vec<String> {
        let inputs = Inputs {
            index_modes: entries,
            ..Inputs::default()
        };
        check(&inputs)
            .findings
            .into_iter()
            .map(|f| f.file)
            .collect()
    }

    #[test]
    fn a_script_without_the_executable_bit_fails_as_the_bash_reads_the_index() {
        let entries = vec![
            entry("scripts/a.sh", "100644", "0"),
            entry("scripts/b.sh", "100755", "0"),
            entry("scripts/link.sh", "120000", "0"),
            entry("scripts/lib/c.sh", "100644", "0"),
            entry("scripts/fixtures/d.sh", "100644", "0"),
            entry("scripts/e.sh", "100644", "2"),
            entry(".agents/skills/s/f.sh", "100644", "0"),
            entry(".agents/skills/s/deep/g.sh", "100644", "0"),
        ];
        assert_eq!(files(entries), ["scripts/a.sh", ".agents/skills/s/f.sh"]);
    }

    /// A script of a host's subdirectory is held, and a fixture below it is not.
    #[test]
    fn a_host_s_script_is_held_and_its_fixture_is_not() {
        let entries = vec![
            entry("scripts/host/github/check-x.sh", "100644", "0"),
            entry("scripts/host/github/fixtures/case.sh", "100644", "0"),
            entry("scripts/host/check-y.sh", "100644", "0"),
            entry("scripts/a.sh", "100644", "0"),
        ];
        assert_eq!(
            files(entries),
            ["scripts/host/github/check-x.sh", "scripts/a.sh"]
        );
    }

    /// A script of the adapter, `.github/scripts/*.sh`, is held as the others are, and a file
    /// deeper below is not; the paths held before are decided as before.
    /// Verifies: API-shell-mode-holds-adapter-scripts
    #[test]
    fn an_adapter_s_script_is_held_and_one_deeper_is_not() {
        let entries = vec![
            entry(".github/scripts/x.sh", "100644", "0"),
            entry(".github/scripts/y.sh", "100755", "0"),
            entry(".github/scripts/lib/x.sh", "100644", "0"),
            entry(".github/x.sh", "100644", "0"),
            entry(".github/scripts/x.txt", "100644", "0"),
            entry("scripts/a.sh", "100644", "0"),
            entry("scripts/host/h/b.sh", "100644", "0"),
            entry(".agents/skills/s/c.sh", "100644", "0"),
        ];
        assert_eq!(
            files(entries),
            [
                ".github/scripts/x.sh",
                "scripts/a.sh",
                "scripts/host/h/b.sh",
                ".agents/skills/s/c.sh"
            ]
        );
        let inputs = Inputs {
            index_modes: vec![entry(".github/scripts/x.sh", "100644", "0")],
            ..Inputs::default()
        };
        assert!(
            check(&inputs).findings[0]
                .message
                .ends_with("git update-index --chmod=+x -- .github/scripts/x.sh")
        );
    }

    /// Where the successor of the ADR on the checks stands in its place, superseded or absent, a
    /// finding cites its §6, to which clause 9 moved; where the old ADR is in force, or neither
    /// file is there, its §9 as before.
    #[test]
    fn the_message_cites_the_clause_of_the_adr_on_the_checks_in_force() {
        use crate::rules::traceability_sensor_tests::{CHECKS_ADR, ChecksAdr, SUCCESSOR_ADR};
        let record = |status: Option<String>, successor_adr: bool| ChecksAdr {
            checks_adr: status.map(|s| format!("# {CHECKS_ADR}: T\n\n{s}").into_bytes()),
            successor_adr,
        };
        let superseded =
            format!("- **Status:** ⚪ superseded by [{SUCCESSOR_ADR}]({SUCCESSOR_ADR}.md)\n");
        let accepted = "- **Status:** 🟢 accepted\n".to_owned();
        for (checks_adr, cited) in [
            (
                record(Some(superseded), true),
                format!("({SUCCESSOR_ADR} §6)"),
            ),
            (record(None, true), format!("({SUCCESSOR_ADR} §6)")),
            (record(Some(accepted), true), format!("({CHECKS_ADR} §9)")),
            (record(None, false), format!("({CHECKS_ADR} §9)")),
        ] {
            let inputs = Inputs {
                index_modes: vec![entry("scripts/a.sh", "100644", "0")],
                checks_adr,
                ..Inputs::default()
            };
            let message = &check(&inputs).findings[0].message;
            assert!(message.contains(&cited), "{message}");
        }
    }

    #[test]
    fn the_message_names_the_mode_and_the_command_that_fixes_it() {
        let inputs = Inputs {
            index_modes: vec![entry("scripts/a.sh", "100644", "0")],
            ..Inputs::default()
        };
        assert_eq!(
            check(&inputs).findings[0].message,
            "is tracked with mode 100644, not 100755 (NUC-checks-are-bash §9), so a direct call \
             is refused — a script is run, and git keeps its executable bit: git update-index \
             --chmod=+x -- scripts/a.sh"
        );
        for odd in ["scripts/a b.sh", "scripts/a,b.sh", "scripts/a\u{fffd}.sh"] {
            let inputs = Inputs {
                index_modes: vec![entry(odd, "100644", "0")],
                ..Inputs::default()
            };
            assert!(check(&inputs).refusal.is_some(), "{odd}");
        }
    }
}
