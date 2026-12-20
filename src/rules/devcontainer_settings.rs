//! The rule `devcontainer/settings` of the template's `scripts/check-devcontainer.sh`:
//! `.vscode/settings.json` pins the container-management extension to the host side,
//! `"ms-azuretools.vscode-containers": ["ui"]` inside the `remote.extensionKind` object
//! (NUC-container-hides-host-daemon §4). The file is read flattened, its full-line comments,
//! spaces, tabs, and newlines dropped, from the key up to the first closing brace. Only a tree with
//! both `.devcontainer/` and `.vscode/` is held to it, since the bash passes a tree without
//! `.devcontainer/` as unbound before it looks at the settings.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::devcontainer::{self, SETTINGS};
use crate::finding::Finding;

pub const RULE_ID: &str = "devcontainer/settings";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent", "unreadable", "unpinned"],
    explain: "In a tree with .devcontainer/ and .vscode/, .vscode/settings.json pins the container-management \
              extension to the host side: '\"ms-azuretools.vscode-containers\": [\"ui\"]' inside \
              the 'remote.extensionKind' object. Without it the extension runs in the container \
              and asks for the host's socket. From template release v0.14.0 on, the file is an \
              object of JSON with comments, every string and bracket closed by its own kind.",
    reads: &[Input::Devcontainer, Input::VscodeSettings, Input::Release],
    since: EARLIEST,
    check,
};

fn finding(reason: &'static str, message: String) -> Finding {
    Finding {
        rule: RULE_ID,
        reason,
        file: SETTINGS.to_owned(),
        line: None,
        message,
    }
}

/// Whether the flattened settings pin the extension, as
/// `"remote\.extensionKind":\{[^}]*"ms-azuretools\.vscode-containers":\["ui"\]` matches them.
fn pinned(flat: &[u8]) -> bool {
    static PIN: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
    PIN.get_or_init(|| {
        regex::bytes::Regex::new(
            r#"(?-u)"remote\.extensionKind":\{[^}]*"ms-azuretools\.vscode-containers":\["ui"\]"#,
        )
        .expect("a valid pattern")
    })
    .is_match(flat)
}

fn check(inputs: &Inputs) -> Outcome {
    if !devcontainer::settings_bind(inputs) {
        return Outcome::default();
    }
    let cited = devcontainer::cite(4);
    if inputs.devcontainer.settings.is_none() {
        return vec![finding(
            "absent",
            format!(
                "not found — it pins the container-management extension to the host side {cited}"
            ),
        )]
        .into();
    }
    let Some(settings) = devcontainer::settings(inputs) else {
        return vec![finding(
            "unreadable",
            format!(
                "{} repair it, so that the pin of the container-management extension can be read \
                 {cited}",
                devcontainer::NO_JSON
            ),
        )]
        .into();
    };
    let flat: Vec<u8> = devcontainer::uncommented(settings)
        .iter()
        .flat_map(|line| line.iter().copied())
        .filter(|b| !matches!(b, b' ' | b'\t'))
        .collect();
    if pinned(&flat) {
        return Outcome::default();
    }
    vec![finding(
        "unpinned",
        format!(
            "does not pin 'ms-azuretools.vscode-containers' to [\"ui\"] under \
                 'remote.extensionKind' — without it the extension runs in the container and asks \
                 for the socket {cited}"
        ),
    )]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devcontainer::fixture::Tree;

    fn keys(tree: &Tree) -> Vec<String> {
        check(&tree.inputs())
            .findings
            .into_iter()
            .map(|f| format!("{}: {} [{}]", f.file, f.message, f.reason))
            .collect()
    }

    const UNPINNED: &str = ".vscode/settings.json: does not pin 'ms-azuretools.vscode-containers' \
                            to [\"ui\"] under 'remote.extensionKind' — without it the extension \
                            runs in the container and asks for the socket \
                            (NUC-container-hides-host-daemon \u{a7}4) [unpinned]";

    #[test]
    fn the_extension_pinned_to_the_host_passes_and_on_the_workspace_is_unpinned() {
        assert!(keys(&Tree::base()).is_empty());
        // check-devcontainer.txt: the container-management extension not pinned to the host
        let mut tree = Tree::base();
        tree.settings(r#"{ "ms-azuretools.vscode-containers": ["workspace"] }"#);
        assert_eq!(keys(&tree), [UNPINNED]);
        // Written out over lines, with another extension before it.
        tree.settings("{\n\t\"a.b\": [\"workspace\"],\n    \"ms-azuretools.vscode-containers\": [ \"ui\" ]\n  }");
        assert!(keys(&tree).is_empty());
    }

    #[test]
    fn the_pair_under_another_key_is_unpinned() {
        // check-devcontainer.txt: the pair under a key other than remote.extensionKind
        let mut tree = Tree::base();
        tree.files.settings = Some(
            b"{\n  \"some.other.setting\": { \"ms-azuretools.vscode-containers\": [\"ui\"] },\n  \
              \"remote.extensionKind\": { \"ms-azuretools.vscode-docker\": [\"ui\"] }\n}\n"
                .to_vec(),
        );
        assert_eq!(keys(&tree), [UNPINNED]);
        // A carriage return is no space the bash drops.
        tree.files.settings = Some(
            b"{\r\n\"remote.extensionKind\":\r\n{\"ms-azuretools.vscode-containers\":[\"ui\"]}}"
                .to_vec(),
        );
        assert_eq!(keys(&tree), [UNPINNED]);
    }

    #[test]
    fn vs_code_without_its_settings_is_absent_and_no_vs_code_binds_nothing() {
        // check-devcontainer.txt: VS Code without its settings file
        let mut tree = Tree::base();
        tree.files.settings = None;
        assert_eq!(
            keys(&tree),
            [
                ".vscode/settings.json: not found — it pins the container-management extension to \
              the host side (NUC-container-hides-host-daemon \u{a7}4) [absent]"
            ]
        );
        // check-devcontainer.txt: a Dev Container without VS Code, where the host-side clause
        // binds nothing
        tree.files.vscode = false;
        assert!(keys(&tree).is_empty());
    }

    #[test]
    fn settings_that_are_no_json_are_unreadable_from_v0_14_0_on() {
        let mut tree = Tree::base();
        tree.files.settings = Some(b"{ \"remote.extensionKind\": {".to_vec());
        assert_eq!(
            keys(&tree),
            [
                ".vscode/settings.json: is no JSON — an object at its root, every string and \
              bracket closed by its own kind; repair it, so that the pin of the \
              container-management extension can be read (NUC-container-hides-host-daemon \
              \u{a7}4) [unreadable]"
            ]
        );
        tree.release = Some(crate::config::Version(0, 13, 3));
        assert_eq!(keys(&tree), [UNPINNED]);
    }

    #[test]
    fn no_dev_container_binds_no_settings() {
        // check-devcontainer.txt: a project without a Dev Container
        let mut tree = Tree::base();
        tree.files.dir = false;
        tree.files.config = None;
        tree.files.lock = None;
        tree.settings(r#"{ "ms-azuretools.vscode-containers": ["workspace"] }"#);
        assert!(keys(&tree).is_empty());
    }

    #[test]
    fn long_settings_are_decided() {
        let mut tree = Tree::base();
        let pad = format!("\"pad\": \"{}\",", "z".repeat(70_000));
        tree.settings(&format!(
            "{{ \"ms-azuretools.vscode-containers\": [\"ui\"] }},\n  {pad}"
        ));
        assert_eq!(check(&tree.inputs()), Outcome::default());
        tree.settings(&format!("{{}},\n  {pad}"));
        assert_eq!(keys(&tree).len(), 1);
    }
}
