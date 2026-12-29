# API-toml-minimum-rules-workflows: A project's `nuc.toml` names the minimum `nuc`, the rules turned on, and the workflows that are no gate, `nuc` reads the release from the README, every refusal of `nuc.toml` ends in a key `[config/toml:<reason>]`, and the hooks run on defaults without `nuc.toml`

- **Status:** 🟢 accepted
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** the format of `nuc.toml`, how `nuc` loads it and the README's `Template release` line, every rule's default state, how `nuc hook` reads both, the refusals of `src/config.rs` and of a `nuc.toml` that cannot be read at all, their message on the standard error of every command that reads the file, `nuc check`, `nuc hook`, `nuc gate`, `nuc sense`, `nuc branch`, and `nuc upgrade`, the keys `config/toml:<reason>` in the list of keys kept beside the contract's test, the key `not_gates` of `nuc.toml` and how `nuc` reads it, the rule `github/check-lists` where it reads `not_gates`, and the tests that assert them

## Context

This record couples each project to `nuc` by the `nuc.toml` its template release ships.
API-floor-at-v0-16-0 decides which releases `nuc` knows and as which it checks a tree. The template
keeps the rules (*Non-Goals*). A binary that is too old fails closed, and without one a shim guards
`main` alone (G-5). Nothing passes when it could not decide (Q-1). A rule ID stays stable (G-6). A
derived project gets the findings of the bash checks of the last runner of v0.15.0 (G-1). A new
check ships off, and only a template release turns it on (Q-6).

**The hooks.** `nuc hook` runs without `nuc.toml`, on defaults, so that the template's hook
self-test and every fixture without `nuc.toml` keep working as the bash hooks did. At first every
`hook/` rule was on there. API-hook-fixups-v0-14-2 adds a `hook/` rule that no bash hook has,
`hook/push-fixups`. On defaults it would be on wherever `nuc.toml` is missing. A repository that
runs the shims without `nuc.toml` would then refuse a push after an update of `nuc` alone, against
Q-6. The maintainer decided on 2026-12-16 that such a rule ships off and refuses only where
`nuc.toml` lists it.

**The keys of a refusal.** `nuc` reads `minimum` first and refuses as too old. It refuses a
`nuc.toml` that is unreadable or turns on a rule it does not know. `nuc check`, `nuc sense`, and
`nuc branch` refuse a tree without one as well. Each refusal writes one line on the standard error.
Every command that reads `nuc.toml` writes the same refusal. `nuc gate` mostly writes it as the
failure of a check that cannot run for it. API-command-line-explains-clauses gives every finding a
key and says nothing of a key for a refusal. The shims end each refusal of their own in a key
(API-pre-push-names-uncommitted-paths). The template's self-test of the hooks asserts each refusal
by its exit code and its key, never by its wording. A hook with a `nuc` older than the minimum is
one of its cases. Without a key it could assert only the wording, which a release of `nuc` may
change.

**The workflows that are no gate.** The template's last runner named each workflow that publishes
rather than checks, such as a release or a benchmark, on a line `# Not a gate:` of
`scripts/check-all.sh`. `github/check-lists` read those lines. Template release v0.15.0 ships no
runner, and the lines went with it. `github/check-lists` then failed each job of a release or a
scheduled workflow with `[github/check-lists:direct]` or `:inline`. The notes of v0.15.0 told a
project with such a workflow to turn the rule off, and with it the check of the required checks.
NUC reported the gap on issue #203. This repository has four such workflows: `benchmark.yml`,
`release.yml`, `release-test.yml`, and `parity-and-platforms.yml`. The runner's other mark,
`# On instruction:`, named a script the runner did not run. Without the runner, a check runs only
where `nuc.toml` declares it (API-gate-runs-lists-per-release). The maintainer decided on
2026-12-25: a list of paths in `nuc.toml`, and no successor for `# On instruction:`.

## Decision

We will have `nuc.toml` name the minimum `nuc`, the rules on, and the workflows that are no gate,
and key its refusals; only `nuc hook` runs without it.

1. **`nuc.toml`** lies at the root of the repository. It holds the minimum version of `nuc` and the
   list of rule IDs turned on. The template release ships it.
2. **Default.** A rule is off until the `nuc.toml` of a template release lists its ID. An update of
   `nuc` alone turns nothing on.
3. **Fail closed.** `nuc` must stop with a non-zero exit and a message naming how to install or
   update it in each of these cases:
   - `nuc.toml` is missing or unreadable;
   - its minimum version is above the running one;
   - it lists a rule ID this `nuc` does not know.

   The shim decides a missing binary, as clause 5 says.
4. **Template release.** `nuc` reads the first `Template release` line of `README.md`, as the rule
   `docs/template-release` reads it. `nuc.toml` does not repeat it. The value is a `vX.Y.Z` tag at
   its start, or `unreleased`.
5. **Hooks.** `nuc hook` departs from the clauses above in these points only, stated here and
   nowhere else:
   - **Without `nuc.toml`:** there is no minimum, and clause 3 does not refuse the missing file.
     Every `hook/` rule that ports a bash hook is on, and clause 2 does not keep it off. These
     are the ten rules of `nuc` 0.3.1.
   - **A `hook/` rule added later** ships off, as clause 2 decides for every rule. It runs only
     where `nuc.toml` lists it, with or without a release line. `hook/push-fixups` is one.
   - **With `nuc.toml`:** clause 3 holds in full. An unreadable file, a minimum above the running
     `nuc`, and an unknown rule ID each exit 2. Its list governs the `hook/` rules.
   - **The release:** API-floor-at-v0-16-0 §5 does not hold for a hook. Where the README or its
     release line is missing or names no release, a hook decides as the newest release `nuc`
     knows.
   - **The README read.** A hook reads the README where a `hook/` rule turned on needs the release
     to decide. No `hook/` rule needs it (API-hook-fixups-v0-14-2 §6). The floor reads it in each
     hook that decides, before any rule decides (API-floor-at-v0-16-0 §1). A hook once also read it
     in a tree with `nuc.toml` and no runner, to learn whether its release ships a runner. Every
     tree above the floor ships none, so that reading decides no tree. A hook reads the README for
     nothing else.
   - Where a hook cannot read the README, it exits 2 (Q-12). Such a README has a link that leads
     outside the repository, a NUL byte, or a read that fails.
   - A hook decided a release before v0.14.2 as v0.14.2. Such a tree is below the floor now, and
     the hook refuses it (API-floor-at-v0-16-0 §1). Apart from the floor and a README it cannot
     read, a hook refuses nothing for the release. The rule `docs/template-release` gates the line.
   - The release a hook decides as is the release each clause of the hook contract names.
   - The reference shims of API-pre-push-names-uncommitted-paths decide a missing binary, as that
     ADR says.
6. **The key of a refusal.** Every refusal any command of `nuc` reports while it reads `nuc.toml`
   ends in a space and a key `[config/toml:<reason>]`. The reasons are these:
   - `missing`: `nuc check`, `nuc sense`, or `nuc branch` finds no `nuc.toml` at the root of the
     repository;
   - `unreadable`: the file cannot be read as text, or it is not the subset of TOML that
     API-command-line-explains-clauses §1 decides;
   - `old`: its `minimum` is above the running version;
   - `unknown`: it turns on a rule this `nuc` does not know.
7. **Every command.** The key ends the refusal in each command that reads `nuc.toml`: `nuc check`,
   `nuc hook`, `nuc gate`, `nuc sense`, `nuc branch`, and `nuc upgrade`.
8. **The same line.** The refusal stays one line on the standard error, its message unchanged
   before the key. The run exits as API-command-line-explains-clauses decides for the command.
   `nuc gate` exits as API-gate-runs-lists-per-release decides.
9. **The area.** `config/toml` is no rule. No `nuc.toml` can turn it off, and `nuc explain` does not
   take it. No JSON or SARIF output carries it, since a run that refuses writes none.
10. **Stable.** The four keys stand in the list of keys beside the contract's test and stay there,
    as a key of a finding does. A reason is added with the cause it names.
11. **The key `not_gates`.** `not_gates` is a key at the top of `nuc.toml`. Its value is an array
    of strings, each the path of a workflow from the root of the repository, such as
    `".github/workflows/release.yml"`.
    - A missing key is an empty list.
    - `nuc` reads the array as it reads `rules`. A value of another form, or the key set twice,
      makes `nuc.toml` unreadable, with the line and the reason, as clause 6 decides for every key.
    - A `nuc` before 0.13.0 refuses the key as unknown. A project that sets it sets a `minimum` of
      0.13.0 or later.
12. **The rule.** On a tree held to the list `nuc` carries, `github/check-lists` reads
    `not_gates` in place of the `# Not a gate:` lines.
    - Each entry is checked as a `# Not a gate:` line was. An entry that names
      `.github/workflows/checks.yml` fails with the reason `gate`. One that names no file directly
      under `.github/workflows/`, by the form `.github/workflows/<name>.yml` or `.yaml`, fails with
      the reason `nonworkflow`. The location of such a finding is `nuc.toml`.
    - A workflow the list names is not held to run the list. Its jobs are neither `direct` nor
      `inline`.
    - Each other finding of the rule stays as it is, the required checks among them.
    - The rule reads no other `nuc.toml` than the one `nuc check` reads. A file that `nuc check`
      refuses stops it before any rule runs, this one included.
13. **A tree with the runner.** Where a tree is read by its runner, its `# Not a gate:` lines
    decide, and an entry of `not_gates` fails with the reason `runner`, at `nuc.toml`. Such a tree
    is below the floor, and `nuc` refuses it (API-floor-at-v0-16-0 §1). So this clause decides no
    tree.
14. **On instruction.** `nuc` has no successor for `# On instruction:`. A script that runs on
    instruction is one that no `[[check]]` of `nuc.toml` declares.

**Out of scope:**

- the field names and the rest of the format of `nuc.toml`, which
  API-command-line-explains-clauses decides;
- options a rule may take;
- the releases `nuc` knows, the floor, and as which release a rule checks a tree, which
  API-floor-at-v0-16-0 decides;
- the shims themselves, which API-pre-push-names-uncommitted-paths decides;
- how `nuc upgrade` moves a project between releases, and the earliest release it takes up from,
  which API-upgrade-merges-rules-and-setup decides (G-4);
- the `nuc.toml` of the release `nuc upgrade` takes up, which it refuses in a key of its own
  (API-upgrade-merges-rules-and-setup);
- other refusals with exit 2, such as an unreadable file of the tree other than `nuc.toml`, a
  repository git cannot read, or an unknown command;
- the wording of the messages before the key;
- what `nuc upgrade` does with the `# Not a gate:` lines of a project's runner. A take-up moved
  them by hand, and a tree with the runner is below the floor;
- the workflows of the template and of derived projects, which their own ADRs decide;
- how the scripts a workflow which is no gate runs are held, which
  API-check-lists-hold-every-gate decides.

## Latitude

None.

## Alternatives considered

- **A hook reads the README only where a `hook/` rule turned on needs the release** — what was
  decided until 2026-12-22. A tree without a runner then passed a hook without its check only where
  the README named a release that ships a runner, so the hook had to read it there too.
- **Every `hook/` rule on without `nuc.toml`** — what was decided on 2026-12-13. A `hook/` rule
  that no bash hook has would turn on with an update of `nuc` alone, against Q-6.
- **Turn the new rule on without `nuc.toml` only from a template release that lists it** — the
  release line would stand in for `nuc.toml`. But a tree without `nuc.toml` carries no list to
  read, and `nuc` would keep a table from release to rules, which the non-goals exclude.
- **No refusal by the hooks below the floor** — what clause 5 decided until the floor at v0.16.0.
  A hook refuses or passes a commit, and a refusal there blocks the project's work. But the hooks
  fail closed on a tree `nuc` cannot decide, as API-floor-at-v0-16-0 §1 decides.
- **The template release in `nuc.toml` as well** — easier to parse. But two statements of one fact
  in the same repository are free to drift apart.
- **A table in `nuc` from template release to the rules turned on** — the tool would decide which
  rules hold, which the non-goals exclude.
- **New rules on by default** — a tool update could turn a green project red, against Q-6.
- **The hooks under the same clauses as every command** — the first coupling of the versions,
  decided on 2026-10-31. Every project and every fixture without `nuc.toml` would refuse every
  commit.
- **No key; the template asserts the wording.** The template's self-test would break on every
  rewording of a message of `nuc`, and its normalization's map would have to spare these lines.
- **One key per key of the file, such as `config/minimum:old` and `config/rules:unknown`.** It
  names the line at fault. But the reasons already say which, and the shims' keys show one ID per
  source with several reasons.
- **Every refusal of `nuc` keyed.** It would key the refusals of I/O and git as well, whose
  causes have no fixed list yet. The refusals of `nuc.toml` are those a template release causes
  and a test asserts.
- **A clause for the key in the contract of the command line, API-command-line-explains-clauses.**
  It would restate a large ADR for one clause that contradicts none of it.
- **The key in `nuc check` and `nuc hook` alone, with exit 2 for both** — what
  an earlier ADR decided, whose decision this ADR carries. The commands that came later
  write the same refusal. A key in some of them would make a sensor's or a branch script's caller
  assert the wording again.
- **Exit 2 for every command, the gate's included.** `nuc gate` reports a check that cannot run as
  a failure of that check and runs the others. Exit 2 would stop the run at the first such check.
- **A line `# Not a gate` in the head of the workflow itself** — the mark stands in the file it
  frees. But a change to the workflow could then free it from the gate in the same diff, out of
  sight of `nuc.toml`, which the reviewer reads as part of the gate
  (SEC-gate-jobs-split-declared-checks).
- **A table `[[workflow]]` with `path` and `gate = false`** — open to more keys per workflow. But
  no second key is asked for, and a list of paths says the same in less syntax.
- **Tell a workflow that is no gate by its triggers**, such as one without `pull_request` — no
  declaration at all. But the rule reads no `on:` (SEC-gate-jobs-split-declared-checks), and a
  workflow that only `workflow_dispatch` triggers may still be a gate.
- **Turn the rule off in each such project**, as the notes of v0.15.0 asked until `nuc` 0.13.0 —
  no change in `nuc`. But the check of the required checks goes with it.
- **Read the key on every tree, the runner's too** — one reading. But on a tree with the runner the
  bash did not read it, and the rule would no longer agree with the bash there.
- **Pass the key over in silence on a tree with the runner** — no finding. But a project would see
  its list read on one release and not on the next, and could not tell why.
- **A key for the scripts that run on instruction** — the mark of the runner kept. But without the
  runner nothing reads it: a script runs only where `nuc.toml` declares it.

## Sources / Prior art

- API-hook-fixups-v0-14-2, the first `hook/` rule added after the port of the bash hooks.
- [NUC-releases-are-semver-tags](NUC-releases-are-semver-tags.md): the `Template release` line.
- [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html): comparing the running version with the
  minimum.
- The `nuc.toml` of template release v0.12.0, which lists `docs/adr-numbering`,
  `docs/inherited-adrs`, and `docs/no-draft-on-main`, as its tag holds it. The `nuc.toml` of
  v0.13.0 and later lists none of them.
- ESLint and Clippy, from memory and not checked here: both keep a rule's ID stable and gate
  changed behaviour behind configuration. Here the carried release plays that part.
- API-pre-push-names-uncommitted-paths: the keys of the shims' own refusals,
  `[shim/<hook>:<reason>]`, the form the keys of clause 6 follow.
- The template's plan of its hooks' switch, `docs/plan/hooks-run-nuc/` in `hivevm/nuc`, whose
  self-test asserts a hook with a `nuc` too old by its key.
- The notes of template release v0.15.0, *What a project acts on beyond the steps*:
  <https://github.com/hivevm/nuc/releases/tag/v0.15.0>, read on 2026-12-25.
- NUC's report of the gap on issue #203, comment 8053264453, and the maintainer's answers of
  2026-12-25.
- This repository's `scripts/check-all.sh` at a50f751c: four `# Not a gate:` lines and four
  `# On instruction:` lines.

## Consequences

- Positive: which checks hold stays the template's decision, carried by its release (Q-6). Every
  case in which `nuc` cannot know what to check stops it (G-5, Q-1). The release is stated once.
- Negative / trade-offs: three rules, `docs/adr-numbering`, `docs/inherited-adrs`, and
  `docs/no-draft-on-main`, report nothing on any release `nuc` decides. The bash of v0.9.0 dropped
  their checks with the numbered record. The `nuc.toml` of v0.12.0 listed them, and none from
  v0.13.0 on does. Their IDs stay known only so that a rule ID stays stable (G-6). Whether they go
  is the maintainer's to decide, not this ADR's.
- Negative / trade-offs: the hooks and the checks read `nuc.toml` differently, and a hook runs on a
  tree `nuc check` refuses. `nuc` parses one line of a Markdown file. A project can edit its own
  `nuc.toml` and turn a rule off.
- Positive: a `hook/` rule added after the port of the bash hooks reaches a project only through
  its `nuc.toml`, as every other new rule does (Q-6).
- Negative / trade-offs: without `nuc.toml` the hooks run two kinds of `hook/` rule, those on by
  default and those off. The kind is fixed per rule and named in its ADR.
- Positive: every refusal a template release can cause in a hook, of the shim and of `nuc.toml`,
  ends in a key, so a test of the hooks asserts none of them by its wording.
- Positive: a reader of a refusal tells a too old `nuc` from an unreadable file without parsing
  the message.
- Negative: the refusals of I/O and of git, in a hook and in a check, stay without a key.
- Negative: four more keys that stay once listed.
- Positive: a project with a release or a scheduled workflow keeps `github/check-lists` on, and
  with it the check of the required checks (Q-1).
- Positive: the declaration stands in `nuc.toml`, which the reviewer reads as part of the gate.
- Negative: a project that sets `not_gates` needs `nuc` 0.13.0, and a `nuc` before it refuses the
  file.
- Negative: `github/check-lists` reads `nuc.toml`, one input more, and each of its tests needs one.
- Follow-ups: keys for the other refusals with exit 2, once a test needs them.

## Enforcement

Tests in `tests/check.rs` cite this ADR and run `nuc check` on fixtures. Each checks that it exits
non-zero with the message (`a_missing_nuc_toml_refuses`, `an_unreadable_nuc_toml_refuses`,
`a_higher_minimum_refuses_and_names_how_to_update`,
`an_unknown_rule_id_refuses_and_names_how_to_update`):

- `nuc.toml` missing;
- `nuc.toml` unreadable;
- a higher minimum;
- an unknown rule ID.

One with a rule known to `nuc` but not listed checks that the rule reports nothing
(`a_known_rule_that_is_not_listed_reports_nothing`).

Others, in `tests/hooks.rs`, run `nuc hook` and check each of the following:

- without `nuc.toml` and without a release line, it decides as the newest release with every
  `hook/` rule on that ports a bash hook
  (`without_nuc_toml_every_hook_rule_that_ports_a_bash_hook_is_on`);
- without `nuc.toml`, `hook/push-fixups` refuses nothing, and with a `nuc.toml` that lists it, it
  refuses (`the_rule_refuses_only_where_nuc_toml_lists_it`);
- with a `nuc.toml` listing no `hook/` rule, it exits 0
  (`with_nuc_toml_its_list_governs_the_hook_rules`);
- with an unreadable `nuc.toml`, a higher minimum, and an unknown rule ID, it exits 2
  (`a_nuc_toml_that_cannot_be_held_is_not_decided`,
  `nuc_check_and_nuc_hook_refuse_an_unknown_id_alike`);
- `hook/push-fixups` refuses a fixup on a tree of v0.16.0 as on one of v0.17.0, and without a
  release line (`the_rule_refuses_on_every_release_and_without_a_release_line`).

On the keys of a refusal:

- `tests/contract.rs` holds that each of the four refusals exits 2 and ends in its key on the
  standard error. A `nuc.toml` that is no UTF-8 text or no file refuses as unreadable. The keys
  stand in `tests/contract.rule-keys`. It cites this ADR.
- `tests/contract.rs` holds that a `[[check]]` table no `nuc` reads refuses as unreadable in
  `nuc check`, `nuc hook`, `nuc sense`, `nuc upgrade`, and `nuc gate`. It holds that `nuc gate`
  fails each check on a `nuc.toml` that turns on an unknown rule. Both cite this ADR. It holds too
  that `nuc sense` and `nuc branch` end each of the four refusals in its key, in a test that cites
  this ADR.
- `tests/hooks.rs` holds that a hook with a `nuc` older than the minimum refuses in
  `[config/toml:old]` (`every_shim_stops_with_a_nuc_too_old`). It cites this ADR.

On `not_gates`:

- The unit tests of `src/rules/github_check_lists.rs` cite this ADR. They check a workflow
  without a gate step on a tree held to the list. It fails `direct` or `inline` where `not_gates`
  does not name it, and passes where it does. An entry that names `checks.yml` fails `gate`, and one
  that names no workflow fails `nonworkflow`, each at `nuc.toml`. The required checks are still
  compared where the key names every other workflow (`the_workflows_nuc_toml_names_are_no_gate`,
  `the_lists_that_disagree_end_in_their_keys`).
- The unit tests of `src/config.rs` cite it too. They check that an array of strings reads, and
  that a missing key reads as an empty list. A value of another form and a key set twice are
  refused with their line
  (`the_workflows_that_are_no_gate_read_as_rules_does_and_default_to_none`).
