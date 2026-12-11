# SEC-repository-commands-neutralized-in-submodules: nuc neutralizes the commands a repository's configuration and that of each submodule checked out names for git, and where that changes its answer, takes the side that never passes or is not decided

- **Status:** 🟡 proposed
- **Date:** 2026-12-11
- **Deciders:** Markus Brigl
- **Applies to:** every git call of `src/shell/` that reads the working tree, a diff, or a submodule, or hashes a file, the drivers and flags it neutralizes, the refusals `:filter` and `:submodule`, the status git asks of a checked-out submodule, the reading of the caller's environment for git configuration, and `nuc hook pre-push`'s test of a clean tree
- **Supersedes:** [SEC-repository-commands-neutralized-or-refused](SEC-repository-commands-neutralized-or-refused.md)

## Context

Q-7 asks that `nuc` execute no repository content. G-9 asks that `nuc sense <name>` print the
report of the bash sensor byte for byte, or stop with exit 2 where it cannot decide. Q-1 asks that
a check never pass on input it could not read as the bash does.
[SEC-git-cleared-without-lazy-fetch](SEC-git-cleared-without-lazy-fetch.md) spawns git with a
cleared environment and neutralizes a fixed list of keys by `-c`: "a key that makes a git command
`nuc` uses run another command joins the list". That covers a key with a fixed name. It cannot
cover the commands git runs for a diff, a status, or a hash, since their keys carry a name the
repository chooses:

- a clean or process filter, `filter.<driver>.clean` and `filter.<driver>.process`, which git runs
  for a file whose attributes name the driver, whenever it hashes the file from the working tree;
- a textconv driver, `diff.<driver>.textconv`;
- an external diff, `diff.external` and `diff.<driver>.command`;
- `diff.submodule=diff`, which starts a diff inside a submodule;
- a checked-out submodule, whose status git asks with that submodule's own configuration and
  filters.

`nuc sense` met each of these, and no record decided them first. The review of the sensor
`plain-rules` worked a policy out over four rounds (rounds 2 to 5 of ticket 06 of the spec
`sensors-under-nuc-sense`, 2026-11-19 and 2026-11-20):

- a refusal of every repository with an active filter, which made every repository with LFS
  undecidable;
- rename detection under a neutralized filter, which hashes the raw bytes where the bash's git
  hashes the cleaned ones, and so made `--require` pass where the bash fails;
- a C-quoted path under a filter, which escaped the refusal;
- driver names that were exempted, and a driver named `set`, which `check-attr` cannot tell from a
  bare `filter`;
- a driver configured only in the caller's environment, which `nuc`'s git does not see.

The review of the sensor `binding-adrs` (ticket 05) met the class twice more:
`--ignore-submodules=dirty`, which overrode the repository's own `ignore` setting, and
`diff.submodule`, which started an external diff. The diff that finds the commit setting the date
of `revision-due` ran a textconv driver until `--no-textconv` was added.

Outside `nuc sense`, three calls meet the same class. `nuc check` refuses a hook script under any
filter, since hashing it would run the driver. The rule `docs/base-blobs` of `nuc check` hashes the
`NUC-` files of the record and `AGENTS.md` with `git hash-object`, which runs their filter, so that
the blobs match the bash's. `nuc hook pre-push` asks `git status --porcelain`, which runs every
active filter on a stat-dirty file and asks each submodule's status. The review of this record
found the second; the review of ticket 05 found the third.

Neutralizing a driver keeps it from running, and makes git read the raw bytes where the bash's git
reads what the driver gives. For most paths that changes nothing `nuc` reports: a sensor that never
reads the path, or reads it from a commit, gets the same bytes. For some it does:

- a file of rules under a filter;
- a rename git would pair through the cleaned bytes;
- a file hashed under a filter;
- a stat-dirty file under a filter, which the bash's git hashes through the filter and `nuc`'s
  cannot. Its raw bytes can equal the index while its cleaned bytes do not, as a file committed
  before its filter was set.

There `nuc` cannot know what the bash would have printed.

The ADR this one supersedes kept git out of a checked-out submodule's working tree, and so
`binding-adrs` refused every checked-out submodule where a change ends in the working tree, even a
clean one. The run with no argument then exits 2 on every repository with a checked-out submodule
(`docs/backlog/binding-adrs-reads-submodules.md`). Whether the bash's git lists such a submodule
depends on its status: its commit, its changed files, its untracked files, and those of the
submodules checked out within it. The effective `ignore` setting decides which of these count. It
comes from `.gitmodules`, the configuration, and `diff.ignoreSubmodules`, in an order git keeps.

git hands the keys a call sets with `-c` to the status it runs in a submodule, through
`GIT_CONFIG_PARAMETERS`, which it keeps for a submodule's environment. With git 2.56.1, a diff of
the superproject run with the keys that neutralize a submodule's filter ran no filter there, and the
same diff without them ran it. So git can decide the status as the bash's git does, its `ignore`
settings included, while no filter of the submodule runs. Where a path under a filter of the
submodule is stat-dirty, the neutralized status hashes the raw bytes where the bash's hashes the
cleaned ones, as in the superproject.

The same holds for the drivers of a diff. The bash sensors read hunks from a porcelain
`git diff -U0`, and the commit that set a date from `git log -G`. git runs a textconv driver for
both, even into a pipe, and an external diff for the porcelain diff. A `diff.submodule` of `diff`
in the repository's configuration makes the porcelain diff print the submodule's own hunks, which
`nuc`'s `short` leaves out. `nuc` passes `--no-textconv` and `--no-ext-diff`, so it
compares the raw bytes. The review of this record built a proposed ADR under a textconv driver
where the bash's `plain-rules --require` fails and `nuc`'s passes.

The bash's git sees what the caller's environment configures. `GIT_CONFIG_PARAMETERS` and
`GIT_CONFIG_COUNT` hand on what `git -c` sets, and `GIT_EXTERNAL_DIFF` names an external diff.
`XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`,
`GIT_CONFIG_SYSTEM`, `GIT_CONFIG_NOSYSTEM`, and `GIT_ATTR_SOURCE` move where git reads its
configuration and attributes. `nuc`'s git sees none of them, since the environment is cleared. A
driver configured there runs in neither place for `nuc`, so Q-7 holds. The bash reads the path
through it and `nuc` reads it raw. `nuc` sees its own environment and can tell such a driver.

## Decision

We will neutralize the commands a repository's configuration names for git's diffs, filters, and
submodules, on every call that reaches them. Where neutralizing changes or may change
the answer, `nuc` takes the side that never passes where the command has one. Otherwise it is not
decided, exit 2.

- **Filters:** a driver is active where some entry of the configuration gives it a `clean` or
  `process` command that is not empty. Each call that may hash a file of the working tree gets
  `-c filter.<driver>.process=` and `-c filter.<driver>.required=false` for every active driver,
  or refuses before it hashes. A driver no entry makes active runs nothing and is left as git reads
  it. A driver whose name `-c` cannot carry, one with `=` or not UTF-8, is not decided.
- **A file hashed for its blob:** a check may hash a file of the working tree to compare its blob.
  Where an active filter covers that file, the check is not decided.
- **textconv and external diffs:** every `diff`, `diff-tree`, `log -p`, `log -G`, and `show` that
  produces a patch or compares content carries `--no-textconv` and `--no-ext-diff`.
- **A driver that changes what a diff compares:** the hunks or compared content of a path may
  decide what `nuc` prints. Where the bash's git reads that path through a driver, it is not
  decided, and named. That
  is a textconv driver or a diff command the configuration makes active, `diff.external`, or a
  `diff.submodule` of `diff` or `log` where the change moves a submodule. A driver is active as a
  filter is: an entry gives it a command that is not empty. A bash call reads none where it passes
  `--no-textconv` and `--no-ext-diff` itself, or prints no patch and searches no content. `log -G`
  searches content through a textconv driver, but runs no external diff.
- **diff.submodule:** stays on the list of
  [SEC-git-cleared-without-lazy-fetch](SEC-git-cleared-without-lazy-fetch.md) as `short`.
- **Submodules:** git is asked into a checked-out submodule's working tree only by the status it
  runs there itself. That call carries the keys that neutralize every active filter of the
  repository and of each submodule checked out below it, nested ones included. Each such
  submodule's active filters are read as the repository's, before any call that may ask its status.
  - A tracked path under an active filter of such a submodule counts as the clause on a stat-dirty
    path says. The call then takes the side that never passes, or is not decided, `:filter`.
  - A call that reads the working tree may leave submodules out with `--ignore-submodules=all` where
    the bash's answer does not depend on them. It sets no other `--ignore-submodules`, so that the
    repository's own `ignore` settings decide as they do for the bash's git.
  - A command may refuse a checked-out submodule where this clause does not oblige it to read one.
    A submodule checked out whose path the platform cannot spell takes the side that never passes,
    or is not decided, `:submodule`.
  - A submodule that is not checked out is read as git reads it.
- **A stat-dirty path under a filter:** a tracked path under an active filter counts as changed
  where its stat differs from the index. Its raw bytes do not matter. It counts so too where its
  stat matches but is no older than the index, since git then compares the content. git cannot name
  that path without hashing it, so `nuc` compares the file's modification time with the index's,
  in whole seconds as git compares them. Where git compares finer, that errs toward counting.
- **The side that never passes:** it applies to a path under an active filter whose content or
  pairing decides what `nuc` prints. It applies to a working tree whose cleanness depends on a
  filter or a submodule. `nuc hook pre-push` takes such a tree as not clean and runs the checks. A
  command with no such side is not decided, `:filter` or `:submodule`, and names the path.
- **A wider refusal:** a refusal that reaches further than this decision asks stands, since it never
  passes. `nuc check` refusing a hook under any `filter` value is one.
- **The caller's environment:** `nuc` reads its own environment for git configuration and never
  passes it on. That environment may name a command of the list above that `nuc`'s git would not
  see. Then a command of `nuc` whose answer reads a diff, a filtered file, or a hash of the working
  tree takes the side that never passes. One without that side is not decided. It names one where:
  - `GIT_CONFIG_PARAMETERS` or the `GIT_CONFIG_KEY_<n>` entries give a key under `filter.`,
    `diff.<driver>.textconv`, `diff.<driver>.command`, `diff.external`, or `diff.submodule`;
  - those entries give a `core.attributesFile`, `include.path`, or `includeIf.<condition>.path`
    whose file names such a driver, or a `filter` or `diff` attribute for one;
  - `GIT_EXTERNAL_DIFF` is set;
  - `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM`, `GIT_CONFIG_NOSYSTEM`, or
    `GIT_ATTR_SOURCE` makes git read a configuration or attributes file other than `nuc`'s git
    reads. That file names such a driver, or a `filter` or `diff` attribute for one. It names it
    itself or through an `include.path` or `core.attributesFile` it names.

  A variable set to what `nuc`'s git reads anyway names none.

**Out of scope:** the fixed keys and the cleared environment, which
[SEC-git-cleared-without-lazy-fetch](SEC-git-cleared-without-lazy-fetch.md) decides. A merge
driver, which `nuc` is and does not call. Commands git runs outside a diff, a status, or a hash of
the working tree, such as a credential helper or a transport. That ADR reaches them by its list and
by `--no-lazy-fetch`. Configuration in the caller's environment that names no command but changes
what git reads, such as `core.autocrlf` or an `eol` or `-diff` attribute. `nuc`'s git does not see
it either, and a later decision may take it up.

## Latitude

None.

## Alternatives considered

- **Refuse every repository with an active filter** — one rule, the simplest to check, and the
  first shape of `plain-rules`. It made every repository with LFS undecidable, although the sensors
  rarely read a path under LFS. Rejected in round 2.
- **Report the raw bytes, and name the difference in G-9** — never exit 2, but where the filter
  decides, `nuc` may pass where the bash fails, against Q-1 and the parity G-9 promises.
- **Run the repository's drivers** — the bash's answer, but repository content executed, against
  Q-7. `docs/base-blobs` does this today, trusting the configuration as
  SEC-git-cleared-without-lazy-fetch trusts the user's.
- **Hash with `--no-filters`** — no driver runs, but the blob differs from the bash's wherever line
  endings are converted, and the check would decide on other input than the bash's.
- **Read only committed objects** — no filter ever runs, but the bash sensors read a change that
  ends in the working tree, and the reports would differ (G-9).
- **Count a stat-dirty path under a filter only where its raw bytes differ** — fewer runs not
  decided after a `touch`. But a file committed before its filter was set is unchanged raw and
  changed cleaned, and `nuc hook pre-push` would take the green record where the bash hook runs
  the checks.
- **No system or global configuration** — rejected in
  [SEC-git-cleared-without-lazy-fetch](SEC-git-cleared-without-lazy-fetch.md): it drops
  `safe.directory`, and the repository's own configuration, which names the drivers, would remain.
- **A key per driver on the fixed list** — what the current clause asks; the names are the
  repository's, so the list can never be complete.
- **Leave a driver of the caller's environment as a known gap** — no code, but a run that reads
  through such a driver may pass where the bash fails, and `nuc` can tell it.
- **Read only `GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT`** — the two variables `git -c` uses,
  but a global configuration under another `XDG_CONFIG_HOME` hides an LFS driver as well.
- **Refuse wherever one of those variables is set** — simple, but `XDG_CONFIG_HOME` is set on many
  desktops, and most runs would end not decided.
- **Narrow `nuc check`'s refusal of a hook to active drivers** — the sensors' rule, but reading the
  configuration per driver for a refusal that never passes buys nothing.
- **Refuse every checked-out submodule** — the superseded ADR's rule, and no git in a submodule at
  all. But `binding-adrs` with no argument exits 2 on every repository with a submodule checked
  out, clean or not.
- **Read each submodule's status in `nuc`, and its `ignore` setting** — `nuc` would ask git in each
  submodule for its changed and untracked files and weigh them by the effective `ignore` setting.
  But that repeats git's order of `.gitmodules`, the configuration, and `diff.ignoreSubmodules`,
  which git keeps itself under the neutralized keys.
- **Supersede SEC-git-cleared-without-lazy-fetch with one ADR for both** — one record of what `nuc`
  passes git, but two decisions with different forces: the environment and the fixed keys concern
  every call, the drivers only those that read content.

## Sources / Prior art

- [gitattributes(5)](https://git-scm.com/docs/gitattributes): `filter`, its `clean`, `smudge`,
  `process`, and `required`, `diff` and textconv, and when git runs each.
- [git-config(1)](https://git-scm.com/docs/git-config): `filter.<driver>.*`,
  `diff.<driver>.textconv`, `diff.<driver>.command`, `diff.external`, `diff.submodule`,
  `diff.ignoreSubmodules`, `submodule.<name>.ignore`, `core.attributesFile`, `include.path`, and
  the files git reads under `XDG_CONFIG_HOME`.
- [git-diff(1)](https://git-scm.com/docs/git-diff): `--no-textconv`, `--no-ext-diff`,
  `--ignore-submodules`.
- [git-hash-object(1)](https://git-scm.com/docs/git-hash-object): `--no-filters`, and the filters a
  hash of a working-tree file applies.
- [git(1), *Environment variables*](https://git-scm.com/docs/git#_environment_variables):
  `GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_<n>`, `GIT_CONFIG_VALUE_<n>`,
  `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM`, `GIT_CONFIG_NOSYSTEM`, `GIT_ATTR_SOURCE`,
  `GIT_EXTERNAL_DIFF`.
- [git-submodule(1)](https://git-scm.com/docs/git-submodule) and
  [gitmodules(5)](https://git-scm.com/docs/gitmodules): `submodule.<name>.ignore` and what each of
  its values leaves out.
- The reviews of tickets 05 and 06 of `sensors-under-nuc-sense`, named under *Context*. Each built
  a driver that writes a canary file and saw it written. The review of this record ran a clean
  command through `git hash-object` with git 2.56.1. The proposal of this record ran a submodule's
  clean command through a diff of the superproject with git 2.56.1, with and without the keys.

## Consequences

- Positive: a repository's filter, textconv driver, external diff, or submodule runs no command
  when `nuc` reads it (Q-7). Where the neutralized read can differ from the bash's, `nuc` never
  passes in its place (Q-1, G-9). A repository with LFS runs the sensors and the checks, as long as
  no path under its filter decides the answer.
- Negative / trade-offs: a run is not decided where the bash would report. That holds for:
  - a file of rules under a filter;
  - a `NUC-` file of the record or `AGENTS.md` under a filter in `docs/base-blobs`;
  - a stat-dirty path under a filter, of the repository or of a submodule checked out, or a
    submodule checked out whose path the platform cannot spell, in `binding-adrs`;
  - a path whose hunks decide the report under a textconv driver, a diff command, or
    `diff.external` of the repository, in `tests-kept`, `plain-rules`, and `binding-adrs`;
  - a change that moves a submodule under a `diff.submodule` of `diff` or `log`, in `tests-kept`
    and in `binding-adrs` where the submodule is bound;
  - `docs/ARCHITECTURE.md` under a textconv driver, in `revision-due`;
  - a caller who sets a driver with `git -c` or in a configuration only the caller's git reads.

  `nuc hook pre-push` runs the checks on a tree the bash hook might take as clean, where a path
  under a filter is stat-dirty or a submodule is checked out: it keeps the wider refusal. A `touch`
  of such a file has the same effect until git refreshes the index. Each call that may hash the
  working tree asks the configuration for its filter drivers first, and the paths under them.
- Follow-ups: `nuc hook pre-push` reading a checked-out submodule as `binding-adrs` does, where
  its wider refusal costs runs of the checks; the place in the specification where `nuc sense` may
  be not decided where the bash reports.

## Enforcement

Tests cite this ADR with `Verifies: SEC-repository-commands-neutralized-in-submodules`. Each
builds a repository whose configuration names a driver, most with a canary file the driver would
write. It checks what the command reports or that it is not decided, as this ADR says.

- **textconv, external diffs, and `diff.submodule`**, in `tests/contract.rs`:
  `the_anchor_runs_no_textconv_driver_of_the_repository`,
  `the_anchor_under_a_textconv_driver_is_not_decided`,
  `tests_kept_runs_no_driver_of_the_repository`, `plain_rules_runs_no_driver_of_the_repository`,
  `binding_adrs_runs_no_driver_of_the_repository`,
  `review_binding_runs_no_driver_of_the_repository`,
  `an_external_diff_is_not_decided_where_hunks_decide`, and
  `plain_rules_refuses_an_adr_under_a_textconv_driver`. In `tests/git_cli.rs`,
  `every_diff_of_every_sensor_carries_the_guards` checks the flags on every diff call.
- **Filters**, in `tests/contract.rs`: `plain_rules_in_the_working_tree_runs_no_filter`,
  `plain_rules_neutralizes_a_filter_outside_the_rules`,
  `plain_rules_reads_the_filter_attribute_as_git_does`,
  `plain_rules_refuses_a_rename_a_filter_could_pair_otherwise`,
  `plain_rules_runs_on_an_adr_added_beside_a_filtered_file`,
  `plain_rules_refuses_a_rule_file_under_a_driver_named_set`,
  `plain_rules_leaves_a_driver_without_a_command_to_git`, and
  `binding_adrs_counts_a_racily_clean_path_under_a_filter`. In `tests/git_cli.rs`,
  `binding_adrs_on_a_clean_tree_neutralizes_the_filter_on_each_diff`. In `tests/check.rs`,
  `base_blobs_hashes_no_file_under_a_filter` and
  `a_hook_whose_attributes_name_a_filter_is_not_hashed_and_not_decided`.
- **Submodules:** `binding_adrs_in_the_working_tree_runs_no_filter` of `tests/contract.rs` runs
  `binding-adrs` on a checked-out submodule whose configuration names a filter. The submodule is
  clean, then holds an untracked file, then a changed one, and each run reports and runs no
  filter. A path under the filter whose stat changed is not decided, `:filter`. The rows
  `bind_sub_*` of `tests/parity/sensors.tsv` compare the report with the bash's on each template
  tree: clean, untracked, changed, moved, each `ignore` value, `diff.ignoreSubmodules`, and a
  nested submodule. In `tests/hooks.rs`,
  `pre_push_takes_a_submodule_as_git_shows_it_without_looking_into_it` and
  `pre_push_runs_no_filter_to_tell_a_clean_tree` hold the hook's wider refusal.
- **The caller's environment:** `a_driver_of_the_caller_s_environment_is_not_decided`,
  `a_file_the_caller_s_environment_has_git_read_is_not_decided`, and
  `an_environment_naming_no_driver_leaves_the_report_alone` in `tests/contract.rs`;
  `a_driver_of_the_caller_s_environment_is_not_decided`,
  `a_hashed_file_the_caller_s_environment_reads_otherwise_is_not_decided`, and
  `an_untracked_hook_the_caller_s_environment_filters_is_not_decided` in `tests/check.rs`; and
  `a_driver_of_the_caller_s_environment_runs_the_checks` in `tests/hooks.rs`.
