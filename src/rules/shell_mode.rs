//! The rule `shell/mode` of the template's `scripts/check-shell.sh`: a tracked script
//! `scripts/*.sh`, from template release v0.13.1 on `scripts/host/<host>/*.sh` too, or a skill's
//! `.agents/skills/<name>/*.sh`, has the mode 100755 in git's index (NUC-checks-are-bash §9). It
//! is the one rule of `check-shell.sh` that `nuc` ports; the others run the project's scripts
//! (ARCH-rules-git-gate-runs-bash).

use super::{EARLIEST, HOST_ADAPTERS, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;

pub const RULE_ID: &str = "shell/mode";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["exec"],
    explain: "A tracked script scripts/*.sh, or a skill's .agents/skills/<name>/*.sh, has the mode \
              100755 in git's index: each is run, and a file without the executable bit refuses a \
              direct call. The mode is read from the index, so the rule holds on a file system \
              that keeps none. A file deeper below scripts/ or a skill's directory, a symbolic \
              link, a file git does not track, and a file in conflict are not held. From template \
              release v0.13.1 on, a script of a host's subdirectory, scripts/host/<host>/*.sh, is \
              held as one of scripts/, and a file below it, such as a fixture, is not.",
    reads: &[Input::IndexModes, Input::Release],
    since: EARLIEST,
    check,
};

/// One entry of `git ls-files -s` for the pathspecs the bash names: the path, its mode, and its
/// stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    pub path: String,
    pub mode: String,
    pub stage: String,
}

/// Whether the bash holds the path: a file directly in `scripts/`, with `host` one directly in a
/// host's subdirectory as `held_script` holds it, or one directly in the directory of a skill under
/// `.agents/skills/`, as its `${rel#…}` cut it.
fn held(path: &str, host: bool) -> bool {
    if let Some(rest) = path.strip_prefix("scripts/") {
        return if host {
            crate::host::held_script(path)
        } else {
            !rest.contains('/')
        };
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

fn check(inputs: &Inputs) -> Outcome {
    let host = inputs.carries_at_least(HOST_ADAPTERS);
    let mut findings = Vec::new();
    for entry in &inputs.index_modes {
        if entry.stage != "0"
            || !held(&entry.path, host)
            || entry.mode == "100755"
            || entry.mode == "120000"
        {
            continue;
        }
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
                "is tracked with mode {}, not 100755 (NUC-checks-are-bash §9), so a direct call is \
                 refused — a script is run, and git keeps its executable bit: git update-index \
                 --chmod=+x -- {quoted}",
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
        released(entries, None)
    }

    fn released(entries: Vec<IndexEntry>, release: Option<crate::config::Version>) -> Vec<String> {
        let inputs = Inputs {
            index_modes: entries,
            release,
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

    // From v0.13.1 on a script of a host's subdirectory is held, and a fixture below it is not;
    // before, neither is.
    #[test]
    fn from_v0_13_1_a_host_s_script_is_held_and_its_fixture_is_not() {
        use crate::config::Version;
        let entries = || {
            vec![
                entry("scripts/host/github/check-x.sh", "100644", "0"),
                entry("scripts/host/github/fixtures/case.sh", "100644", "0"),
                entry("scripts/host/check-y.sh", "100644", "0"),
                entry("scripts/a.sh", "100644", "0"),
            ]
        };
        for release in [Some(Version(0, 13, 1)), None] {
            assert_eq!(
                released(entries(), release),
                ["scripts/host/github/check-x.sh", "scripts/a.sh"],
                "{release:?}"
            );
        }
        assert_eq!(
            released(entries(), Some(Version(0, 13, 0))),
            ["scripts/a.sh"]
        );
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
