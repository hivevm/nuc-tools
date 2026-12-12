# shellcheck shell=bash
# The git states the subcommands of nuc branch run on (API-branch-commands-change-the-repository),
# sourced by scripts/lib/branch-parity.sh, one for each case of the self-test of the script a
# subcommand ports. Each function gets a directory and builds in it the fixture: 'repo', the
# checkout the script runs in, whose README carries the release line BRANCH_RELEASE and whose
# nuc.toml, ignored through .git/info/exclude, turns on no rule; 'origin.git', its origin, a bare
# repository reached by a local path; and 'other', a second clone that merges as a pull request
# does. tests/parity/branches.tsv names the runs.

# bp_git <dir> <args...> — git in a fixture, with an identity, unsigned, and without hooks.
bp_git() {
  local dir="$1"
  shift
  git -C "${dir:?}" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false \
    -c core.hooksPath=/dev/null "$@"
}

# bp_commit <dir> <path> <message> — one commit that writes the path.
bp_commit() {
  echo "$3" >> "$1/$2"
  bp_git "$1" add -A
  bp_git "$1" commit -q -m "$3"
}

# drop_repo <dir> [unmerged] — main pushed to origin, feat/work pushed with one commit, and
# origin's main merging it by a merge commit made in the second clone, unless the second argument
# is 'unmerged'. The checkout stays on feat/work, its local main behind origin's.
drop_repo() {
  local repo="$1/repo" other="$1/other"
  git init -q --bare -b main "$1/origin.git"
  git init -q -b main "$repo"
  printf '# Fixture\n\n- **Template release:** %s\n' "${BRANCH_RELEASE:-unreleased}" > "$repo/README.md"
  printf 'minimum = "0.0.0"\nrules = []\n' > "$repo/nuc.toml"
  printf 'nuc.toml\n' >> "$repo/.git/info/exclude"
  bp_commit "$repo" note.md main
  bp_git "$repo" remote add origin "$1/origin.git"
  bp_git "$repo" push -q origin main
  bp_git "$repo" switch -q -c feat/work
  bp_commit "$repo" work.md work
  bp_git "$repo" push -q -u origin feat/work
  if [[ "${2:-}" != unmerged ]]; then
    git clone -q "$1/origin.git" "$other"
    bp_git "$other" merge -q --no-ff -m "Merge pull request" origin/feat/work
    bp_git "$other" push -q origin main
  fi
}

drop_merged() { drop_repo "$1"; }

# The remote's branch deleted on merge, as GitHub may: nothing left to push.
drop_pruned() {
  drop_repo "$1"
  bp_git "$1/other" push -q origin --delete feat/work
}

# The remote's branch gained a commit after the merge: kept, and said so.
drop_grown() {
  drop_repo "$1"
  bp_git "$1/other" switch -q -c feat/work origin/feat/work
  bp_commit "$1/other" late.md late
  bp_git "$1/other" push -q origin feat/work
}

# No local main: the switch creates it from origin/main.
drop_no_local_main() {
  drop_repo "$1"
  bp_git "$1/repo" branch -q -D main
}

drop_unmerged() { drop_repo "$1" unmerged; }

drop_late() {
  drop_repo "$1"
  bp_commit "$1/repo" late.md late
}

drop_ahead() {
  drop_repo "$1"
  bp_git "$1/repo" switch -q main
  bp_commit "$1/repo" local.md local
  bp_git "$1/repo" switch -q feat/work
}

drop_on_main() {
  drop_repo "$1"
  bp_git "$1/repo" switch -q main
}

drop_dirty() {
  drop_repo "$1"
  echo "stray" > "$1/repo/stray.md"
}

drop_changed() {
  drop_repo "$1"
  echo "changed" >> "$1/repo/work.md"
}

drop_detached() {
  drop_repo "$1"
  bp_git "$1/repo" switch -q --detach
}

drop_merging() {
  drop_repo "$1"
  bp_git "$1/repo" fetch -q origin
  bp_git "$1/repo" merge -q --no-commit --no-ff origin/main
}

# An origin that has no main: an empty one, and no origin/main left from an earlier fetch.
drop_no_main() {
  drop_repo "$1"
  git init -q --bare -b main "$1/empty.git"
  bp_git "$1/repo" remote set-url origin "$1/empty.git"
  bp_git "$1/repo" update-ref -d refs/remotes/origin/main
}

drop_no_remote() {
  drop_repo "$1"
  bp_git "$1/repo" remote remove origin
}

# An origin whose fetch fails: its path names no repository.
drop_fetch_fails() {
  drop_repo "$1"
  bp_git "$1/repo" remote set-url origin "$1/missing.git"
}
