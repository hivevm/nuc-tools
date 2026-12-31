# OPS-template-bash-moves-into-nuc: Each bash script the template still ships becomes a command of `nuc` and goes in the release that takes it up, and the template adds no new bash

- **Status:** 🟢 accepted
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** every script of hivevm/nuc under its skills, its agents' library, and its GitHub scripts, with its self-test, its lines in the check tables of its nuc.toml, and each skill and document that runs it, and every script the template adds under its agents' directory or its GitHub scripts

## Context

NUC-template-bash-moves-into-nuc ports each bash script the template still ships to a command of
`nuc`, deletes it on the take-up, and adds no new one. All four of its clauses bind only the
template's own repository: 1 *Port*, 2 *Interface*, 3 *Removal*, and 4 *No new script*.

OPS-nuc-tools-governs-the-template moves the four clauses here. Each binds through its `NUC-` text
until the template release that removes it. From that release on, it binds through this ADR. The
cut rides template release v0.19.0. That release also takes up `nuc` 0.16.8, which carries the
last ports, so it deletes the last scripts.

The text is the same at template release v0.18.0 and at d7d9d3f of hivevm/nuc. The wording
changes:

- clauses 1 and 4, the Out of scope, and the Enforcement say "this repository" where the template
  says "`nuc-tools`";
- the Out of scope names the hooks of the template without the link to their ADR, and adds the
  scripts of this repository;
- each clause ends with a sentence that names what it restates;
- the Latitude becomes "None.", since the template's Latitude concerns the scripts of a derived
  project, which this ADR leaves out of scope;
- the Applies to restates the template's paths as prose, so that they name no path of this tree.

The plan is `docs/plan/template-governance/`.

## Decision

We will port each bash script the template still ships to a command of `nuc`, delete it on the
take-up, and add no new one. This restates clauses 1 to 4 of
NUC-template-bash-moves-into-nuc.

1. **Port.** Each script of the template under `.agents/skills/<name>/` and `.github/scripts/`,
   other than a self-test, becomes a command of `nuc`.
   - The template asks for the port on an issue of this repository. An ADR of this repository
     decides the command.
   - A file of `.agents/lib/` needs no port. It goes with the last script that sources it.

   This restates NUC-template-bash-moves-into-nuc §1.
2. **Interface.** The command keeps what the skill or document that runs the script reads of it.
   - It keeps the arguments, the format of each file the script reads, what the script prints on
     stdout and on stderr, and its exit codes.
   - The take-up names each difference of the command in its hand-off.

   This restates NUC-template-bash-moves-into-nuc §2.
3. **Removal.** The template release whose `minimum` first names a `nuc` that carries the command
   deletes the script, in one change:
   - the script, its self-test, and their lines in the `[[check]]` tables of `nuc.toml`;
   - each file of `.agents/lib/` that no remaining script sources. `nuc upgrade` keeps such a file
     in a project whose own script sources it, and lists each such `source` line;
   - each mention of the script in a skill or document, moved to the command.

   Before that release the script stays. This restates NUC-template-bash-moves-into-nuc §3.
4. **No new script.** The template must add no script under `.agents/` or `.github/scripts/`, in
   bash or in any other language.
   - A mechanic the template needs beyond the list of `nuc` is asked of this repository as a
     command.
   - Until a release of `nuc` carries the command, the skill does the step by hand or waits.

   This restates NUC-template-bash-moves-into-nuc §4.

**Out of scope:**

- the name, options, and tests of each command, which an ADR of this repository decides;
- which release of `nuc` carries which port, which the plans of this repository decide;
- the git hooks under `.githooks/` of the template and the merge driver of its ADR index;
- the scripts of a derived project's own, and the scripts of this repository.

## Latitude

None.

## Alternatives considered

- **Keep the clauses in the template until v0.19.0 drops them.** The port ends in the release that
  cuts them, so a derived project would read them no longer either way. A home keeps clause 4,
  which still binds the template after the last port.
- **Keep the scripts in bash, or port them into another language.** NUC-template-bash-moves-into-nuc
  weighs these and the other alternatives. Moving the clauses changes none of those reasons.

## Sources / Prior art

- NUC-template-bash-moves-into-nuc at template release v0.18.0 and at d7d9d3f of hivevm/nuc.
- hivevm/nuc-tools#240, the template's request of the ports.
- nuc-tools#300, the table of what is self-management.

## Consequences

- Positive: the template's duty to add no script binds where its mechanics are planned.
- Negative / trade-offs: clauses 1 to 3 bind nothing once the template takes up `nuc` 0.16.8 in
  v0.19.0, since no script is left to port or delete.
- Follow-ups: once a template release ships with no script left, a successor ADR that holds clause 4
  alone supersedes this one. Its Alternatives record clauses 1 to 3.

## Enforcement

**Not mechanically decidable:** the review holds the clauses, since no rule of `nuc` reads them:

- whether an added file under `.agents/` or `.github/scripts/` of the template is a script
  (clause 4);
- whether a release deletes each script whose command its `minimum` names, with its self-test, its
  lines in `nuc.toml`, and the library it alone sourced (clause 3);
- whether a command keeps the interface of its script (clause 2). The tests of this repository hold
  it against the cases of the script's self-test, which the template does not run.
