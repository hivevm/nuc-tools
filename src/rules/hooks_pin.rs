//! The rule `hooks/pin` of the template's `scripts/check-hooks.sh`: the blob list
//! `.githooks/nuc.blobs` exists and names a release, it pins each of the hooks and no other file,
//! each line is an entry, and each hook it pins is a file whose blob, as git would store it, is the
//! one listed (NUC-hooks-and-index-run-nuc §2). A tree without the shim `merge-adr-index` pins the
//! four others alone (API-index-driver-is-nuc §2). On every tree `nuc` decides, the blobs and the
//! rule lines are those of the release the list names, by the table of `crate::pin`
//! (API-blob-lists-pinned-at-floor §9).

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::finding::Finding;
use crate::pin::{LIST, PINNED_HOOKS, Wrong};

pub const RULE_ID: &str = "hooks/pin";

/// The shim of the ADR index's merge driver, which a tree pins only where it ships it
/// (API-index-driver-is-nuc §2).
const INDEX_SHIM: &str = "merge-adr-index";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &[
        "absent", "entry", "foreign", "release", "unlisted", "missing", "differs", "blob", "rule",
        "unknown",
    ],
    explain: "The git hooks under .githooks/ are the shims of a release of hivevm/nuc-tools, \
              unchanged, and the blob list .githooks/nuc.blobs pins them: it names the release, \
              the blob of each hook, and no other file, and each line is 'release v<X.Y.Z>', \
              '<blob> <hook>', 'rule <rule ID>', a comment, or empty. The hooks are five: \
              pre-commit, pre-merge-commit, pre-push, reference-transaction, and merge-adr-index; \
              a tree without .githooks/merge-adr-index pins the four others alone. Each hook it \
              pins is a file whose blob, as git would store it with its line endings converted, is \
              the one listed. The blobs and the rule lines must be those of the release the list \
              names: each hook it lists by a SHA-1 name has that release's blob in its shims/, one \
              listed by a SHA-256 name is not held to the release, and its 'rule' lines are that \
              release's hook/ rules, each once; a release before v0.11.0, or one this nuc does not \
              know, fails as unknown. A hook edited by hand would decide unseen.",
    decides: &[
        "NUC-hooks-and-index-run-nuc §2",
        "NUC-hooks-and-index-run-nuc §6",
    ],
    reads: &[Input::HookList, Input::HookBlobs],
    since: EARLIEST,
    check,
};

fn finding(reason: &'static str, file: &str, message: String) -> Finding {
    Finding {
        rule: RULE_ID,
        reason,
        file: file.to_owned(),
        line: None,
        message,
    }
}

fn check(inputs: &Inputs) -> Outcome {
    let Some(bytes) = &inputs.hooks.list else {
        return vec![finding(
            "absent",
            LIST,
            "not found — the hooks are pinned by their blobs beside them \
                 (NUC-hooks-and-index-run-nuc §2)"
                .to_owned(),
        )]
        .into();
    };
    let list = crate::pin::read_list(bytes);
    // A tree without the shim of the index's driver pins the four other hooks alone
    // (API-index-driver-is-nuc §2).
    let shim = inputs.hooks.blobs.contains_key(INDEX_SHIM);
    let count = if shim { "five" } else { "four" };
    let mut findings: Vec<Finding> = list
        .wrong
        .iter()
        .map(|wrong| match wrong {
            Wrong::Foreign(name) => finding(
                "foreign",
                LIST,
                format!(
                    "pins '{name}', which is none of the {count} hooks — a file of the project's \
                     own is held by the checks, not by a pin (NUC-hooks-and-index-run-nuc §2)"
                ),
            ),
            Wrong::Entry(line) => finding(
                "entry",
                LIST,
                format!(
                    "'{line}' is no entry — write 'release v<X.Y.Z>', '<blob> <hook>', or 'rule \
                     <rule ID>' (NUC-hooks-and-index-run-nuc §2)"
                ),
            ),
        })
        .collect();
    if list.release.is_none() {
        findings.push(finding(
            "release",
            LIST,
            "names no release — the hooks come from one release of hivevm/nuc-tools \
                 (NUC-hooks-and-index-run-nuc §2)"
                .to_owned(),
        ));
    }
    for hook in PINNED_HOOKS {
        // A tree without the shim of the index's driver names `nuc` as the driver, and pins the
        // four other hooks alone (API-index-driver-is-nuc §2).
        if hook == INDEX_SHIM && !shim {
            continue;
        }
        if !list.listed.contains_key(hook) {
            findings.push(finding(
                "unlisted",
                LIST,
                format!(
                    "names no blob for the hook '{hook}' — every hook is pinned \
                     (NUC-hooks-and-index-run-nuc §2)"
                ),
            ));
        }
    }
    let release = list.release.as_deref().unwrap_or("");
    for (hook, listed) in &list.listed {
        let file = format!(".githooks/{hook}");
        match inputs.hooks.blobs.get(*hook) {
            None => findings.push(finding(
                "missing",
                &file,
                format!("not found, though {LIST} pins it (NUC-hooks-and-index-run-nuc §2)"),
            )),
            Some(None) => findings.push(finding(
                "missing",
                &file,
                "git cannot hash it (NUC-hooks-and-index-run-nuc §2)".to_owned(),
            )),
            Some(Some(blob)) if blob != listed => findings.push(finding(
                "differs",
                &file,
                format!(
                    "differs from the shim of nuc-tools v{release} that {LIST} pins — a hook is \
                     the release's file unchanged; take it again from shims/ of that release \
                     (NUC-hooks-and-index-run-nuc §1, §2)"
                ),
            )),
            Some(Some(_)) => {}
        }
    }
    if let Some(release) = &list.release {
        findings.extend(held_to_the_release(&list, release));
    }
    findings.into()
}

/// The length of a SHA-1 object name in hex, the names the table of the shims holds.
const SHA1_LEN: usize = 40;

/// The findings of a pin held to the release its `release` line names, by the table `nuc`
/// carries: the release is one of its rows, each hook it lists has that release's blob, and its
/// rule lines are that release's `hook/` rules, each once
/// (API-blob-lists-pinned-at-floor §11–§5).
fn held_to_the_release(list: &crate::pin::List, release: &str) -> Vec<Finding> {
    let Some(shims) = crate::pin::shims(release) else {
        return vec![finding(
            "unknown",
            LIST,
            format!(
                "names nuc-tools v{release}, whose shims this nuc does not know — pin a release \
                 from v0.11.0 on, none newer than this nuc (API-blob-lists-pinned-at-floor §13)"
            ),
        )];
    };
    let mut findings = Vec::new();
    for (hook, listed) in &list.listed {
        // The table holds the SHA-1 names alone; a hook a SHA-256 name pins is not held to it.
        if listed.len() == SHA1_LEN && shims.blob(hook) != Some(listed.as_str()) {
            findings.push(finding(
                "blob",
                LIST,
                format!(
                    "pins the hook '{hook}' by a blob other than its shim in nuc-tools v{release} \
                     — a pin holds the shims of the release it names; take the hooks and this \
                     list from one release (API-blob-lists-pinned-at-floor §11)"
                ),
            ));
        }
    }
    const ONCE: &str = "a pin lists each hook/ rule of the release it names, once \
                        (API-blob-lists-pinned-at-floor §12)";
    for rule in shims.rules {
        if !list.rules.iter().any(|listed| listed == rule) {
            findings.push(finding(
                "rule",
                LIST,
                format!("lacks the line 'rule {rule}' of nuc-tools v{release} — {ONCE}"),
            ));
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    for rule in &list.rules {
        if seen.contains(&rule.as_str()) {
            continue;
        }
        seen.push(rule);
        let message = if !shims.rules.contains(&rule.as_str()) {
            format!("lists 'rule {rule}', which is no hook/ rule of nuc-tools v{release} — {ONCE}")
        } else if list.rules.iter().filter(|listed| *listed == rule).count() > 1 {
            format!("lists 'rule {rule}' more than once — {ONCE}")
        } else {
            continue;
        };
        findings.push(finding("rule", LIST, message));
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// The release the lists of the tests name, and its row of the table.
    const RELEASE: &str = "0.15.0";

    fn row(release: &str) -> &'static crate::pin::Shims {
        crate::pin::shims(release).expect("a row of the table")
    }

    /// A blob list of `release` as the table holds it, pinning each hook by the blob of `blobs`
    /// and listing the `hook/` rules of `release`.
    fn list_of(release: &str, blobs: &str) -> String {
        let mut text = format!("# The pin\nrelease v{release}\n");
        for hook in PINNED_HOOKS {
            let blob = row(blobs).blob(hook).expect("a hook of the five");
            text.push_str(&format!("{blob} {hook}\n"));
        }
        for rule in row(release).rules {
            text.push_str(&format!("rule {rule}\n"));
        }
        text
    }

    /// The blob list of [`RELEASE`], with the lines given after it.
    fn list(more: &str) -> String {
        list_of(RELEASE, RELEASE) + more
    }

    /// Each hook a file of its blob in the shims of `release`.
    fn blobs_of(release: &str) -> BTreeMap<String, Option<String>> {
        PINNED_HOOKS
            .iter()
            .map(|hook| {
                (
                    (*hook).to_owned(),
                    row(release).blob(hook).map(str::to_owned),
                )
            })
            .collect()
    }

    /// Each hook a file of its blob in the shims of [`RELEASE`].
    fn blobs() -> BTreeMap<String, Option<String>> {
        blobs_of(RELEASE)
    }

    fn keys(list: Option<&str>, blobs: BTreeMap<String, Option<String>>) -> Vec<String> {
        let inputs = Inputs {
            hooks: crate::pin::Hooks {
                list: list.map(|text| text.as_bytes().to_vec()),
                blobs,
            },
            ..Inputs::default()
        };
        check(&inputs)
            .findings
            .into_iter()
            .map(|f| format!("{}: {} [{}]", f.file, f.message, f.reason))
            .collect()
    }

    #[test]
    fn the_hooks_and_their_blob_list_pass() {
        // test-check-hooks.sh: the repository's hooks, blob list, and nuc.toml pass
        assert!(keys(Some(&list("")), blobs()).is_empty());
    }

    /// A tree without the shim `merge-adr-index`, as the template ships from v0.18.0 on, pins the
    /// four other hooks and no shim of the index's driver.
    /// Verifies: API-index-driver-is-nuc
    #[test]
    fn a_tree_without_the_shim_of_the_index_pins_the_four_hooks_and_passes() {
        let shim = row(RELEASE).blob("merge-adr-index").expect("the shim");
        let text = list("").replace(&format!("{shim} merge-adr-index\n"), "");
        let mut four = blobs();
        four.remove("merge-adr-index");
        assert!(keys(Some(&text), four.clone()).is_empty());
        // A line that pins the shim the tree lacks is missing, as before.
        assert_eq!(
            keys(Some(&list("")), four),
            [
                ".githooks/merge-adr-index: not found, though .githooks/nuc.blobs pins it \
                 (NUC-hooks-and-index-run-nuc §2) [missing]"
                    .to_owned()
            ]
        );
        // A tree that ships the shim and does not pin it is unlisted, as before.
        assert_eq!(
            keys(Some(&text), blobs()),
            [".githooks/nuc.blobs: names no blob for the hook 'merge-adr-index' — every hook is \
                 pinned (NUC-hooks-and-index-run-nuc §2) [unlisted]".to_owned()]
        );
    }

    /// A pin in a repository of SHA-256 objects lists each hook by a SHA-256 name, which the table
    /// does not hold: no hook is held to the table, and the rule lines still are.
    /// Verifies: API-blob-lists-pinned-at-floor
    #[test]
    fn a_hook_pinned_by_a_sha256_name_is_not_held_to_the_table() {
        let mut text = format!("# The pin\nrelease v{RELEASE}\n");
        let mut blobs = BTreeMap::new();
        for (n, hook) in PINNED_HOOKS.iter().enumerate() {
            let name = format!("{n}").repeat(64);
            text.push_str(&format!("{name} {hook}\n"));
            blobs.insert((*hook).to_owned(), Some(name));
        }
        let rules: String = row(RELEASE)
            .rules
            .iter()
            .map(|rule| format!("rule {rule}\n"))
            .collect();
        assert_eq!(
            keys(Some(&(text.clone() + &rules)), blobs.clone()),
            Vec::<String>::new()
        );
        // The rule lines are held all the same.
        let missing = keys(Some(&text), blobs);
        assert!(!missing.is_empty(), "no rule line is missing");
        assert!(
            missing.iter().all(|key| key.ends_with("[rule]")),
            "{missing:?}"
        );
    }

    /// A pin of v0.11.0 whose hooks are the shims of v0.15.0, as a hand edit of its `release` line
    /// leaves it: each hook it lists has another blob in the release it names.
    /// Verifies: API-blob-lists-pinned-at-floor
    #[test]
    fn a_pin_of_one_release_with_the_blobs_of_another_fails_with_blob_for_each_hook() {
        let found = keys(Some(&list_of("0.11.0", RELEASE)), blobs());
        let expected: Vec<String> = PINNED_HOOKS
            .iter()
            .map(|hook| {
                format!(
                    ".githooks/nuc.blobs: pins the hook '{hook}' by a blob other than its shim in \
                     nuc-tools v0.11.0 — a pin holds the shims of the release it names; take the \
                     hooks and this list from one release (API-blob-lists-pinned-at-floor §11) \
                     [blob]"
                )
            })
            .collect();
        assert_eq!(found, expected);
        // A pin of the four hooks without the shim of the index's driver is held to the four.
        let shim = row(RELEASE).blob("merge-adr-index").expect("the shim");
        let four = list_of("0.11.0", RELEASE).replace(&format!("{shim} merge-adr-index\n"), "");
        let mut tree = blobs();
        tree.remove("merge-adr-index");
        assert_eq!(keys(Some(&four), tree), expected[1..]);
    }

    /// Verifies: API-blob-lists-pinned-at-floor
    #[test]
    fn a_pin_whose_rule_lines_are_not_the_hook_rules_of_its_release_fails_with_rule() {
        let deleted = list("").replace("rule hook/main-moves\n", "");
        assert_eq!(
            keys(Some(&deleted), blobs()),
            [
                ".githooks/nuc.blobs: lacks the line 'rule hook/main-moves' of nuc-tools v0.15.0 — \
                 a pin lists each hook/ rule of the release it names, once \
                 (API-blob-lists-pinned-at-floor §12) [rule]"
            ]
        );
        assert_eq!(
            // In the order the list names them first.
            keys(
                Some(&list(
                    "rule hook/of-a-later-release\nrule hook/push-checks\n"
                )),
                blobs()
            ),
            [
                ".githooks/nuc.blobs: lists 'rule hook/push-checks' more than once — a pin lists \
                 each hook/ rule of the release it names, once (API-blob-lists-pinned-at-floor \
                 §12) [rule]",
                ".githooks/nuc.blobs: lists 'rule hook/of-a-later-release', which is no hook/ rule \
                 of nuc-tools v0.15.0 — a pin lists each hook/ rule of the release it names, once \
                 (API-blob-lists-pinned-at-floor §12) [rule]",
            ]
        );
    }

    /// A release before v0.11.0, one newer than any row, and one written with a leading zero name
    /// no row; the blobs and the rule lines are then held to nothing.
    /// Verifies: API-blob-lists-pinned-at-floor
    #[test]
    fn a_pin_of_a_release_the_table_lacks_fails_with_unknown_alone() {
        for release in ["0.10.0", "0.2.2", "9.0.0", "0.015.0"] {
            let text = list("rule hook/of-no-release\n")
                .replace("release v0.15.0", &format!("release v{release}"));
            assert_eq!(
                keys(Some(&text), blobs()),
                [format!(
                    ".githooks/nuc.blobs: names nuc-tools v{release}, whose shims this nuc does not \
                     know — pin a release from v0.11.0 on, none newer than this nuc \
                     (API-blob-lists-pinned-at-floor §13) [unknown]"
                )]
            );
        }
    }

    /// The newest release of the table, with its own shims and rules, and each older one.
    /// Verifies: API-blob-lists-pinned-at-floor
    #[test]
    fn a_pin_of_each_release_of_the_table_with_its_shims_and_rules_passes() {
        for shims in crate::pin::SHIMS {
            assert!(
                keys(
                    Some(&list_of(shims.release, shims.release)),
                    blobs_of(shims.release)
                )
                .is_empty(),
                "{}",
                shims.release
            );
        }
        assert_eq!(crate::pin::SHIMS[0].release, "0.11.0");
    }

    #[test]
    fn a_hook_edited_by_hand_differs_and_names_the_hook() {
        let mut edited = blobs();
        edited.insert("pre-push".to_owned(), Some("1".repeat(40)));
        assert_eq!(
            keys(Some(&list("")), edited),
            [
                ".githooks/pre-push: differs from the shim of nuc-tools v0.15.0 that \
                 .githooks/nuc.blobs pins — a hook is the release's file unchanged; take it again \
                 from shims/ of that release (NUC-hooks-and-index-run-nuc §1, §2) [differs]"
                    .to_owned()
            ]
        );
    }

    #[test]
    fn a_hook_the_list_does_not_pin_is_unlisted() {
        let shim = row(RELEASE).blob("pre-commit").expect("the hook");
        let text = list("").replace(&format!("{shim} pre-commit\n"), "");
        assert_eq!(
            keys(Some(&text), blobs()),
            [
                ".githooks/nuc.blobs: names no blob for the hook 'pre-commit' — every hook is \
                 pinned (NUC-hooks-and-index-run-nuc §2) [unlisted]"
                    .to_owned()
            ]
        );
    }

    #[test]
    fn a_hook_the_list_pins_and_the_tree_lacks_or_git_cannot_hash_is_missing() {
        let mut lacking = blobs();
        lacking.remove("reference-transaction");
        lacking.insert("pre-commit".to_owned(), None);
        assert_eq!(
            keys(Some(&list("")), lacking),
            [
                ".githooks/pre-commit: git cannot hash it (NUC-hooks-and-index-run-nuc §2) \
                     [missing]"
                    .to_owned(),
                ".githooks/reference-transaction: not found, though .githooks/nuc.blobs pins it \
                     (NUC-hooks-and-index-run-nuc §2) [missing]"
                    .to_owned(),
            ]
        );
    }

    #[test]
    fn a_list_without_a_release_names_none_in_the_message_of_a_hook_that_differs() {
        let text = list("").replace("release v0.15.0\n", "");
        let mut edited = blobs();
        edited.insert("pre-push".to_owned(), Some("1".repeat(40)));
        let found = keys(Some(&text), edited);
        assert_eq!(
            found[0],
            ".githooks/nuc.blobs: names no release — the hooks come from one release of \
                 hivevm/nuc-tools (NUC-hooks-and-index-run-nuc §2) [release]"
                .to_owned()
        );
        assert!(found[1].contains("of nuc-tools v that"), "{found:?}");
        // Without a release, the pin is held to no row of the table
        // (API-blob-lists-pinned-at-floor §14).
        assert_eq!(found.len(), 2, "{found:?}");
    }

    #[test]
    fn a_line_the_list_cannot_read_is_no_entry() {
        assert_eq!(
            keys(Some(&list("pre-push 1234\n")), blobs()),
            [
                ".githooks/nuc.blobs: 'pre-push 1234' is no entry — write 'release v<X.Y.Z>', \
                 '<blob> <hook>', or 'rule <rule ID>' (NUC-hooks-and-index-run-nuc §2) [entry]"
                    .to_owned()
            ]
        );
    }

    #[test]
    fn a_list_that_pins_another_file_than_the_five_hooks_is_foreign() {
        for name in ["own", "../pre-push"] {
            assert_eq!(
                keys(
                    Some(&list(&format!("{} {name}\n", "2".repeat(40)))),
                    blobs()
                ),
                [format!(
                    ".githooks/nuc.blobs: pins '{name}', which is none of the five hooks — a \
                     file of the project's own is held by the checks, not by a pin \
                     (NUC-hooks-and-index-run-nuc §2) [foreign]"
                )]
            );
        }
    }

    /// On a tree without the shim `merge-adr-index` the foreign pin names the four hooks the tree
    /// pins, and the five where the tree carries the shim.
    /// Verifies: API-index-driver-is-nuc
    #[test]
    fn a_foreign_pin_names_the_hooks_the_tree_pins() {
        let shim = row(RELEASE).blob("merge-adr-index").expect("the shim");
        let own = format!("{} own\n", "2".repeat(40));
        let text = list(&own).replace(&format!("{shim} merge-adr-index\n"), "");
        let mut four = blobs();
        four.remove("merge-adr-index");
        assert_eq!(
            keys(Some(&text), four),
            [
                ".githooks/nuc.blobs: pins 'own', which is none of the four hooks — a file of the \
                 project's own is held by the checks, not by a pin \
                 (NUC-hooks-and-index-run-nuc §2) [foreign]"
                    .to_owned()
            ]
        );
        assert!(keys(Some(&list(&own)), blobs())[0].contains("none of the five hooks"));
    }

    #[test]
    fn no_blob_list_is_absent_and_nothing_else() {
        assert_eq!(
            keys(None, BTreeMap::new()),
            [
                ".githooks/nuc.blobs: not found — the hooks are pinned by their blobs beside them \
                 (NUC-hooks-and-index-run-nuc §2) [absent]"
                    .to_owned()
            ]
        );
    }

    #[test]
    fn a_list_with_crlf_line_endings_and_no_last_newline_reads_as_with_lf() {
        let crlf = list("").replace('\n', "\r\n");
        let crlf = crlf.strip_suffix("\r\n").expect("a last line");
        assert!(keys(Some(crlf), blobs()).is_empty());
    }
}
