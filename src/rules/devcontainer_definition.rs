//! The rule `devcontainer/definition` of the template's `scripts/check-devcontainer.sh`: a tree the
//! Dev Container binds has its definition `.devcontainer/devcontainer.json`
//! (NUC-container-hides-host-daemon §1), from v0.14.0 on an object of JSON. A tree without
//! `.devcontainer/` has no Dev Container, and nothing binds it.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::devcontainer::{self, CONFIG};
use crate::finding::Finding;

pub const RULE_ID: &str = "devcontainer/definition";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent", "unreadable"],
    explain: "A tree with .devcontainer/ has its definition .devcontainer/devcontainer.json, \
              which the other devcontainer/ rules read: a Dev Container without it is not \
              governed. A tree without .devcontainer/ has no Dev Container, and nothing binds it. \
              From template release v0.14.0 on, the file is an object of JSON with comments, every \
              string and bracket closed by its own kind; where it is not, the other rules say \
              nothing of it.",
    reads: &[Input::Devcontainer, Input::Release],
    since: EARLIEST,
    check,
};

fn check(inputs: &Inputs) -> Outcome {
    if !devcontainer::binds(inputs) || devcontainer::config(inputs).is_some() {
        return Outcome::default();
    }
    let cited = devcontainer::cite(1);
    let (reason, message) = if inputs.devcontainer.config.is_none() {
        (
            "absent",
            format!("not found — a .devcontainer/ without its definition {cited}"),
        )
    } else {
        (
            "unreadable",
            format!(
                "{} repair it, so that the clauses of the decision can be read from it {cited}",
                devcontainer::NO_JSON
            ),
        )
    };
    vec![Finding {
        rule: RULE_ID,
        reason,
        file: CONFIG.to_owned(),
        line: None,
        message,
    }]
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devcontainer::fixture::Tree;

    fn messages(tree: &Tree) -> Vec<String> {
        check(&tree.inputs())
            .findings
            .into_iter()
            .map(|f| format!("{}: {} [{}]", f.file, f.message, f.reason))
            .collect()
    }

    #[test]
    fn a_dev_container_without_its_definition_is_absent() {
        let mut tree = Tree::base();
        assert!(messages(&tree).is_empty());
        tree.files.config = None;
        assert_eq!(
            messages(&tree),
            [
                ".devcontainer/devcontainer.json: not found — a .devcontainer/ without its \
              definition (NUC-container-hides-host-daemon \u{a7}1) [absent]"
            ]
        );
    }

    #[test]
    fn a_definition_that_is_no_json_is_unreadable_from_v0_14_0_on() {
        let mut tree = Tree::base();
        tree.files.config = Some(b"{ \"image\": \"x\"".to_vec());
        assert_eq!(
            messages(&tree),
            [
                ".devcontainer/devcontainer.json: is no JSON — an object at its root, every string \
              and bracket closed by its own kind; repair it, so that the clauses of the decision \
              can be read from it (NUC-container-hides-host-daemon \u{a7}1) [unreadable]"
            ]
        );
        tree.release = Some(crate::config::Version(0, 13, 3));
        assert!(messages(&tree).is_empty());
    }

    #[test]
    fn no_dev_container_binds_nothing() {
        let mut tree = Tree::base();
        tree.files.dir = false;
        tree.files.config = None;
        tree.files.lock = None;
        assert!(messages(&tree).is_empty());
    }
}
