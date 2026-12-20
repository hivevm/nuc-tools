//! Check 3 of the template's `scripts/check-docs.sh`: every relative Markdown link resolves to a
//! file or directory that exists, and its anchor to a heading of the Markdown file or to lines of
//! any file it names. Links in fences, to the web, and with the template's placeholder `<CAT>` are
//! not claims about files; superseded and rejected ADRs are not read.

use super::{EARLIEST, Input, Inputs, READABLE_JSON, Rule};
use crate::adr::{self, show};
use crate::finding::Finding;
use crate::markdown::{self, Target};

pub const RULE_ID: &str = "docs/links";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["broken", "anchor"],
    explain: "Every relative Markdown link in a tracked Markdown file resolves to a file or \
              directory that exists, and its '#anchor' to a heading of a Markdown file, or to \
              its lines as 'Lnn' or 'Lnn-Lmm' in any file. Links in fenced code are \
              illustrations, a target with the template's '<CAT>' is a placeholder, and \
              superseded and rejected ADRs describe a tree that no longer exists. From template \
              release v0.14.0 on, the line after the last one of a file is none. From v0.14.2 on, \
              fenced code is read as Markdown reads it, and a heading inside it has no anchor.",
    reads: &[
        Input::Adr,
        Input::TextFiles,
        Input::LinkTargets,
        Input::Release,
    ],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// A path a relative link names, as the bash tests it: whether it exists, as `-e` finds it, and
/// the bytes of a file an anchor of the link looks into.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolved {
    pub exists: bool,
    pub file: Option<Vec<u8>>,
}

fn check(inputs: &Inputs) -> Vec<Finding> {
    let inactive = adr::named_inactive_paths(&inputs.adr);
    let mut found = Vec::new();
    for (file, text) in &inputs.text_files {
        if !file.ends_with(".md") || inactive.contains(file.as_str()) {
            continue;
        }
        for target in markdown::relative_targets(file, text, markdown::PLACEHOLDER, inputs.fences())
        {
            found.extend(target_finding(inputs, file, text, &target));
        }
    }
    found
}

/// The finding of one link, if its path does not exist or its anchor names nothing there.
fn target_finding(inputs: &Inputs, file: &str, text: &[u8], target: &Target) -> Option<Finding> {
    let finding = |reason, message: String| Finding {
        rule: RULE_ID,
        reason,
        file: file.to_owned(),
        line: Some(target.line),
        message,
    };
    let (path, content) = match &target.path {
        None => (file.to_owned(), Some(text)),
        Some(path) => {
            let resolved = inputs.link_targets.get(path)?;
            if !resolved.exists {
                return Some(finding(
                    "broken",
                    format!("broken relative link -> '{}'", show(&target.target)),
                ));
            }
            (path.clone(), resolved.file.as_deref())
        }
    };
    let fragment = target.fragment.as_deref().filter(|f| !f.is_empty())?;
    let content = content?;
    let exact = inputs.carries_at_least(READABLE_JSON);
    let resolves = markdown::line_anchor_resolves(fragment, content, exact).unwrap_or_else(|| {
        !path.ends_with(".md")
            || markdown::heading_slugs(content, inputs.fences())
                .iter()
                .any(|slug| slug == fragment)
    });
    (!resolves).then(|| {
        finding(
            "anchor",
            format!(
                "link '{}' has no matching anchor '#{}' in {path}",
                show(&target.target),
                show(fragment)
            ),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    fn inputs(files: &[(&str, &str)], targets: &[(&str, bool, Option<&str>)]) -> Inputs {
        let mut inputs = Inputs::default();
        for (path, text) in files {
            inputs
                .text_files
                .insert((*path).to_owned(), text.as_bytes().to_vec());
            if let Some(name) = path.strip_prefix("docs/adr/") {
                inputs.adr.insert(name.to_owned(), text.as_bytes().to_vec());
            }
        }
        for (path, exists, file) in targets {
            let resolved = Resolved {
                exists: *exists,
                file: file.map(|t| t.as_bytes().to_vec()),
            };
            inputs.link_targets.insert((*path).to_owned(), resolved);
        }
        inputs
    }

    fn messages(inputs: &Inputs) -> Vec<String> {
        check(inputs).into_iter().map(|f| f.message).collect()
    }

    const AGENTS: &str = "# Agents\n\n## 3. ADR rules\n";

    #[test]
    fn the_placeholder_is_cat() {
        let readme = "[a](<CAT>-x.md) [b](NNNN-x.md)\n";
        let found = inputs(&[("README.md", readme)], &[("NNNN-x.md", false, None)]);
        assert_eq!(messages(&found), ["broken relative link -> 'NNNN-x.md'"]);
    }

    #[test]
    fn a_superseded_or_rejected_adr_is_not_read_and_one_in_force_is() {
        let link = "[m](missing.md)\n";
        let adr = |slug: &str, status: &str| {
            (
                format!("docs/adr/{}.md", cat_id("SEC", slug)),
                format!("# x\n\n- **Status:** {status}\n\n{link}"),
            )
        };
        let (old, superseded) = adr("old-rule", "⚪ superseded");
        let (gone, rejected) = adr("gone-rule", "🔴 rejected");
        let (kept, accepted) = adr("kept-rule", "🟢 accepted");
        let found = check(&inputs(
            &[(&old, &superseded), (&gone, &rejected), (&kept, &accepted)],
            &[("docs/adr/missing.md", false, None)],
        ));
        let files: Vec<&str> = found.iter().map(|f| f.file.as_str()).collect();
        assert_eq!(files, [kept.as_str()]);
    }

    #[test]
    fn the_path_is_joined_to_the_file_s_directory_unresolved() {
        let text = "[x](../../AGENTS.md#nope)\n";
        let found = inputs(
            &[("docs/guide/a.md", text)],
            &[("docs/guide/../../AGENTS.md", true, Some(AGENTS))],
        );
        assert_eq!(
            messages(&found),
            [
                "link '../../AGENTS.md#nope' has no matching anchor '#nope' in docs/guide/../../AGENTS.md"
            ]
        );
    }

    #[test]
    fn an_anchor_into_a_file_that_is_no_markdown_is_only_checked_as_lines() {
        let found = inputs(
            &[("README.md", "[s](x.sh#main) [t](x.sh#L9)\n")],
            &[("x.sh", true, Some("a\nb\n"))],
        );
        assert_eq!(
            messages(&found),
            ["link 'x.sh#L9' has no matching anchor '#L9' in x.sh"]
        );
    }

    #[test]
    fn the_line_after_the_last_one_is_an_anchor_up_to_v0_13_3_alone() {
        use crate::config::Version;
        let mut tree = inputs(
            &[("README.md", "[s](x.sh#L3)\n")],
            &[("x.sh", true, Some("a\nb\n"))],
        );
        tree.release = Some(Version(0, 11, 0));
        assert!(messages(&tree).is_empty());
        tree.release = Some(READABLE_JSON);
        assert_eq!(
            messages(&tree),
            ["link 'x.sh#L3' has no matching anchor '#L3' in x.sh"]
        );
    }
}
