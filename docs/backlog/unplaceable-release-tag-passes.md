# A release tag nuc cannot place passes `nuc check` undecided

Observed: on 2026-12-14, the review of ticket 05 of `docs/plan/release-floor` ran the built binary
on a tree whose README names `- **Template release:** v99999999999999999999.0.0` and whose
`nuc.toml` turns on `docs/template-release` alone. `nuc check` printed `nuc check passed` and exited
0.

The cause: `names_release` of `src/rules/docs_template_release.rs` reads the tag by its digits and
accepts it, so the rule reports no `version` finding. `carried` parses the version, which overflows,
and returns none, so the shell takes the tree as unplaced and decides it anyway, since the release
rule is on. `moved` then returns before it compares the line with the merge base, as it does for any
line `carried` cannot place. API-releases-decided-from-v0-11 §9 refuses a line that names no
release unless the release rule fails the run on it; here neither happens. The bash compares the
line as text and reports a moved line while a `NUC-` ADR is proposed. The gap is older than ticket
05.

The fix: decide one reading for such a tag, either a `version` finding where the version does not
parse or the refusal API-releases-decided-from-v0-11 §9 names, and let `moved` compare the line as
the bash does; pin it with a test of `nuc check` on such a README.

Where: `src/rules/docs_template_release.rs` (`names_release`, `release_at`, `moved`), and the
shell's `carried_release` in `src/shell/mod.rs`.
