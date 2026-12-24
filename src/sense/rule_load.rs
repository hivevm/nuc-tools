//! `nuc sense rule-load`: the words of rule text a session reads before it works, as the
//! template's `scripts/sensor-rule-load.sh` reports them: `AGENTS.md` and what the
//! binding ADRs sensor prints with `--sections` for a path no ADR names, then the words of each
//! skill's `SKILL.md`. A word is what `wc -w` counts ([`bash::wc_words`]). The core takes the
//! report of the binding ADRs sensor as a value, which the shell computes with `nuc`'s own port of
//! that sensor; it runs no script of the tree (API-sensors-ported-to-the-list).

use super::{Refusal, Sensor};
use crate::bash;
use crate::placement::Placed;

/// The sensor, which reports from the earliest release `nuc` decides on.
pub const SENSOR: Sensor = Sensor {
    name: "rule-load",
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[
        BINDING,
        BLOB,
        "file",
        "name",
        super::ENVIRONMENT,
        super::RELEASE,
    ],
};

/// The reason of a run where `nuc`'s port of the binding ADRs sensor refuses the tree: the
/// template's binding ADRs sensor fails on no git repository, so the bash reports a figure there
/// that `nuc` cannot tell.
pub const BINDING: &str = "binding";

/// The reason of a run where the tree's binding ADRs sensor, or a library it sources, is not the
/// template's file, by its blob, of the latest release `nuc` knows at or before the one the tree
/// carries (API-sensors-ported-to-the-list).
pub const BLOB: &str = "blob";

/// The script of the tree the bash runs for the start, whose blob `nuc` compares.
pub const BINDING_SCRIPT: &str = "scripts/sensor-binding-adrs.sh";

/// Whether the tree names a release whose list `nuc` carries, v0.15.0 or later: there no blob is
/// compared, and the sensor reports with `nuc`'s port of the binding ADRs sensor, whether or not
/// the tree has [`BINDING_SCRIPT`] (API-sensors-ported-to-the-list). A tree of `unreleased` is
/// compared as before, as the rules read it (API-rules-read-list-without-scripts).
pub fn compares_no_blob(placed: &Placed) -> bool {
    matches!(placed, Placed::At(release) | Placed::Before(release)
        if *release >= crate::rules::WITHOUT_SCRIPTS)
}

/// The path the bash names to the binding ADRs sensor, which no ADR names.
pub const NO_SUCH_PATH: &str = ".rule-load-no-such-path";

/// The arguments the bash gives the binding ADRs sensor, after its root.
pub const BINDING_ARGS: [&str; 3] = ["--sections", "--path", NO_SUCH_PATH];

/// The refusal of the sensor where the port of the binding ADRs sensor refuses the tree, its
/// message carrying the port's refusal, its key included.
pub fn binding_refused(port: &Refusal) -> Refusal {
    Refusal {
        sensor: SENSOR.name,
        reason: BINDING,
        message: format!(
            "the binding ADRs sensor, which the start counts, is not decided by nuc's port, where \
             the bash reports a figure: {port}"
        ),
    }
}

/// The refusal of the sensor where the tree's binding ADRs sensor or a library of it is not the
/// template's by its blob, or where `nuc` cannot tell, for why.
pub fn blob_refused(why: &str) -> Refusal {
    Refusal {
        sensor: SENSOR.name,
        reason: BLOB,
        message: format!(
            "{why}: nuc reports as the template's {BINDING_SCRIPT} alone, and runs no script of \
             the tree"
        ),
    }
}

/// A skill as the bash's glob `.agents/skills/*/SKILL.md` finds it: the name of its directory and
/// the text of its `SKILL.md`.
pub struct Skill {
    pub name: Vec<u8>,
    pub text: Vec<u8>,
}

/// The report: `agents`, the text of `AGENTS.md`, none where it is no file; `binding`, the binding
/// ADRs sensor's report, whose NUL bytes the bash's command substitution drops; and the skills,
/// largest first, as `sort -rn` orders their lines, a tie by the name's bytes from the last. A
/// skill's name that holds a byte awk splits a field at, a blank or a line break, is not decided:
/// the bash's awk prints only a part of it.
pub fn report(agents: Option<&[u8]>, binding: &[u8], skills: &[Skill]) -> Result<Vec<u8>, Refusal> {
    let agents = agents.map_or(0, bash::wc_words);
    let kept: Vec<u8> = binding.iter().copied().filter(|&b| b != 0).collect();
    let prose = bash::wc_words(&kept);
    let mut out = format!(
        "Rule load sensor: a session starts from {} words: AGENTS.md {agents}, the binding ADRs \
         sensor {prose}.\n",
        agents + prose
    )
    .into_bytes();
    if let Some(odd) = skills
        .iter()
        .find(|skill| skill.name.iter().any(|b| matches!(b, b' ' | b'\t' | b'\n')))
    {
        return Err(Refusal {
            sensor: SENSOR.name,
            reason: "name",
            message: format!(
                ".agents/skills/{}: a skill whose name holds a blank or a line break, of which \
                 the bash's awk prints a part",
                String::from_utf8_lossy(&odd.name)
            ),
        });
    }
    if skills.is_empty() {
        return Ok(out);
    }
    let mut counted: Vec<(u64, &[u8])> = skills
        .iter()
        .map(|skill| (bash::wc_words(&skill.text), skill.name.as_slice()))
        .collect();
    counted.sort_by(|a, b| b.cmp(a));
    out.extend(b"  - a skill adds: ");
    for (n, (words, name)) in counted.iter().enumerate() {
        if n > 0 {
            out.extend(b", ");
        }
        out.extend(*name);
        out.extend(format!(" {words}").as_bytes());
    }
    out.push(b'\n');
    Ok(out)
}

#[cfg(test)]
mod tests;
