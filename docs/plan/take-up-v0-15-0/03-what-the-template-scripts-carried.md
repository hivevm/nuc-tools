# Ticket: what the project's changes to the template's scripts carried

## What to build

The project's changes to four of the template's scripts left with them. None of them fails a check
once gone, so the tracer does not bring them back. This ticket brings back each that still
matters:

- the rule that the four git settings of the Dev Container stand in one entry of its start
  command, as a check of the project's own with its fixture table and self-test;
- ShellCheck on the reference shims, in the declared check that lints the project's own scripts;
- the two own scripts that read the base, which the runner self-test knew, where a test of the
  gate still has to know them;
- the git hooks self-test's removal of the declared checks, where the template's successor of that
  self-test needs it.

The rest of the template's shell lint stays gone until nuc 0.14.0 ports it (nuc-tools#218). Its
refusals of `sed -i`, of a pipe into `grep -q` under `pipefail`, and of a script without
`enter_root` and the bash floor no longer run on the project's own scripts. `shell/mode` does not
read `.github/scripts/`, where the host checks move. This ticket writes no stand-in, since a port
in nuc 0.14.0 replaces it; the hand-off names the gap.

The list of template blobs is written anew at v0.15.0, so that the two own checks that read it
leave out the template's files of the new release.

## Acceptance criteria

- [ ] Given a start command whose git settings stand in two entries, when the gate runs, then the
      new check fails with the rule the old one reported; with one entry, it passes.
- [ ] Given a reference shim with a ShellCheck warning, when the gate runs, then the lint fails on
      it.
- [ ] Given the list of template blobs, when it is read, then it names the release v0.15.0 and the
      blobs of that release's code files.
- [ ] Given each of the four changes, when the hand-off is read, then it says whether the change
      came back, and where, or why it stays gone.
- [ ] Given the shell lint of nuc-tools#218, when the hand-off is read, then it names each refusal
      the project's own scripts lose until nuc 0.14.0.

## Read first

- Touches: `scripts/`, `scripts/fixtures/`, `nuc.toml`, `scripts/template.blobs`,
  `scripts/lib/template-blobs.sh`, `.devcontainer/devcontainer.json`, `shims/`
- The diff of the four scripts between template v0.14.5 and this tree's main before the take-up.
- OPS-dev-container-pins-and-reaches, for the git settings.
- The golden path: a small own check with its table and self-test, such as the compose check.

## Blocked by

- docs/plan/take-up-v0-15-0/02-tracer-the-gate-is-nuc.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a change whose
successor the template's new scripts already carry is named in the hand-off rather than built
twice.
