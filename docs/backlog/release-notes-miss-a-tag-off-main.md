# The release notes sensor misses a release tag off main

Observed: on 2026-12-28, in ticket 04 of nuc-0-16-1. From 0.16.1 on,
OPS-release-tag-on-pinned-commit puts `vX.Y.Z` on the release commit, whose one parent is the source
commit; no merge brings it into `main`. `nuc sense release-notes` without `--since` reads the newest
tag `v*` that `HEAD` holds, by `git tag --merged HEAD --list 'v*'`. On `main` of this repository
that stays `v0.16.0`, so the list it prints, and `nuc gate` with it, grows from 0.16.1 on by every
merge since 0.16.0.

The fix: a choice for the maintainer. `--since source/vX.Y.Z` names the last release by hand. The
sensor could also take the newest tag whose commit, or whose commit's parent, `HEAD` holds, which a
derived project with the same release form would want too; that changes a ported sensor of
API-sensors-ported-settings-read-inside and so asks for its own decision.
