//! The rules: one module each, with one rule ID, unique across the crate (G-6,
//! ARCH-rules-hooks-plans-with-findings). A rule is a pure function from the [`Inputs`] the shell
//! gathered to its outcome: its findings, a refusal of its own, and notes for the summary.

use crate::config::Version;
use crate::finding::Finding;

pub mod boundary_core;
pub mod budget_list;
pub mod budget_size;
pub mod checks_declared;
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
    /// Whether the tree is checked as the bash check of `release` or of a later one.
    pub fn carries_at_least(&self, release: Version) -> bool {
        self.release.is_none_or(|carried| carried >= release)
    }

    /// How the bash of the tree's release reads the fenced code of a Markdown file.
    pub fn fences(&self) -> crate::markdown::Fences {
        crate::markdown::Fences::nested(self.carries_at_least(NESTED_FENCES))
    }
}

/// The template releases at which a ported bash check changed, the earliest first: a rule checks
/// a tree as the latest of them at or before the release it carries. The first is the earliest
/// release `nuc` decides, v0.11.0, which checks as v0.10.0 did
/// (API-releases-decided-new-hooks-off).
pub const RELEASES: &[Version] = &[
    Version(0, 11, 0),
    HOOK_PINS,
    ONE_LINE_STEPS,
    CHECK_TABLES,
    HOST_ADAPTERS,
    CORE_NEEDS_NO_HOST,
    LOCKED_NUC,
    READABLE_JSON,
    ANY_JOB_NAME,
    NESTED_FENCES,
];

/// The earliest release `nuc` decides, the first of [`RELEASES`]: the checks, the sensors, and
/// the gate decide no tree before it (API-releases-decided-new-hooks-off §5).
pub const EARLIEST: Version = RELEASES[0];

/// The release from which a hook the blob list `.githooks/nuc.blobs` pins is another repository's
/// file, held by its pin, and no text file of the tree a rule reads (NUC-hooks-run-nuc §2): the
/// bash's collect_text_files leaves it out, which `docs/adr-refs`, `docs/section-refs`, and
/// `docs/opens-no-issue` read, while the functions of those rules stay as they were.
pub const HOOK_PINS: Version = Version(0, 12, 0);

/// The release from which `docs/check-lists` counts a step as running a script only on a one-line
/// `run: bash scripts/<name>.sh`, and says so in the findings `inline`, `extra`, and `orphan`.
pub const ONE_LINE_STEPS: Version = Version(0, 12, 2);

/// The release from which every check of `scripts/` whose text holds a rule key has a table of its
/// cases that its self-test reads (`docs/check-tables`), a citation of a superseded or rejected ADR
/// outside the record names its successor (`docs/adr-refs`), and `and` joins the identifiers of a
/// `Verifies:` marker, which stands on one line (`traceability/citations`, `traceability/coverage`,
/// and `traceability/sensor-tests`).
pub const CHECK_TABLES: Version = Version(0, 13, 0);

/// The release from which a host's adapter holds its scripts in a subdirectory of `scripts/host/`,
/// whose checks `docs/check-tables` holds as those of `scripts/`, and which the runner finds by
/// their names (`docs/check-lists`), and whose scripts the rules hold as those of `scripts/`: a
/// sensor has its self-test beside it (`traceability/sensor-tests`), and a script its executable
/// bit (`shell/mode`). The adapter's check reads its CI, its required checks, and its files under
/// `.github/`, which `docs/check-lists`, `docs/template-identity`, and `docs/opens-no-issue` no
/// longer read. The same release brought the budget of the rule text (`budget/list`,
/// `budget/size`) and the boundary of the core scripts (`boundary/core`), whose rules report from
/// it. It moved the action references sensor into the GitHub adapter, which `gate::PORTED` reads
/// as the end of that sensor's entry at `scripts/`.
pub const HOST_ADAPTERS: Version = Version(0, 13, 1);

/// The release from which the finding `cli` of `boundary/core` says that a core script needs no
/// host, where v0.13.1 says that it needs git and bash only.
pub const CORE_NEEDS_NO_HOST: Version = Version(0, 13, 2);

/// The release from which `devcontainer/nuc` holds the version the lock pins for the Feature of
/// `nuc` against the minimum of `nuc.toml`.
pub const LOCKED_NUC: Version = Version(0, 13, 3);

/// The release from which a file of the Dev Container that is no object of JSON is a finding of
/// its own, and the rules that read it say nothing (`devcontainer/*`); an anchor past the last
/// line of a file is a finding (`docs/links`); an identifier fails at most once a line
/// (`docs/adr-refs`); and the words of the rule text are counted by bytes (`budget/size`).
pub const READABLE_JSON: Version = Version(0, 14, 0);

/// The release from which `github/check-lists` sees a job by any name GitHub allows, with a comment
/// after its colon or without, and ends the jobs at the next key of the top level.
pub const ANY_JOB_NAME: Version = Version(0, 14, 1);

/// The release from which fenced code is read as Markdown reads it, one opened in a block quote
/// after the marks of the quote and no further than it (`docs/links`, `docs/section-refs`,
/// `docs/adr-link-targets`, and `docs/prose-width`), a heading inside a fence has no anchor, and an
/// exemption counts in the section Enforcement alone (`traceability/coverage`); and a sensor has
/// its self-test, no longer run before it (`traceability/sensor-tests`).
pub const NESTED_FENCES: Version = Version(0, 14, 2);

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
    /// The workflows, `scripts/check-all.sh`, the scripts under `scripts/`, and from v0.13.1 on
    /// those of each host's subdirectory with their headers.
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
    /// From v0.13.1 on, `scripts/budget.txt` and the items of the rule text the budget check
    /// counts.
    Budget,
    /// From v0.13.1 on, the core scripts the boundary check reads, with their bytes.
    CoreScripts,
    /// Whether `.vscode/` is a directory, and `.vscode/settings.json`.
    VscodeSettings,
}

/// One rule: its ID, the reason `nuc explain` gives, what it reads, and the check.
pub struct Rule {
    pub id: &'static str,
    /// The reasons its findings carry, each with the ID the key `<id>:<reason>` of a line
    /// (API-command-line-with-branch); a finding with another is refused.
    pub reasons: &'static [&'static str],
    pub explain: &'static str,
    /// The inputs the check reads; the shell reads only those a rule turned on needs.
    pub reads: &'static [Input],
    /// The template release the rule reports from: [`EARLIEST`], or the later release whose bash
    /// script first has its check. Its check reports nothing on a tree before it, and `nuc gate`
    /// names it for a script of that release on (API-gate-reads-closed-runner-forms §4).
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
    /// no list holds (API-command-line-with-branch). Each ends the run not decided (Q-1).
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
    checks_declared::RULE,
];

/// The rules of `nuc` that port no bash check of the template, which neither the table of
/// releases nor the parity harness holds: the rule of the fourth list
/// (SEC-gate-runs-declared-commands §8).
pub const OWN: &[&str] = &[checks_declared::RULE_ID];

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
