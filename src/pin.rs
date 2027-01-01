//! The blob list of the git hooks, `.githooks/nuc.blobs`, as the template reads it
//! (NUC-hooks-and-index-run-nuc §2): `pinned_files` of its `scripts/lib/pin.sh`, which every check
//! that skips the pinned files calls, and the reading of `scripts/check-hooks.sh`, which the rules
//! `hooks/pin` and `hooks/toml` share here, beside them, so that no rule module calls another.

use std::collections::BTreeMap;

/// The path of the blob list, from the root of the repository.
pub const LIST: &str = ".githooks/nuc.blobs";

/// The hooks a blob list may pin, as the template's `scripts/lib/pin.sh` names them.
pub const PINNED_HOOKS: [&str; 5] = [
    "merge-adr-index",
    "pre-commit",
    "pre-merge-commit",
    "pre-push",
    "reference-transaction",
];

/// The `hook/` rules from release v0.11.0 to v0.19.0 of nuc-tools, which kept them unchanged, and
/// which a pin of each of those releases lists, each once. A row once released never changes, so a
/// later release that changes the rules names a list of its own, as [`SHIMS_0_11`] is for the blobs
/// (API-blob-lists-pinned-at-floor §10).
pub const HOOK_RULES_0_11: [&str; 11] = [
    "hook/commit-docs",
    "hook/commit-on-main",
    "hook/concluded-merge-on-feat",
    "hook/main-moves",
    "hook/merge-checks",
    "hook/merge-docs",
    "hook/merge-on-feat",
    "hook/merge-on-main",
    "hook/push-checks",
    "hook/push-fixups",
    "hook/push-to-main",
];

/// A release of nuc-tools as `hooks/pin` holds a pin of it: the blob of each hook in its
/// `shims/`, by the hook's name in the order of [`PINNED_HOOKS`], and its `hook/` rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shims {
    /// The release, without its `v`.
    pub release: &'static str,
    pub blobs: [&'static str; 5],
    pub rules: &'static [&'static str],
}

impl Shims {
    /// The blob of the hook in this release's `shims/`; none for a name of no hook.
    pub fn blob(&self, hook: &str) -> Option<&'static str> {
        PINNED_HOOKS
            .iter()
            .position(|name| *name == hook)
            .map(|at| self.blobs[at])
    }
}

/// The blobs of `shims/` from v0.11.0 to v0.14.0, which kept them unchanged.
const SHIMS_0_11: [&str; 5] = [
    "1b176c1de6f1339b876085bcb1b632d06506cf04",
    "4f9beae1db2e40151879e8778f04ea4ad2509622",
    "01b4e8cf79f54e30d708cf2556f17e8b3bfacc3b",
    "dbb36e676cf78bccb12eb5e94ecb67aa6d516c09",
    "4555ddccb7b113b3ad6afbf5f33fb4db463c00d7",
];

/// Each release of nuc-tools from v0.11.0 on, the earliest whose hooks a template release pins;
/// the hooks of template release v0.19.0, the earliest `nuc` decides, come from v0.16.2
/// (API-blob-lists-pinned-at-floor §10). A release adds its row in the change that releases it,
/// and a row once released never changes; a test holds the row of the release being built to the
/// files under `shims/` and to the `hook/` rules of the code.
pub const SHIMS: &[Shims] = &[
    Shims {
        release: "0.11.0",
        blobs: SHIMS_0_11,
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.12.0",
        blobs: SHIMS_0_11,
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.13.0",
        blobs: SHIMS_0_11,
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.14.0",
        blobs: SHIMS_0_11,
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.15.0",
        blobs: [
            "6fbcbd5c67bac0514f449fc4df32322f18dfe890",
            "552538025282603a8adbc21534708146ba82154e",
            "46a09109290ddfbd9f911df9f32e7ebf631eaebd",
            "d7f3fc08ee3bd6b1db17dc4e40ea0ff5cc893999",
            "50235709125deeb80d2352c2cd714392931d05c6",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.0",
        blobs: [
            "b11eca3f764d7f2b21c23ebf9644b98187a1a492",
            "2cbe44f5aff53e1c2fa8835bd3d3cf86556ef3e6",
            "31ac1382a37a3b2d656682fe25909e998e7a43ea",
            "4fbc9bcc8ad00561391dab7bae309e430998da6f",
            "eb0d113a371a06049289457966082c7ce39bfa08",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.1",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.2",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.3",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.4",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.5",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.6",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.7",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.8",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.9",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.10",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.11",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.12",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.13",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.14",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.16.15",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
    Shims {
        release: "0.19.0",
        blobs: [
            "8753049952d75e5bee3683dbedc485ea5b0db084",
            "855cb761f543ef561a759be723f19d895a32f216",
            "b91bcd0a6c42d145dcdfa856f923a52308a4976a",
            "7ae3a3fdfba82c00dc59b134f22f11d479c9e28e",
            "785079dd1941182d57ce1a1c3a693b7fa8921ba5",
        ],
        rules: &HOOK_RULES_0_11,
    },
];

/// The row of the release, as a pin's `release` line names it without its `v`; none for a release
/// the table lacks.
pub fn shims(release: &str) -> Option<&'static Shims> {
    SHIMS.iter().find(|row| row.release == release)
}

/// What the shell reads of the hooks for the rules: the bytes of the blob list where it is a
/// file, as `-f` finds it; and, for each hook of the five that is a file under `.githooks/`, by
/// its name, the blob git would store for it, or none where git cannot hash it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hooks {
    pub list: Option<Vec<u8>>,
    pub blobs: BTreeMap<String, Option<String>>,
}

/// The path of each file the blob list pins, as pinned_files of the template's
/// `scripts/lib/pin.sh` reads the bytes of `.githooks/nuc.blobs`: each line, the last one without
/// a newline included, split as `read -r blob hook rest` splits it, names `.githooks/<hook>` where
/// the blob is a git object name of SHA-1 or SHA-256 in lower-case hex, the hook, without one
/// trailing carriage return, is one of the five, and nothing follows; any other line names none.
pub fn pinned_files(list: &[u8]) -> std::collections::BTreeSet<String> {
    crate::bash::awk_lines(list)
        .into_iter()
        .filter_map(|line| {
            let (blob, hook, rest) = crate::bash::read_fields(line);
            let hook = hook.strip_suffix(b"\r").unwrap_or(&hook);
            pinned_blob(&blob)
                .then_some(())
                .filter(|()| rest.is_empty())
                .and_then(|()| pinned_hook(hook))
                .map(|name| format!(".githooks/{name}"))
        })
        .collect()
}

/// Whether the word is the blob of a line `<blob> <hook>`, as pin.sh's `PINNED_BLOB_RE` matches
/// it: a git object name of SHA-1 or SHA-256, in lower-case hex.
fn pinned_blob(word: &[u8]) -> bool {
    matches!(word.len(), 40 | 64) && word.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The hook of the five the word names, as pin.sh's `pinned_hook` finds it.
fn pinned_hook(word: &[u8]) -> Option<&'static str> {
    PINNED_HOOKS
        .iter()
        .copied()
        .find(|name| name.as_bytes() == word)
}

/// A line of the blob list that `scripts/check-hooks.sh` fails on as it reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    /// A line `<blob> <name>` whose name is none of the five hooks.
    Foreign(String),
    /// Any other line that is no entry, as the line reads after its carriage return.
    Entry(String),
}

/// The blob list as `scripts/check-hooks.sh` reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct List {
    /// The release of the last line `release v<X.Y.Z>`, without its `v`.
    pub release: Option<String>,
    /// The rule ID of each line `rule hook/<name>`, in order, twice where it stands twice.
    pub rules: Vec<String>,
    /// The blob of each hook a line `<blob> <hook>` pins, the last line of a hook winning.
    pub listed: BTreeMap<&'static str, String>,
    /// The lines that are no entry, in order.
    pub wrong: Vec<Wrong>,
}

/// The blob list in `bytes` as the loop of `scripts/check-hooks.sh` reads it: each line, the last
/// one without a newline included, without its NUL bytes as `read` drops them and without one
/// trailing carriage return; an empty line and one that opens with `#` are no entry. The rest
/// split as `read -r first second rest` splits it is, in this order of tests: a release where the
/// first word is `release`, the second `v` and three dot-separated runs of digits, and no rest; a
/// rule where the first is `rule`, the second opens with `hook/`, and no rest; a pin where the
/// first is a blob, the second one of the five hooks, and no rest; a foreign pin where the first
/// is a blob, the second is not empty, and no rest; and otherwise no entry.
pub fn read_list(bytes: &[u8]) -> List {
    let mut list = List::default();
    for line in crate::bash::awk_lines(bytes) {
        let line: Vec<u8> = line.iter().copied().filter(|&b| b != 0).collect();
        let line = line.strip_suffix(b"\r").unwrap_or(&line);
        if line.is_empty() || line.starts_with(b"#") {
            continue;
        }
        let (first, second, rest) = crate::bash::read_fields(line);
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        if first == b"release" && release_word(&second) && rest.is_empty() {
            list.release = Some(text(&second[1..]));
        } else if first == b"rule" && second.starts_with(b"hook/") && rest.is_empty() {
            list.rules.push(text(&second));
        } else if let Some(hook) = (pinned_blob(&first) && rest.is_empty())
            .then(|| pinned_hook(&second))
            .flatten()
        {
            list.listed.insert(hook, text(&first));
        } else if pinned_blob(&first) && !second.is_empty() && rest.is_empty() {
            list.wrong.push(Wrong::Foreign(text(&second)));
        } else {
            list.wrong.push(Wrong::Entry(text(line)));
        }
    }
    list
}

/// Whether the word matches `^v[0-9]+\.[0-9]+\.[0-9]+$`.
fn release_word(word: &[u8]) -> bool {
    let Some(version) = word.strip_prefix(b"v") else {
        return false;
    };
    let parts: Vec<&[u8]> = version.split(|&b| b == b'.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.iter().all(u8::is_ascii_digit))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table starts at v0.11.0, the earliest release whose hooks a template release pins, and
    /// holds v0.16.2, the release of the hooks of template release v0.19.0, the earliest `nuc`
    /// decides.
    /// Verifies: API-blob-lists-pinned-at-floor §10
    #[test]
    fn the_table_starts_at_v0_11_0_and_holds_the_hooks_of_the_floor() {
        assert_eq!(SHIMS.first().map(|row| row.release), Some("0.11.0"));
        assert!(shims("0.16.2").is_some());
    }

    #[test]
    fn the_blob_list_pins_a_hook_of_the_five_by_a_blob_and_nothing_else() {
        let sha1 = "0".repeat(40);
        let sha256 = "a".repeat(64);
        let list = format!(
            "# The pin\nrelease v0.2.2\n{sha1} pre-push\n {sha256}\tpre-commit\r\n\
             {sha1} own\n{sha1} pre-merge-commit extra\n{} merge-adr-index\n\
             {} reference-transaction\nrule hook/main-moves\n{sha1} merge-adr-index",
            "A".repeat(40),
            "0".repeat(41),
        );
        let pinned: Vec<String> = pinned_files(list.as_bytes()).into_iter().collect();
        assert_eq!(
            pinned,
            [
                ".githooks/merge-adr-index",
                ".githooks/pre-commit",
                ".githooks/pre-push"
            ]
        );
        assert!(pinned_files(b"").is_empty());
    }

    #[test]
    fn check_hooks_reads_a_release_rules_pins_and_what_is_no_entry() {
        let sha1 = "0".repeat(40);
        let sha256 = "a".repeat(64);
        let text = format!(
            "# The pin\n\nrelease v0.1.0\nrelease v0.02.2\r\nrelease 0.3.0\nrelease v1.2\n\
             rule hook/a\nrule hook/a\nrule docs/b\nrule hook/c d\n\
             {sha1} pre-push\n{sha256}\tpre-commit \n{sha1} pre-push\n{sha1} own\n\
             {sha1} ../pre-push\n{sha1}\n{sha1} pre-merge-commit extra\n  # indented\n \n\
             r\0ule hook/n\0ul\nrule hook/last"
        );
        let list = read_list(text.as_bytes());
        assert_eq!(list.release.as_deref(), Some("0.02.2"));
        assert_eq!(list.rules, ["hook/a", "hook/a", "hook/nul", "hook/last"]);
        assert_eq!(
            list.listed,
            BTreeMap::from([("pre-commit", sha256), ("pre-push", sha1.clone())])
        );
        let entry = |line: &str| Wrong::Entry(line.to_owned());
        assert_eq!(
            list.wrong,
            [
                entry("release 0.3.0"),
                entry("release v1.2"),
                entry("rule docs/b"),
                entry("rule hook/c d"),
                Wrong::Foreign("own".to_owned()),
                Wrong::Foreign("../pre-push".to_owned()),
                entry(&sha1),
                entry(&format!("{sha1} pre-merge-commit extra")),
                entry("  # indented"),
                entry(" "),
            ]
        );
        assert_eq!(read_list(b""), List::default());
        assert_eq!(read_list(b"\xff\n").wrong, [entry("\u{fffd}")]);
    }
}
