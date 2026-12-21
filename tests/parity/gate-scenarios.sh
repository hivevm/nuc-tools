# shellcheck shell=bash
# The edits the gate scenarios make (API-gate-blobs-of-latest-known §11), sourced by
# scripts/lib/gate-parity.sh, one function per row of tests/parity/gates.tsv. Each gets the
# checkout of a fixture of a template tree: the tree's files, its scripts stubbed but those nuc
# gate runs in-process and the libraries, committed on main at a fixed date. GATE_TREE names the
# tree. Each edits the checkout, on main or on a branch it creates, and fails where its edit does
# not apply. gp_git and gate_stub_fails are the library's.

# The tree as the fixture has it: nuc gate runs each ported script in-process and leaves its
# self-test to CI.
gate_as_is() { :; }

# gp_branch <dir> — a branch off main, 'work', checked out.
gp_branch() { gp_git "$1" switch -q -c work; }

# gp_commit <dir> <message> — every change committed.
gp_commit() { gp_git "$1" add -A && gp_git "$1" commit -q -m "$2"; }

# A branch that changes a file no self-test names under '# Inputs:': with --changed, both skip the
# self-tests the runner skips.
gate_readme_on_branch() {
  gp_branch "$1" && echo "A line the branch adds." >> "$1/README.md" && gp_commit "$1" readme
}

# A branch that moves the Template release line against main while every NUC- ADR is accepted:
# main names 'unreleased', and the branch the tree's own release, so that the tree on the branch
# is the template's and nuc gate runs check-docs.sh in-process. The rule docs/template-release
# passes the move on both sides; the variant template-release-moved-proposed fails it where an ADR
# is proposed.
gate_release_moved() {
  local readme="$1/README.md"
  ! grep -q '^- \*\*Status:\*\* 🟡' "$1"/docs/adr/NUC-*.md || return 1
  cp "$readme" "$1/README.release" \
    && sed -E 's/^(- \*\*Template release:\*\*) v[0-9]+\.[0-9]+\.[0-9]+ /\1 unreleased /' \
      "$1/README.release" > "$readme" \
    && ! cmp -s "$readme" "$1/README.release" && gp_git "$1" commit -q -am unreleased \
    && gp_branch "$1" && mv "$1/README.release" "$readme" && gp_commit "$1" release
}

# A link to a file the tree lacks: the rule docs/links of check-docs.sh fails, in-process on the
# side of nuc gate.
gate_broken_link() {
  printf '\nSee [the missing file](no-such-file.md).\n' >> "$1/README.md"
}

# The same, on a branch, for --changed.
gate_broken_link_on_branch() {
  gp_branch "$1" && gate_broken_link "$1" && gp_commit "$1" link
}

# The stub of the shell lint, a script nuc gate does not port, fails: both run it as bash.
gate_shell_lint_fails() {
  gate_stub_fails "$1" scripts/check-shell.sh
}

# The self-test of check-docs.sh fails: nuc gate leaves it to CI where it runs the script
# in-process, so a row whose state runs the script as bash shows that nuc gate ran the self-test,
# and a nuc gate that left it to CI there differs.
gp_docs_self_test_fails() {
  gate_stub_fails "$1" scripts/test-check-docs.sh
}

# gp_links_off <dir> — nuc.toml leaves the rule docs/links off.
gp_links_off() {
  grep -q '"docs/links",' "$1/nuc.toml" || return 1
  sed 's|"docs/links",||' "$1/nuc.toml" > "$1/nuc.toml.new" && mv "$1/nuc.toml.new" "$1/nuc.toml"
}

# nuc.toml leaves the rule docs/links off: nuc gate runs check-docs.sh and its self-test, which
# fails, as bash.
gate_links_off() {
  gp_links_off "$1" && gp_docs_self_test_fails "$1"
}

# The rule off, with the link to a missing file: check-docs.sh fails as bash on both sides.
gate_links_off_broken() {
  gp_links_off "$1" && gate_broken_link "$1"
}

# gp_project_fails <file> — the project's own edit of a script or a library of the template: it
# prints and exits 1 before its first line that is no comment, so that the file fails where bash
# runs it, and a nuc gate that ran the template's port in its place would pass.
gp_project_fails() {
  grep -qv '^#' "$1" || return 1
  awk '
    !done && !/^#/ && !/^[[:space:]]*$/ { print "echo \"the project fails it\""; print "exit 1"; done = 1 }
    { print }' "$1" > "$1.edit" && cat "$1.edit" > "$1" && rm -f "$1.edit"
}

# check-docs.sh changed so that it fails: its blob is not the template's, so nuc gate runs it and
# its self-test, which fails too, as bash.
gate_docs_script_changed() {
  gp_project_fails "$1/scripts/check-docs.sh" && gp_docs_self_test_fails "$1"
}

# lib/adr.sh changed so that every script sourcing it fails: nuc gate runs each of them, and the
# self-test of check-docs.sh, which fails, as bash.
gate_docs_library_changed() {
  gp_project_fails "$1/scripts/lib/adr.sh" && gp_docs_self_test_fails "$1"
}

# The script changed on a branch, for --changed: the runner runs its self-test, which fails, and so
# does nuc gate, as bash. The failing stub is on main, so that the branch changes the script alone.
gate_docs_script_changed_on_branch() {
  gp_docs_self_test_fails "$1" && gp_commit "$1" stub && gp_branch "$1" \
    && gp_project_fails "$1/scripts/check-docs.sh" && gp_commit "$1" script
}

# The stub of each self-test nuc gate runs as bash fails, those of the scripts it runs in-process,
# and of the scripts nuc gate and nuc branch port, left as they pass: a nuc gate that left one of
# the failing ones to CI differs. The self-test of the repository settings sensor lies in the
# GitHub adapter, scripts/host/github/, and the host loop runs it; nuc gate runs the work-measures
# and release-notes sensors in-process.
gate_bash_self_tests_fail_host() {
  gp_self_tests_fail "$1" scripts/host/github/test-sensor-repo-settings.sh
}

# gp_self_tests_fail <dir> <self-test>... — the stub of each self-test that nuc gate runs as bash
# on every tree fails, and so does the stub of each self-test named.
gp_self_tests_fail() {
  local test dir="$1"
  shift
  for test in scripts/test-template-setup.sh scripts/test-normalize-remap.sh "$@" \
    scripts/test-sensor-red-commits.sh scripts/test-git-hooks.sh scripts/test-check-shell.sh; do
    gate_stub_fails "$dir" "$test" || return 1
  done
}

# The scenarios of the host loop (API-gate-blobs-of-latest-known §3): its
# scripts are those of the GitHub adapter, scripts/host/github/, each stubbed but those nuc gate
# runs in-process, and labelled '<host>: <name>.sh'.

# The adapter's check, changed so that it fails: its blob is not the template's, so both run it as
# bash, and fail it by its label.
gate_host_check_fails() {
  gp_project_fails "$1/scripts/host/github/check-github.sh"
}

# The stub of the adapter's self-test fails on main, and a branch changes a file its '# Inputs:'
# line does not name: with --changed, the runner skips it, and a nuc gate that ran it would fail.
gate_host_self_test_unchanged_on_branch() {
  gate_stub_fails "$1" scripts/host/github/test-check-github.sh && gp_commit "$1" stub \
    && gate_readme_on_branch "$1"
}

# A sensor of the adapter whose header says it runs on instruction, edited so that it fails where
# it runs: the host loop does not find it, so neither side runs it.
gate_host_sensor_on_instruction() {
  local sensor="$1/scripts/host/github/sensor-repo-settings.sh"
  grep -q '^# On instruction:' "$sensor" && gp_project_fails "$sensor"
}

# The same sensor, its line '# On instruction:' gone: the host loop finds it, and both fail it.
gate_host_sensor_found() {
  local sensor="$1/scripts/host/github/sensor-repo-settings.sh"
  grep -q '^# On instruction:' "$sensor" || return 1
  sed '/^# On instruction:/d' "$sensor" > "$sensor.edit" && cat "$sensor.edit" > "$sensor" \
    && rm -f "$sensor.edit" && gp_project_fails "$sensor"
}

# The scenarios of CI (API-gate-runs-without-runner §11, §14). Each pull request tags its base and
# its head, 'base' and 'head'.

# The merge CI checks out: main moved past the base CI names by a change of a script, and the branch
# changes a file no self-test names. Against the first parent, the self-test that fails is left
# out; against the base, the change of main would run it.
gate_ci_merge() {
  gp_docs_self_test_fails "$1" && gp_commit "$1" stub && gp_git "$1" tag base \
    && gate_readme_on_branch "$1" && gp_git "$1" tag head && gp_git "$1" switch -q main \
    && echo "# A line main adds." >> "$1/scripts/check-shell.sh" && gp_commit "$1" moved \
    && gp_git "$1" merge -q --no-ff -m merge work
}

# A pull request into main that carries a fixup, on a checkout of its head.
gate_ci_fixup() {
  gp_git "$1" tag base && gp_branch "$1" && echo "A line the branch adds." >> "$1/README.md" \
    && gp_commit "$1" "fixup! readme" && gp_git "$1" tag head
}

# A pull request that changes a script the self-test of check-docs.sh does not name: every self-test
# runs, that one, which fails, among them.
gate_ci_script_changed() {
  gp_docs_self_test_fails "$1" && gp_commit "$1" stub && gp_git "$1" tag base && gp_branch "$1" \
    && echo "# A line the branch adds." >> "$1/scripts/check-shell.sh" \
    && gp_commit "$1" script && gp_git "$1" tag head
}
