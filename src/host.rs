//! The readings of the template's `scripts/lib/host.sh` that `nuc gate` and the rules share: the
//! directory of the hosts' adapters, the host and the name of a script in it, the kind of a script
//! by the name of its file, and which scripts of a host's adapter the runner finds by convention,
//! told by a script's name and the header it starts with.

use crate::bash;

/// The directory of the hosts' adapters, from the root: each host's subdirectory of `scripts/`
/// lies in it.
pub const DIR: &str = "scripts/host";

/// The path from the root of the subdirectory of `host`, `scripts/host/<host>`.
pub fn dir(host: &str) -> String {
    format!("{DIR}/{host}")
}

/// What follows `scripts/host/` in a path from the root, where the path starts with it.
pub fn below(path: &str) -> Option<&str> {
    path.strip_prefix(DIR)?.strip_prefix('/')
}

/// The host and the name of a script the host loop runs, as the loop labels it: the part of
/// `${script#scripts/host/}` before its first `/`, and `${script##*/}`.
pub fn host_and_name(script: &str) -> (&str, &str) {
    let rest = below(script).unwrap_or(script);
    (rest.split('/').next().unwrap_or(rest), file_name(script))
}

/// The name of the file of a path, past its last `/`, as `${script##*/}` takes it.
pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether the name of the file of `path` is `<kind>*.sh`, wherever the file lies.
fn of_kind(path: &str, kind: &str) -> bool {
    let name = file_name(path);
    name.starts_with(kind) && name.ends_with(".sh")
}

/// A script of a host's subdirectory of `scripts/`, as the shell finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    /// Its path from the root, `scripts/host/<host>/<name>.sh`.
    pub path: String,
    /// Whether its header says `# On instruction:`, as `host_on_instruction` reads it.
    pub on_instruction: bool,
}

impl Script {
    /// Whether the host loop runs it, as `host_scripts` finds it: its name is of a kind the loop
    /// runs, a sensor only where its header does not say it runs on instruction.
    pub fn runs(&self) -> bool {
        named(&self.path) && !(is_sensor(&self.path) && self.on_instruction)
    }
}

/// Whether the name of the file of `path` is one the host loop runs, the header of a sensor aside:
/// `test-*.sh`, `check-*.sh`, or `sensor-*.sh`, as `host_scripts` matches it.
pub fn named(path: &str) -> bool {
    ["test-", "check-", "sensor-"]
        .iter()
        .any(|kind| of_kind(path, kind))
}

/// Whether the file of `path` is a self-test, `test-*.sh`, as the runner's `${script##*/}`
/// matches it, wherever the file lies (API-gate-reads-closed-runner-forms §6): the one kind of
/// script changed mode may skip.
pub fn is_self_test(path: &str) -> bool {
    of_kind(path, "test-")
}

/// Whether the file of `path` is a check, `check-*.sh`.
pub fn is_check(path: &str) -> bool {
    of_kind(path, "check-")
}

/// Whether the file of `path` is a sensor, `sensor-*.sh`: the one kind whose header decides
/// whether the host loop runs it.
pub fn is_sensor(path: &str) -> bool {
    of_kind(path, "sensor-")
}

/// The self-test of a script: `test-` before its name, in the same directory.
pub fn self_test(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((dir, name)) => format!("{dir}/test-{name}"),
        None => format!("test-{path}"),
    }
}

/// The script a self-test `<dir>/test-<name>.sh` tests, `<dir>/<name>.sh` in the same directory
/// (API-gate-reads-closed-runner-forms §6).
pub fn tested(path: &str) -> Option<String> {
    is_self_test(path).then_some(())?;
    let name = file_name(path);
    let dir = &path[..path.len() - name.len()];
    Some(format!("{dir}{}", name.strip_prefix("test-")?))
}

/// Whether a path from the root is a script the template's rules hold alike, as `held_script` reads
/// it from v0.13.1 on: `scripts/<name>.sh` or `scripts/host/<host>/<name>.sh`, and nothing in a
/// directory below either, such as `scripts/lib/` or a fixture. A name may hold anything but a
/// `/`, an empty one too, as the glob's `*` matches it.
pub fn held_script(path: &str) -> bool {
    if !path.ends_with(".sh") {
        return false;
    }
    if path
        .strip_prefix("scripts/")
        .is_some_and(|rest| !rest.contains('/'))
    {
        return true;
    }
    below(path)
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

    // A path's host and name are read as the host loop's expansions read them, below the
    // directory of the adapters alone.
    #[test]
    fn a_path_s_host_and_name_are_read_below_the_adapters_directory() {
        assert_eq!(dir("h"), "scripts/host/h");
        for (path, rest) in [
            ("scripts/host/h/a.sh", Some("h/a.sh")),
            ("scripts/host/", Some("")),
            ("scripts/host", None),
            ("scripts/hostx/a.sh", None),
            ("x/scripts/host/h/a.sh", None),
        ] {
            assert_eq!(below(path), rest, "{path}");
        }
        for (script, read) in [
            ("scripts/host/h/check-a.sh", ("h", "check-a.sh")),
            ("scripts/host/h/x/test-b.sh", ("h", "test-b.sh")),
            ("scripts/check-c.sh", ("scripts", "check-c.sh")),
            ("check-d.sh", ("check-d.sh", "check-d.sh")),
        ] {
            assert_eq!(host_and_name(script), read, "{script}");
        }
    }

    // The kind of a script is told by the name of its file, wherever it lies, and a self-test
    // tests the script of its name beside it.
    #[test]
    fn a_script_s_kind_is_told_by_the_name_of_its_file() {
        for (path, test, check, sensor) in [
            ("scripts/host/h/test-a.sh", true, false, false),
            ("scripts/check-b.sh", false, true, false),
            ("sensor-c.sh", false, false, true),
            ("scripts/test/check-d.sh", false, true, false),
            ("scripts/sensor-x/a.sh", false, false, false),
            ("scripts/test-e.txt", false, false, false),
            ("scripts/sensor-x.txt", false, false, false),
            ("scripts/test/check-x.sh", false, true, false),
        ] {
            assert_eq!(is_self_test(path), test, "{path}");
            assert_eq!(is_check(path), check, "{path}");
            assert_eq!(is_sensor(path), sensor, "{path}");
        }
        assert_eq!(
            tested("scripts/host/h/test-check-a.sh").as_deref(),
            Some("scripts/host/h/check-a.sh")
        );
        assert_eq!(tested("test-.sh").as_deref(), Some(".sh"));
        assert_eq!(
            tested("scripts/test-check-docs.sh").as_deref(),
            Some("scripts/check-docs.sh")
        );
        assert_eq!(self_test("scripts/check-a.sh"), "scripts/test-check-a.sh");
        assert_eq!(self_test("check-a.sh"), "test-check-a.sh");
        assert_eq!(tested("scripts/check-a.sh"), None);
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
