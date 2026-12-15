# shellcheck shell=bash
# The edits the gate scenarios make (API-gate-runs-check-all-list §10), sourced by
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
# the failing ones to CI differs.
gate_bash_self_tests_fail() {
  local test
  for test in test-template-setup test-normalize-remap test-sensor-repo-settings \
    test-sensor-work-measures test-sensor-release-notes test-sensor-red-commits test-git-hooks \
    test-check-shell; do
    gate_stub_fails "$1" "scripts/$test.sh" || return 1
  done
}
