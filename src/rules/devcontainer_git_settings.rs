//! The rule `devcontainer/git-settings` of the template's `scripts/check-devcontainer.sh`: the
//! postStartCommand of `.devcontainer/devcontainer.json` runs `git config` for the git hooks and
//! the merge settings they rely on (NUC-container-hides-host-daemon §6). The value is the text from
//! its top-level key to the next one, whatever its form, its tabs and newlines made spaces and its
//! runs of spaces squeezed.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::devcontainer::{self, CONFIG};
use crate::finding::Finding;

pub const RULE_ID: &str = "devcontainer/git-settings";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent"],
    explain: "The postStartCommand of .devcontainer/devcontainer.json runs 'git config \
              core.hooksPath .githooks', 'git config merge.ff false', 'git config pull.ff only', \
              and 'git config merge.adr-index.driver' with the driver's command as \
              CONTRIBUTING.md writes it, as a string, an array, or an object: the git hooks and \
              the merge settings they rely on are enabled on every start. The driver's command \
              is 'nuc hook merge-adr-index %O %A %B %S %X %Y' where .githooks/ holds the four \
              other hooks and no merge-adr-index, and the shim's command elsewhere.",
    decides: &["NUC-container-hides-host-daemon §6"],
    reads: &[Input::Devcontainer, Input::HookBlobs],
    since: EARLIEST,
    check,
};

/// The settings, each as `git config` takes it, for a tree that ships the shim of the index's
/// driver or whose `.githooks/` lacks one of the four other hooks.
const SETTINGS: [&str; 4] = [
    "core.hooksPath .githooks",
    "merge.ff false",
    "pull.ff only",
    "merge.adr-index.driver '.githooks/merge-adr-index %O %A %B %S %X %Y'",
];

/// The setting of the index's driver for a tree whose `.githooks/` holds the four other hooks and
/// no shim: the command of `nuc` (API-index-driver-is-nuc §3).
const NUC_DRIVER: &str = "merge.adr-index.driver 'nuc hook merge-adr-index %O %A %B %S %X %Y'";

/// The settings a tree calls for: the command of `nuc` for the index's driver where `.githooks/`
/// holds `pre-commit`, `pre-merge-commit`, `pre-push`, and `reference-transaction` and no
/// `merge-adr-index`, the shim's command elsewhere (API-index-driver-is-nuc §3).
fn settings(inputs: &Inputs) -> [&'static str; 4] {
    let blobs = &inputs.hooks.blobs;
    let four = crate::pin::PINNED_HOOKS
        .iter()
        .filter(|hook| **hook != "merge-adr-index")
        .all(|hook| blobs.contains_key(*hook));
    let mut settings = SETTINGS;
    if four && !blobs.contains_key("merge-adr-index") {
        settings[3] = NUC_DRIVER;
    }
    settings
}

/// The value as `tr '\t\n' '  ' | tr -s ' '` writes it.
fn collapsed(value: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(value.len());
    for &b in value {
        let b = if matches!(b, b'\t' | b'\n') { b' ' } else { b };
        if !(b == b' ' && out.last() == Some(&b' ')) {
            out.push(b);
        }
    }
    out
}

fn check(inputs: &Inputs) -> Outcome {
    let Some(config) = devcontainer::config(inputs) else {
        return Outcome::default();
    };
    let cited = devcontainer::cite(6);
    let post = collapsed(&devcontainer::top_level_value(config, b"postStartCommand"));
    settings(inputs)
        .iter()
        .filter(|setting| !crate::bash::contains(&post, format!("git config {setting}").as_bytes()))
        .map(|setting| Finding {
            rule: RULE_ID,
            reason: "absent",
            file: CONFIG.to_owned(),
            line: None,
            message: format!(
                "postStartCommand does not run 'git config {setting}' — the git hooks and the \
                 merge settings they rely on are enabled on every start {cited}"
            ),
        })
        .collect::<Vec<_>>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devcontainer::fixture::{POST, Tree};

    fn keys(tree: &Tree) -> Vec<String> {
        check(&tree.inputs())
            .findings
            .into_iter()
            .map(|f| format!("{}: {} [{}]", f.file, f.message, f.reason))
            .collect()
    }

    fn missing(tree: &Tree) -> Vec<&'static str> {
        let found = keys(tree);
        SETTINGS
            .iter()
            .copied()
            .filter(|s| {
                found
                    .iter()
                    .any(|f| f.contains(&format!("'git config {s}'")))
            })
            .collect()
    }

    fn with_post(post: Option<&str>) -> Tree {
        let mut tree = Tree::base();
        tree.post = post.map(str::to_owned);
        tree.config();
        tree
    }

    #[test]
    fn no_post_start_command_lacks_every_setting() {
        // check-devcontainer.txt: no postStartCommand at all
        assert!(keys(&Tree::base()).is_empty());
        let tree = with_post(None);
        assert_eq!(missing(&tree), SETTINGS);
        assert_eq!(
            keys(&tree)[0],
            ".devcontainer/devcontainer.json: postStartCommand does not run 'git config \
             core.hooksPath .githooks' — the git hooks and the merge settings they rely on are \
             enabled on every start (NUC-container-hides-host-daemon \u{a7}6) [absent]"
        );
    }

    #[test]
    fn the_settings_pass_as_a_string_and_with_braces_before_them() {
        // check-devcontainer.txt: the git settings in a postStartCommand string pass
        assert!(
            keys(&with_post(Some(
                "\"git config core.hooksPath .githooks && git config merge.ff false && git \
                 config pull.ff only && git config merge.adr-index.driver \
                 '.githooks/merge-adr-index %O %A %B %S %X %Y'\""
            )))
            .is_empty()
        );
        // check-devcontainer.txt: a brace or bracket in an entry before the git settings
        let post = POST.replacen(
            "{ ",
            "{ \"cd\": \"cd ${containerWorkspaceFolder}\", \"list\": [\"a]b\"], ",
            1,
        );
        assert!(keys(&with_post(Some(&post))).is_empty());
        // Written over lines, its tabs and runs of spaces collapse.
        let post = POST.replace("git config pull.ff only", "git\tconfig\n   pull.ff only");
        assert!(keys(&with_post(Some(&post))).is_empty());
    }

    #[test]
    fn each_setting_left_out_is_reported_alone() {
        // check-devcontainer.txt: a postStartCommand without 'git config core.hooksPath .githooks'
        // check-devcontainer.txt: a postStartCommand without 'git config merge.ff false'
        // check-devcontainer.txt: a postStartCommand without 'git config pull.ff only'
        // check-devcontainer.txt: a postStartCommand without 'git config
        // merge.adr-index.driver ...'
        // check-devcontainer.txt: the merge driver without the arguments git passes it
        let cases = [
            ("git config core.hooksPath .githooks", "", SETTINGS[0]),
            ("git config merge.ff false && ", " && ", SETTINGS[1]),
            (" && git config pull.ff only", " && ", SETTINGS[2]),
            ("git config merge.adr-index.driver '", "'", SETTINGS[3]),
            (" %O %A %B %S %X %Y", "", SETTINGS[3]),
        ];
        for (cut, put, setting) in cases {
            let post = POST.replacen(cut, put, 1);
            assert_eq!(missing(&with_post(Some(&post))), [setting], "{post}");
        }
    }

    #[test]
    fn the_settings_in_another_command_than_post_start_command_are_absent() {
        // check-devcontainer.txt: the git settings in another command than postStartCommand
        let mut tree = with_post(Some("\"echo started\""));
        tree.extra(
            "\"postCreateCommand\": \"git config core.hooksPath .githooks && git config merge.ff \
             false && git config pull.ff only\",",
        );
        assert_eq!(missing(&tree), SETTINGS);
    }

    /// The inputs of a tree whose `.githooks/` holds the given hooks.
    fn with_hooks(tree: &Tree, hooks: &[&str]) -> Inputs {
        let mut inputs = tree.inputs();
        inputs.hooks.blobs = hooks
            .iter()
            .map(|hook| ((*hook).to_owned(), Some("0".repeat(40))))
            .collect();
        inputs
    }

    const FOUR: [&str; 4] = [
        "pre-commit",
        "pre-merge-commit",
        "pre-push",
        "reference-transaction",
    ];

    // Verifies: API-index-driver-is-nuc
    #[test]
    fn a_tree_with_the_four_hooks_and_no_shim_asks_for_the_nuc_command() {
        let shim = with_post(Some(POST));
        let nuc = with_post(Some(&POST.replace(
            "'.githooks/merge-adr-index %O",
            "'nuc hook merge-adr-index %O",
        )));
        let messages = |inputs: &Inputs| -> Vec<String> {
            check(inputs)
                .findings
                .into_iter()
                .map(|f| format!("{} [{}]", f.message, f.reason))
                .collect()
        };
        // Four hooks and no shim: the command of nuc passes, the shim's command is absent.
        assert!(messages(&with_hooks(&nuc, &FOUR)).is_empty());
        assert_eq!(
            messages(&with_hooks(&shim, &FOUR)),
            [format!(
                "postStartCommand does not run 'git config {NUC_DRIVER}' — the git hooks and \
                 the merge settings they rely on are enabled on every start \
                 (NUC-container-hides-host-daemon §6) [absent]"
            )]
        );
        // The shim beside the four hooks keeps the shim's command.
        let five: Vec<&str> = FOUR.iter().copied().chain(["merge-adr-index"]).collect();
        assert!(messages(&with_hooks(&shim, &five)).is_empty());
        assert_eq!(messages(&with_hooks(&nuc, &five)).len(), 1);
        // A tree without `.githooks/`, or with only some of the four, keeps the shim's command,
        // as every copied case does.
        assert!(messages(&with_hooks(&shim, &[])).is_empty());
        assert!(messages(&with_hooks(&shim, &FOUR[..3])).is_empty());
        assert_eq!(messages(&with_hooks(&nuc, &[])).len(), 1);
    }

    #[test]
    fn the_value_collapses_its_tabs_newlines_and_runs_of_spaces() {
        assert_eq!(collapsed(b"a\t\n  b  "), b"a b ");
    }
}
