# shellcheck shell=bash
# The git states the subcommands of nuc branch run on (API-branch-commands-keep-remote-hooks),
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

# bp_init <dir> [--bare] — an empty repository on main that starts no maintenance, neither after a
# commit nor after a push into it: it runs on in the background, and the lock it takes away fails a
# copy of the fixture. The settings stand in the repository, although the harness exports them for
# every git it starts: nuc's own git clears them, and so does git for the repository it pushes into.
bp_init() {
  git init -q "${@:2}" -b main "$1" && git -C "$1" config maintenance.auto false \
    && git -C "$1" config gc.auto 0
}

# bp_clone <origin> <dir> — a clone that starts no maintenance either.
bp_clone() {
  git clone -q -c maintenance.auto=false -c gc.auto=0 "$1" "$2"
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
  bp_init "$1/origin.git" --bare
  bp_init "$repo"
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
    bp_clone "$1/origin.git" "$other"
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
  bp_init "$1/empty.git" --bare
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

# ready_id <slug> — the identifier of an ADR of the new form, assembled so that the documentation
# check reads no reference into this repository.
ready_id() { printf '%s-%s' OPS "$1"; }

# ready_adr <file> <identifier> — one ADR.
ready_adr() {
  { echo "# $2: decision"; echo; echo "- **Status:** 🟡 proposed"
    echo; echo "## Decision"; echo; echo "We will."; } > "$1"
}

# ready_repo <dir> [conflict] — as the readiness script's self-test builds it: main with one ADR
# pushed to origin, the branch feat/work with another, and origin's main gaining a third
# meanwhile, each adding a row to the ADR index, which the template's merge driver merges. The
# driver and the attributes are those of the template tree BRANCH_TREE, the driver configured as
# its contributing guide says. A note both sides change makes the take-up conflict when the second
# argument is 'conflict'.
ready_repo() {
  local repo="$1/repo" first work second
  first="$(ready_id first)" work="$(ready_id work)" second="$(ready_id second)"
  bp_init "$1/origin.git" --bare
  bp_init "$repo"
  git -C "$repo" config user.name t
  git -C "$repo" config user.email t@example.invalid
  git -C "$repo" config commit.gpgsign false
  git -C "$repo" config merge.adr-index.driver '.githooks/merge-adr-index %O %A %B %S %X %Y'
  printf '# Fixture\n\n- **Template release:** %s\n' "${BRANCH_RELEASE:-unreleased}" > "$repo/README.md"
  printf 'minimum = "0.0.0"\nrules = []\n' > "$repo/nuc.toml"
  printf 'nuc.toml\n' >> "$repo/.git/info/exclude"
  mkdir -p "$repo/.githooks" "$repo/docs/adr"
  cp "${BRANCH_TREE:?}/.gitattributes" "$repo/.gitattributes"
  cp "$BRANCH_TREE/.githooks/merge-adr-index" "$repo/.githooks/merge-adr-index"
  ready_adr "$repo/docs/adr/$first.md" "$first"
  printf '| ADR |\n|-----|\n| [%s](%s.md) |\n' "$first" "$first" > "$repo/docs/adr/README.md"
  echo "note" > "$repo/note.md"
  bp_git "$repo" add -A && bp_git "$repo" commit -q -m main
  bp_git "$repo" remote add origin "$1/origin.git"
  bp_git "$repo" push -q origin main

  bp_git "$repo" switch -q -c feat/work
  ready_adr "$repo/docs/adr/$work.md" "$work"
  echo "| [$work]($work.md) |" >> "$repo/docs/adr/README.md"
  [[ "${2:-}" == conflict ]] && echo "branch" > "$repo/note.md"
  bp_git "$repo" add -A && bp_git "$repo" commit -q -m "an ADR"

  bp_git "$repo" switch -q main
  ready_adr "$repo/docs/adr/$second.md" "$second"
  echo "| [$second]($second.md) |" >> "$repo/docs/adr/README.md"
  [[ "${2:-}" == conflict ]] && echo "main" > "$repo/note.md"
  bp_git "$repo" add -A && bp_git "$repo" commit -q -m "another branch landed"
  bp_git "$repo" push -q origin main
  bp_git "$repo" switch -q feat/work
}

ready_ready() { ready_repo "$1"; }

# Pushed before, and only added to since: a plain push.
ready_pushed() {
  ready_repo "$1"
  bp_git "$1/repo" rebase -q origin/main
  bp_git "$1/repo" push -q -u origin feat/work
  bp_commit "$1/repo" note.md more
}

# Pushed before, then reworked: a push with lease.
ready_reworked() {
  ready_repo "$1"
  bp_git "$1/repo" push -q -u origin feat/work
}

# Rebased and pushed, then reworked by an amend: a push with lease.
ready_amended() {
  ready_repo "$1"
  bp_git "$1/repo" rebase -q origin/main
  bp_git "$1/repo" push -q -u origin feat/work
  bp_git "$1/repo" commit -q --amend -m "an ADR, reworded"
}

# The hand-off at the branch's head: an empty commit with the trailers Reviewed-tree and
# Reviewed-base, which the rebase onto the moved origin/main keeps, as git rebase keeps a commit
# that starts empty. No case of the self-test, but the state every branch reaches.
ready_handoff() {
  local repo="$1/repo"
  ready_repo "$1"
  bp_git "$repo" commit -q --allow-empty -m "chore: hand-off" \
    -m "Reviewed-tree: $(bp_git "$repo" rev-parse 'HEAD^{tree}')
Reviewed-base: $(bp_git "$repo" rev-parse HEAD~1)"
}

# Already containing origin/main: nothing to do.
ready_current() {
  ready_repo "$1"
  bp_git "$1/repo" rebase -q origin/main
}

ready_fixup() {
  ready_repo "$1"
  echo "fixed" >> "$1/repo/docs/adr/$(ready_id work).md"
  bp_git "$1/repo" commit -q -a --fixup HEAD
}

ready_merged() {
  ready_repo "$1"
  bp_git "$1/repo" merge -q --no-edit origin/main
}

ready_conflict() { ready_repo "$1" conflict; }

# A rebase that stopped on the conflict, still in progress.
ready_rebasing() {
  ready_repo "$1" conflict
  ! bp_git "$1/repo" rebase -q origin/main
}

ready_merging() {
  ready_repo "$1" conflict
  ! bp_git "$1/repo" merge -q --no-edit origin/main
}

ready_on_main() {
  ready_repo "$1"
  bp_git "$1/repo" switch -q main
}

ready_dirty() {
  ready_repo "$1"
  echo "stray" > "$1/repo/stray.md"
}

ready_detached() {
  ready_repo "$1"
  bp_git "$1/repo" switch -q --detach
}

# An origin that has no main: an empty one, and no origin/main left from an earlier fetch.
ready_no_main() {
  ready_repo "$1"
  bp_init "$1/empty.git" --bare
  bp_git "$1/repo" remote set-url origin "$1/empty.git"
  bp_git "$1/repo" update-ref -d refs/remotes/origin/main
}

ready_no_remote() {
  ready_repo "$1"
  bp_git "$1/repo" remote remove origin
}

# An origin whose fetch fails: its path names no repository.
ready_fetch_fails() {
  ready_repo "$1"
  bp_git "$1/repo" remote set-url origin "$1/missing.git"
}

# claim_repo <dir> — as the plan frontier's self-test builds it for the claim script: main with a
# plan of three tickets pushed to origin, the checkout on main, with an identity of its own for
# the commit a claim on the remote writes.
claim_repo() {
  local repo="$1/repo"
  bp_init "$1/origin.git" --bare
  bp_init "$repo"
  git -C "$repo" config user.name t
  git -C "$repo" config user.email t@example.invalid
  git -C "$repo" config commit.gpgsign false
  printf '# Fixture\n\n- **Template release:** %s\n' "${BRANCH_RELEASE:-unreleased}" > "$repo/README.md"
  printf 'minimum = "0.0.0"\nrules = []\n' > "$repo/nuc.toml"
  printf 'nuc.toml\n' >> "$repo/.git/info/exclude"
  mkdir -p "$repo/docs/plan/s"
  printf '# Spec\n' > "$repo/docs/plan/s/spec.md"
  printf '# Ticket: first\n' > "$repo/docs/plan/s/01-first.md"
  printf '# Ticket: plain\n' > "$repo/docs/plan/s/02-plain.md"
  bp_git "$repo" add -A && bp_git "$repo" commit -q -m main
  bp_git "$repo" remote add origin "$1/origin.git"
  bp_git "$repo" push -q origin main
}

claim_ready() { claim_repo "$1"; }

# A ticket on a branch, not yet on main.
claim_unplanned() {
  claim_repo "$1"
  bp_git "$1/repo" switch -q -c plan
  printf '# Ticket: later\n' > "$1/repo/docs/plan/s/03-later.md"
  bp_git "$1/repo" add -A && bp_git "$1/repo" commit -q -m plan
  bp_git "$1/repo" switch -q main
}

# The branch exists here already: another session of this repository was first.
claim_held() {
  claim_repo "$1"
  bp_git "$1/repo" branch ticket/s/01-first
}

# A second clone claimed the ticket on the remote first.
claim_taken() {
  claim_repo "$1"
  bp_clone "$1/origin.git" "$1/other"
  bp_git "$1/other" push -q origin main:refs/heads/ticket/s/01-first
}

# A directory in no git working tree, which the claim refuses before it reads its arguments, beside
# the bare remote each state has. Where a repository around the fixture holds the directory, the
# state is not built, so that no claim lands there.
claim_outside() {
  bp_init "$1/origin.git" --bare && mkdir -p "$1/repo" \
    && ! git -C "$1/repo" rev-parse --git-dir > /dev/null 2>&1
}

# No local main to claim from without a remote.
claim_no_main() {
  claim_repo "$1"
  bp_git "$1/repo" switch -q -c work
  bp_git "$1/repo" branch -q -D main
}

# A remote whose main lacks the ticket the local main has.
claim_behind() {
  claim_repo "$1"
  printf '# Ticket: local\n' > "$1/repo/docs/plan/s/04-local.md"
  bp_git "$1/repo" add -A && bp_git "$1/repo" commit -q -m local
}
