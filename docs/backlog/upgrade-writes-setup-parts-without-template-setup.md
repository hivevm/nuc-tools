# `nuc upgrade` writes the setup parts into a project without `TEMPLATE-SETUP.md`

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. `nuc upgrade v0.15.0`, run by nuc
0.13.0, wrote `.agents/skills/setup-project/`, `.github/scripts/setup.sh`, and
`.github/scripts/test-setup.sh` into nuc-tools, which has no `TEMPLATE-SETUP.md`. The release notes
say a set-up project deletes them; the session deleted them by hand.

The fix, for nuc 0.14.0: leave the setup parts out where the tree has no `TEMPLATE-SETUP.md`, or
list each as a step of the take-up.

Where: `src/upgrade.rs`.

Drafted: 2026-12-25
