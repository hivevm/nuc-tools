# A template release without the bash runner needs more than the gate and the hooks

Observed: on 2026-12-22, when the design revision closed the spec `gate-without-runner`, and
narrowed on 2026-12-24, when the revision closed `release-without-scripts`. That spec gave `nuc`
the list of v0.15.0, and the rules, the sensors, and `nuc upgrade` on a tree without the scripts.
Its Out of scope leaves these, each open after the cut:

- the release of `nuc` 0.12.0, its Feature, and the pin of this repository; the maintainer tags
  v0.15.0 in the template;
- a port of the shell lint, `sensor-repo-settings.sh`, the map script of the normalization,
  `scripts/lib/`, and the sensor of red commits, which API-sensors-ported-settings-read-inside
  leaves unported;
- a list for any release after v0.15.0.

The fix: each as its own piece of work once the template's next release asks for it; none of this
is work in the template repository.

Narrowed on 2026-12-28, when the revision closed `nuc-0-16-0`: `nuc` 0.12.0 and its pin landed,
`nuc` carries the lists of v0.15.0 and later, and `nuc remap` ports the map script (0.16.0). Left:
`sensor-repo-settings.sh` and the setup scripts, which the
maintainer moved to the plan of `nuc` 0.17.0 on 2026-12-27, `scripts/lib/`, and the sensor of red
commits.

Narrowed on 2026-12-28 by ticket 10 of `nuc-0-16-1`: `nuc` 0.16.1 ports `shell/sed-in-place` and
`shell/grep-q-pipefail`, and leaves ShellCheck, `shell/root`, and `shell/bash-floor` to declared
checks (ARCH-rules-ported-gh-for-settings).
