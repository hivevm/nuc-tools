//! The rules: one module each, with one rule ID, unique across the crate (G-6,
//! ARCH-rules-hooks-plans-with-findings). A rule is a pure function from the [`Inputs`] the shell
//! gathered to its outcome: its findings, a refusal of its own, and notes for the summary.

use crate::config::Version;
use crate::finding::Finding;

pub mod boundary_core;
pub mod budget_list;
pub mod budget_size;
pub mod checks_declared;
pub mod comments_width;
pub mod devcontainer_definition;
pub mod devcontainer_git_settings;
pub mod devcontainer_lock;
pub mod devcontainer_mount_path;
pub mod devcontainer_nuc;
pub mod devcontainer_settings;
pub mod devcontainer_socket;
pub mod docs_adr_header;
pub mod docs_adr_identifiers;
pub mod docs_adr_index;
pub mod docs_adr_link_targets;
pub mod docs_adr_numbering;
pub mod docs_adr_refs;
pub mod docs_adr_supersessions;
pub mod docs_base_blobs;
pub mod docs_check_lists;
pub mod docs_check_tables;
pub mod docs_inherited_adrs;
pub mod docs_links;
pub mod docs_no_draft_on_main;
pub mod docs_opens_no_issue;
pub mod docs_project_layout;
pub mod docs_prose_width;
pub mod docs_section_refs;
pub mod docs_skill_pointers;
pub mod docs_template_identity;
pub mod docs_template_release;
pub mod github_check_lists;
pub mod github_opens_no_issue;
pub mod github_template_identity;
pub mod hooks_pin;
pub mod hooks_toml;
pub mod shell_mode;
pub mod traceability_citations;
pub mod traceability_coverage;
pub mod traceability_criteria;
pub mod traceability_sensor_tests;

/// What the shell reads from the repository for the rules, before any of them runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inputs {
    /// The text of `README.md` at the root, if the file exists.
    pub readme: Option<String>,
    /// The text of `CONTRIBUTING.md` at the root, if the file exists: it holds the required checks
    /// and the Project Layout.
    pub contributing: Option<String>,
    /// The files of `docs/adr/` the bash reads, by name: the ADRs, the index, and the template.
    pub adr: crate::adr::Dir,
    /// Each file a row of the index links, by its target as the row writes it: its bytes when
    /// it is a file, as `-f` finds it, or none.
    pub adr_targets: std::collections::BTreeMap<String, Option<Vec<u8>>>,
    /// Every text file of the repository by its path, as the bash lists them: the files git
    /// lists as tracked or new and not ignored that are files, have a line, and hold no NUL byte.
    pub text_files: std::collections::BTreeMap<String, Vec<u8>>,
    /// Each path a relative link of a Markdown file names, joined to the file's directory as
    /// text, resolved.
    pub link_targets: std::collections::BTreeMap<String, docs_links::Resolved>,
    /// The bytes of `AGENTS.md` at the root, if it is a file.
    pub agents: Option<Vec<u8>>,
    /// The template release the tree carries, for a rule whose bash check changed between
    /// releases; none for `unreleased`, which is checked as the newest release this `nuc` knows.
    pub release: Option<Version>,
    /// The release of the list `nuc` carries that the tree is held to, as `gate::lists::held_to`
    /// reads the README and whether `scripts/check-all.sh` is a file, as `-f` finds it; none where
    /// the tree is read as its bash reads it. The shell always gives it.
    pub held: Option<Version>,
    /// The files of the check lists.
    pub check_lists: crate::check_lists::CheckLists,
    /// The checks, their tables, and their self-tests, as `docs/check-tables` reads them.
    pub check_tables: docs_check_tables::Checks,
    /// What the paths of the Project Layout name, and the top-level parts of the tree.
    pub layout: docs_project_layout::Layout,
    /// The skills and their pointers.
    pub skills: docs_skill_pointers::Skills,
    /// Whether `TEMPLATE-SETUP.md` is a file: the setup still runs.
    pub setup_file: bool,
    /// The files check 13 reads for the template's placeholders, by path, each that is a file.
    pub identity: std::collections::BTreeMap<String, Vec<u8>>,
    /// The text files that git's attributes mark `linguist-generated`, as `set` or `true`.
    pub generated: std::collections::BTreeSet<String>,
    /// The ADR files the first-parent history deleted, as `docs/adr-identifiers` reads them.
    pub history: docs_adr_identifiers::History,
    /// The blobs of the base and the list of them, as `docs/base-blobs` reads them.
    pub base: docs_base_blobs::Base,
    /// The bytes of `docs/SPECIFICATION.md`, if it is a file.
    pub specification: Option<Vec<u8>>,
    /// Every file that may carry a `Verifies:` marker, by its path, as the bash's traceability
    /// check reads them: listed by git as tracked or new and not ignored, a file, not Markdown,
    /// not binary to `grep -I`, and holding the marker.
    pub markers: std::collections::BTreeMap<String, Vec<u8>>,
    /// The sensors and their self-tests, as `traceability/sensor-tests` reads them.
    pub sensors: traceability_sensor_tests::Sensors,
    /// `README.md` at the merge base of `HEAD` with `origin/main`, else with `main`, empty where
    /// that commit has none; none where neither has a merge base with `HEAD`.
    pub release_base: Option<Vec<u8>>,
    /// The rule keys the header of `scripts/check-docs.sh` lists, with the old keys it names for
    /// them; none where the tree has no such file.
    pub rule_keys: Option<std::collections::BTreeSet<String>>,
    /// The index entries of the scripts `shell/mode` holds, as `git ls-files -s` lists them.
    pub index_modes: Vec<shell_mode::IndexEntry>,
    /// The blob list of the hooks and the blob of each hook, as `scripts/check-hooks.sh` reads
    /// them.
    pub hooks: crate::pin::Hooks,
    /// `nuc.toml` as `nuc` read it for the run. The shell always gives it, since `nuc check`
    /// refuses a tree without one before any rule runs: none occurs only in unit tests.
    pub toml: Option<crate::config::Config>,
    /// The Dev Container's files, as `scripts/check-devcontainer.sh` reads them.
    pub devcontainer: crate::devcontainer::Devcontainer,
    /// The list of the budget and the items of the rule text, as `scripts/check-budget.sh` reads
    /// them.
    pub budget: crate::budget::Budget,
    /// The core scripts by their paths, each with its bytes, as `scripts/check-boundary.sh` lists
    /// and reads them.
    pub core_scripts: Vec<(String, Vec<u8>)>,
}

pub use crate::bash::read_lines;

impl Inputs {
    /// Whether the tree is checked as the bash check of `release` or of a later one: `unreleased`
    /// is checked as the newest.
    pub fn carries_at_least(&self, release: Version) -> bool {
        self.release.is_none_or(|carried| carried >= release)
    }

    /// Whether a rule that read the runner or the scripts reads what takes their place: on a tree
    /// held to a list `nuc` carries (API-rules-read-list-without-scripts §1), `unreleased` without
    /// the runner among them, as `nuc gate` runs it. A tree with the runner is read as its bash
    /// reads it.
    pub fn held_to_list(&self) -> bool {
        self.held.is_some()
    }
}

/// The list a tree of `release`, `unreleased` for none, is held to, `runner` where the runner lies
/// in it: the state a test of a rule gives its tree, read as the shell reads it.
#[cfg(test)]
pub(crate) fn held_of(release: Option<Version>, runner: bool) -> Option<Version> {
    let placed = release.map_or(
        crate::placement::Placed::Unreleased,
        crate::placement::Placed::At,
    );
    crate::gate::lists::held_to(&placed, runner).map(|list| list.release)
}

/// v0.14.4: `docs/adr-refs` fails a sentence of a proposed ADR that cites another and holds the
/// word proposed or accepted.
pub const STATUS_WORDS: Version = Version(0, 14, 4);

/// v0.14.4, the release of [`STATUS_WORDS`]: the split check of `traceability/citations` reads the
/// rest of a line after its last marker, no longer after its first.
pub const LAST_MARKER: Version = STATUS_WORDS;

/// v0.14.5: `github/check-lists` counts a one-line `run: nuc gate --ci` step with three variables
/// in double quotes as a gate job's run of the runner's list.
pub const GATE_CI_STEP: Version = Version(0, 14, 5);

/// v0.15.0: `github/check-lists` refuses a gate step that may be skipped or fail green, and reads
/// a step's script from the start of its line (hivevm/nuc#148).
pub const GATE_STEP_KEYS: Version = Version(0, 15, 0);

/// v0.15.0, the first release that ships no `scripts/` and whose list `nuc` carries: a rule that
/// read the runner reads that list on a tree without it (API-rules-read-list-without-scripts).
/// Which list a tree is held to, `gate::lists::held_to` decides; the tests set this release.
pub const WITHOUT_SCRIPTS: Version = GATE_STEP_KEYS;

/// The template releases at which a ported bash check changed, the earliest first: a rule checks
/// a tree as the latest of them at or before the release it carries. The first is the earliest
/// release `nuc` decides, v0.14.2 (API-releases-from-v0-15-0 §1, §2).
pub const RELEASES: &[Version] = &[
    Version(0, 14, 2),
    STATUS_WORDS,
    GATE_CI_STEP,
    GATE_STEP_KEYS,
];

/// The earliest release `nuc` decides, the first of `placement::KNOWN`: the checks, the sensors,
/// and the gate decide no tree before it (API-releases-from-v0-15-0 §1). A test holds the first
/// of [`RELEASES`] to it.
pub const EARLIEST: Version = crate::placement::KNOWN[0];

/// The template release a README names on its `Template release` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carried {
    Release(Version),
    Unreleased,
}

/// What the shell reads from the repository for a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// `README.md` at the root.
    Readme,
    /// `CONTRIBUTING.md` at the root.
    Contributing,
    /// The files of `docs/adr/` and the targets of the index.
    Adr,
    /// Every text file of the repository.
    TextFiles,
    /// The paths the relative links of the Markdown files name, resolved.
    LinkTargets,
    /// `AGENTS.md` at the root.
    Agents,
    /// The template release `README.md` names, which the shell refuses when it cannot place it.
    Release,
    /// The workflows, `scripts/check-all.sh`, the scripts under `scripts/`, and those of each
    /// host's subdirectory with their headers.
    CheckLists,
    /// The checks of `scripts/` and of each subdirectory of `scripts/host/`, the tables under
    /// their `fixtures/`, and their self-tests.
    CheckTables,
    /// The paths of the Project Layout, in `CONTRIBUTING.md`, tested, and the tracked top-level
    /// parts.
    Layout,
    /// The skills and their pointers.
    Skills,
    /// Whether `TEMPLATE-SETUP.md` is a file.
    SetupFile,
    /// The files the template's placeholders stand in.
    Identity,
    /// The text files git's attributes mark generated.
    Generated,
    /// The ADR files the first-parent history deleted, as `docs/adr-identifiers` reads them.
    History,
    /// The blobs of the base and the list of them, as `docs/base-blobs` reads them.
    Base,
    /// `docs/SPECIFICATION.md`.
    Specification,
    /// The files that carry a `Verifies:` marker.
    Markers,
    /// The sensors of `scripts/`, their self-tests, and the ADR that decides the checks.
    Sensors,
    /// `README.md` at the merge base with `main`.
    ReleaseBase,
    /// The rule keys of the header of `scripts/check-docs.sh`.
    RuleKeys,
    /// The modes in git's index of the scripts under `scripts/` and the skills.
    IndexModes,
    /// The blob list of the hooks, `.githooks/nuc.blobs`.
    HookList,
    /// The blob git would store for each hook of the five under `.githooks/`.
    HookBlobs,
    /// `nuc.toml` as `nuc` read it.
    Toml,
    /// Whether `.devcontainer/` is a directory, and `.devcontainer/devcontainer.json`.
    Devcontainer,
    /// `.devcontainer/devcontainer-lock.json`.
    DevcontainerLock,
    /// `scripts/budget.txt` and the items of the rule text the budget check
    /// counts.
    Budget,
    /// The core scripts the boundary check reads, with their bytes.
    CoreScripts,
    /// Whether `.vscode/` is a directory, and `.vscode/settings.json`.
    VscodeSettings,
}

/// One rule: its ID, the reason `nuc explain` gives, what it reads, and the check.
pub struct Rule {
    pub id: &'static str,
    /// The reasons its findings carry, each with the ID the key `<id>:<reason>` of a line
    /// (API-command-line-and-check-keys); a finding with another is refused.
    pub reasons: &'static [&'static str],
    pub explain: &'static str,
    /// The inputs the check reads; the shell reads only those a rule turned on needs.
    pub reads: &'static [Input],
    /// The template release the rule reports from: [`EARLIEST`], or the later release whose bash
    /// script first has its check. Its check reports nothing on a tree before it, and `nuc gate`
    /// names it for a script of that release on (API-gate-runs-runner-lists §4).
    pub since: Version,
    pub check: fn(&Inputs) -> Outcome,
}

/// What a rule returns: its findings; a refusal of its own, the reason it cannot decide the tree
/// as its bash check would; and notes for the summary of the run, which are no findings
/// (ARCH-rules-hooks-plans-with-findings).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub findings: Vec<Finding>,
    pub refusal: Option<String>,
    pub notes: Vec<String>,
}

impl Outcome {
    /// Why the outcome of the rule `id`, whose findings carry one of `reasons`, cannot be carried
    /// out: its own refusal; a finding it reports under another rule's ID, which every format
    /// would name wrongly and the SARIF could not place in its list of rules
    /// (API-output-formats-carry-reason); or a finding with a reason it does not declare, whose key
    /// no list holds (API-command-line-and-check-keys). Each ends the run not decided (Q-1).
    pub fn refusal_of(&self, id: &str, reasons: &[&str]) -> Option<String> {
        if let Some(refusal) = &self.refusal {
            return Some(refusal.clone());
        }
        self.findings.iter().find_map(|f| {
            if f.rule != id {
                Some(format!(
                    "{id}: reports a finding under the rule ID '{}', which is not its own — not \
                     decided",
                    f.rule
                ))
            } else if !reasons.contains(&f.reason) {
                Some(format!(
                    "{id}: reports a finding with the reason '{}', which it does not declare — not \
                     decided",
                    f.reason
                ))
            } else {
                None
            }
        })
    }
}

impl From<Vec<Finding>> for Outcome {
    fn from(findings: Vec<Finding>) -> Self {
        Self {
            findings,
            ..Self::default()
        }
    }
}

/// Every rule this `nuc` knows, in the order their findings are reported.
pub const ALL: &[Rule] = &[
    docs_adr_index::RULE,
    docs_adr_numbering::RULE,
    docs_adr_identifiers::RULE,
    docs_adr_header::RULE,
    docs_adr_supersessions::RULE,
    docs_adr_refs::RULE,
    docs_adr_link_targets::RULE,
    docs_links::RULE,
    docs_section_refs::RULE,
    docs_check_lists::RULE,
    docs_check_tables::RULE,
    docs_project_layout::RULE,
    docs_skill_pointers::RULE,
    docs_inherited_adrs::RULE,
    docs_base_blobs::RULE,
    docs_template_identity::RULE,
    docs_prose_width::RULE,
    docs_no_draft_on_main::RULE,
    docs_opens_no_issue::RULE,
    docs_template_release::RULE,
    github_check_lists::RULE,
    github_template_identity::RULE,
    github_opens_no_issue::RULE,
    devcontainer_definition::RULE,
    devcontainer_socket::RULE,
    devcontainer_lock::RULE,
    devcontainer_settings::RULE,
    devcontainer_mount_path::RULE,
    devcontainer_nuc::RULE,
    devcontainer_git_settings::RULE,
    hooks_pin::RULE,
    hooks_toml::RULE,
    shell_mode::RULE,
    traceability_criteria::RULE,
    traceability_citations::RULE,
    traceability_coverage::RULE,
    traceability_sensor_tests::RULE,
    budget_list::RULE,
    budget_size::RULE,
    boundary_core::RULE,
    comments_width::RULE,
    checks_declared::RULE,
];

/// The rules of `nuc` that port no bash check of the template, which neither the table of
/// releases nor the parity harness holds: `comments/width` (API-rule-comments-width), and the
/// rule of the fourth list (SEC-gate-runs-checks-on-files §8).
pub const OWN: &[&str] = &[comments_width::RULE_ID, checks_declared::RULE_ID];

/// The rule with the ID, if this `nuc` knows it.
pub fn find(id: &str) -> Option<&'static Rule> {
    ALL.iter().find(|rule| rule.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outcome_refuses_a_finding_of_another_rule_and_its_own_refusal_comes_first() {
        let finding = |rule| Finding {
            rule,
            reason: "r",
            file: "a.md".to_owned(),
            line: None,
            message: "m".to_owned(),
        };
        let own: Outcome = vec![finding("docs/links")].into();
        assert_eq!(own.refusal_of("docs/links", &["r"]), None);
        assert_eq!(
            own.refusal_of("docs/links", &["s"]).as_deref(),
            Some(
                "docs/links: reports a finding with the reason 'r', which it does not declare — not decided"
            )
        );
        let foreign: Outcome = vec![finding("docs/links"), finding("docs/adr-index")].into();
        assert_eq!(
            foreign.refusal_of("docs/links", &["r"]).as_deref(),
            Some(
                "docs/links: reports a finding under the rule ID 'docs/adr-index', which is not its \
                 own — not decided"
            )
        );
        let refused = Outcome {
            refusal: Some("why".to_owned()),
            ..foreign
        };
        assert_eq!(
            refused.refusal_of("docs/links", &["r"]).as_deref(),
            Some("why")
        );
    }
}
