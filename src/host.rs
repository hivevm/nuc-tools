//! The readings of the template's `scripts/lib/host.sh` that `nuc gate` and the rule
//! `docs/check-lists` share: which scripts of a host's adapter the runner finds by convention, told
//! by a script's name and the header it starts with.

use crate::bash;

/// A script of a host's subdirectory of `scripts/`, as the shell finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    /// Its path from the root, `scripts/host/<host>/<name>.sh`.
    pub path: String,
    /// Whether its header says `# On instruction:`, as `host_on_instruction` reads it.
    pub on_instruction: bool,
}

impl Script {
    /// The name of its file.
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or_default()
    }

    /// Whether the host loop runs it, as `host_scripts` finds it: its name is of a kind the loop
    /// runs, a sensor only where its header does not say it runs on instruction.
    pub fn runs(&self) -> bool {
        named(self.name()) && !(is_sensor(self.name()) && self.on_instruction)
    }
}

/// Whether the name of a file under `scripts/host/<host>/` is one the host loop runs, the header
/// of a sensor aside: `test-*.sh`, `check-*.sh`, or `sensor-*.sh`, as `host_scripts` matches it.
pub fn named(name: &str) -> bool {
    ["test-", "check-", "sensor-"]
        .iter()
        .any(|kind| name.starts_with(kind))
        && name.ends_with(".sh")
}

/// Whether the name is a sensor's, `sensor-*`: the one kind whose header decides whether the
/// host loop runs it.
pub fn is_sensor(name: &str) -> bool {
    name.starts_with("sensor-")
}

/// Whether a path from the root is a script the template's rules hold alike, as `held_script` reads
/// it from v0.13.1 on: `scripts/<name>.sh` or `scripts/host/<host>/<name>.sh`, and nothing in a
/// directory below either, such as `scripts/lib/` or a fixture. A name may hold anything but a
/// `/`, an empty one too, as the glob's `*` matches it.
pub fn held_script(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("scripts/") else {
        return false;
    };
    if !rest.ends_with(".sh") {
        return false;
    }
    if !rest.contains('/') {
        return true;
    }
    rest.strip_prefix("host/")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(_, name)| !name.contains('/'))
}

/// Whether the header of a script, its text, says it runs on instruction, as `host_on_instruction`
/// reads it: from the first line on, while a line starts with `#` in its first column, a line
/// `# On instruction:`. The first other line ends the header, and a last line without its newline
/// is not read. Each NUL byte of a line is dropped first, as `read` drops it.
pub fn on_instruction(text: &[u8]) -> bool {
    for line in bash::read_lines(text) {
        let line: Vec<u8> = line.iter().copied().filter(|&b| b != 0).collect();
        if !line.starts_with(b"#") {
            return false;
        }
        if line.starts_with(b"# On instruction:") {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    // The header ends at its first line that does not start with `#`, and a last line without its
    // newline is not read.
    #[test]
    fn a_header_says_on_instruction_as_host_on_instruction_reads_it() {
        for (text, said) in [
            (&b"#!/bin/sh\n# On instruction: x\n"[..], true),
            (b"#!/bin/sh\n#\n# On instruction:\n", true),
            (b"#!/bin/sh\n\n# On instruction: x\n", false),
            (b"#!/bin/sh\n  # x\n# On instruction: x\n", false),
            (b"#!/bin/sh\n # On instruction: x\n", false),
            (b"#!/bin/sh\n# On instruction: x", false),
            (b"echo\n# On instruction: x\n", false),
            (b"#!/bin/sh\n#\0 On instruction: x\n", true),
            (b"\0#!/bin/sh\n# On instruction: x\n", true),
            (b"", false),
        ] {
            assert_eq!(
                on_instruction(text),
                said,
                "{}",
                String::from_utf8_lossy(text)
            );
        }
    }

    // The kind of a script is told by the name of its file, and a sensor whose header says it
    // runs on instruction is not run.
    #[test]
    fn a_script_runs_by_its_name_and_a_sensor_s_header() {
        for (name, run) in [
            ("test-a.sh", true),
            ("check-b.sh", true),
            ("sensor-c.sh", true),
            ("test-.sh", true),
            ("lib.sh", false),
            ("check-b.txt", false),
            ("checks.sh", false),
        ] {
            assert_eq!(named(name), run, "{name}");
        }
        let script = |name: &str, on_instruction| Script {
            path: format!("scripts/host/h/{name}"),
            on_instruction,
        };
        assert!(script("sensor-c.sh", false).runs());
        assert!(!script("sensor-c.sh", true).runs());
        assert!(script("check-b.sh", true).runs());
        assert!(!script("lib.sh", true).runs());
    }

    // A script directly under scripts/ or a host's subdirectory is held, and one in a directory
    // below either is not.
    #[test]
    fn a_script_is_held_as_held_script_reads_it() {
        for (path, held) in [
            ("scripts/a.sh", true),
            ("scripts/.sh", true),
            ("scripts/host/h/a.sh", true),
            ("scripts/host/h/.sh", true),
            ("scripts/host/h/fixtures/a.sh", false),
            ("scripts/lib/a.sh", false),
            ("scripts/host/a.sh", false),
            ("scripts/host/h/x.sh/a.sh", false),
            ("scripts/host/h/a.txt", false),
            ("scripts/a.txt", false),
            ("other/scripts/a.sh", false),
            ("scripts/host//a.sh", true),
        ] {
            assert_eq!(held_script(path), held, "{path}");
        }
    }
}
