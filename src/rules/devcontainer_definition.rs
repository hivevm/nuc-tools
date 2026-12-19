//! The rule `devcontainer/definition` of the template's `scripts/check-devcontainer.sh`: a tree the
//! Dev Container binds has its definition `.devcontainer/devcontainer.json`
//! (NUC-container-hides-host-daemon §1). A tree without `.devcontainer/` has no Dev Container, and
//! nothing binds it.

use super::{EARLIEST, Input, Inputs, Outcome, Rule};
use crate::devcontainer::{self, CONFIG};
use crate::finding::Finding;

pub const RULE_ID: &str = "devcontainer/definition";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent"],
    explain: "A tree with .devcontainer/ has its definition .devcontainer/devcontainer.json, \
              which the other devcontainer/ rules read: a Dev Container without it is not \
              governed. A tree without .devcontainer/ has no Dev Container, and nothing binds it.",
    reads: &[Input::Devcontainer],
    since: EARLIEST,
    check,
};

fn check(inputs: &Inputs) -> Outcome {
    if !devcontainer::binds(inputs) || inputs.devcontainer.config.is_some() {
        return Outcome::default();
    }
    let message = format!(
        "not found — a .devcontainer/ without its definition {}",
        devcontainer::cite(1)
    );
    vec![Finding {
        rule: RULE_ID,
        reason: "absent",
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
    fn no_dev_container_binds_nothing() {
        let mut tree = Tree::base();
        tree.files.dir = false;
        tree.files.config = None;
        tree.files.lock = None;
        assert!(messages(&tree).is_empty());
    }
}
