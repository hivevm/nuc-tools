# Port the shell lint of v0.14.5 beyond ShellCheck

Observed: on 2026-12-25, filed by a derived project as
[nuc-tools#218](https://github.com/hivevm/nuc-tools/issues/218). Template release v0.15.0 removed
`scripts/check-shell.sh`, and nuc 0.13.0 ports none of its checks beyond ShellCheck: the refusals of
`sed -i`, of a pipe into `grep -q` under `pipefail`, and of a script without `enter_root` and the
bash floor. `shell/mode` does not read `.github/scripts/`. nuc-tools' own scripts lose them too.

The fix, for nuc 0.14.0: port the three as rules, or record in an ADR that they are dropped; and
have `shell/mode` read `.github/scripts/*.sh`, or record why not.

Where: `src/rules/`.

Drafted: 2026-12-25
