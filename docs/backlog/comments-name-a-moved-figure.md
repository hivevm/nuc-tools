# Two comments name a state the work moved past

Observed: on 2026-12-28, in the design revision of that day; the revision of the morning named the
second as a candidate already.

- The comment above the table `Own ShellCheck` of `nuc.toml` says the rest of the shell lint, "such
  as its refusal of 'sed -i'", has no port yet (#218). `nuc` 0.16.1 ports `shell/sed-in-place` and
  `shell/grep-q-pipefail`, and this `nuc.toml` turns both on.
- The doc comment of `rules::RELEASES` in `src/rules/mod.rs` calls v0.15.0 the earliest release
  `nuc` decides; the floor is v0.16.0 (API-floor-at-v0-16-0), and the comment of `EARLIEST` below
  it names the first of `placement::KNOWN` instead.

The fix: reword both, naming the constant, not its value, as the convention *Prose names the
constant, not its value* asks. The take-up of v0.18.0 touches `nuc.toml` and may take the first.
