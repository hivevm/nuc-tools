# shellcheck shell=bash
# The git states the sensors run on beside the trees of the corpus
# (API-sensors-ported-while-git-only), sourced by scripts/lib/sensor-parity.sh. Each function gets
# a fixture repository on main whose README carries the release line of the template tree it runs
# for and whose nuc.toml turns on no rule, nothing committed yet; it builds the state through
# sp_git. tests/parity/sensors.tsv names the runs.

# overview <dir> <line> — docs/ARCHITECTURE.md with the line, or none for an empty one.
overview() {
  mkdir -p "$1/docs"
  printf '# Architecture\n\n%s\n\nThe rest.\n' "$2" > "$1/docs/ARCHITECTURE.md"
}

# change <dir> <path> <message> — one commit that writes the path.
change() {
  mkdir -p "$(dirname "$1/$2")"
  echo "$3" >> "$1/$2"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m "$3"
}

# changes_since <dir> — after the overview's commit: changes in src/ twice, scripts/, the README, a
# directory that is gone again by the end, docs/ (not counted), and a merge (not counted).
changes_since() {
  change "$1" src/a.rs one
  change "$1" src/b.rs two
  change "$1" scripts/x.sh three
  change "$1" README.md four
  change "$1" gone/x five
  change "$1" docs/more.md six
  sp_git "$1" switch -q -c side
  change "$1" src/side.rs seven
  sp_git "$1" switch -q main
  change "$1" tools/t eight
  sp_git "$1" merge -q --no-ff -m merge side
  sp_git "$1" rm -q -r gone
  sp_git "$1" commit -q -m "nine"
}

revision_no_history() { overview "$1" '**Last design revision:** none yet, due after 1 changes.'; }

revision_not_due() {
  overview "$1" '**Last design revision:** 2026-01-01, due after 50 changes.'
  change "$1" README.md start
  changes_since "$1"
}

revision_due() {
  change "$1" src/old.rs before
  overview "$1" '**Last design revision:** 2026-01-01, due after 3 changes.'
  change "$1" README.md start
  changes_since "$1"
}

# The second revision of a day writes its ordinal after its date.
revision_due_ordinal() {
  overview "$1" '**Last design revision:** 2026-01-01, due after 3 changes.'
  change "$1" README.md start
  change "$1" src/a.rs between
  overview "$1" '**Last design revision:** 2026-01-01 (2), due after 2 changes.'
  change "$1" README.md again
  changes_since "$1"
}

# The fixups among the changes are none of them, one in a ticket branch of a closed spec; a mark
# without a blank after it, and one inside a subject, make no fixup.
revision_fixups() {
  overview "$1" '**Last design revision:** 2026-01-01, due after 2 changes.'
  mkdir -p "$1/docs/plan/s1"
  echo spec > "$1/docs/plan/s1/spec.md"
  change "$1" README.md start
  sp_git "$1" switch -q -c ticket/s1/01-a
  change "$1" src/a.rs one
  change "$1" src/a.rs "fixup! one"
  sp_git "$1" switch -q main
  sp_git "$1" merge -q --no-ff -m "Merge branch 'ticket/s1/01-a'" ticket/s1/01-a
  rm "$1/docs/plan/s1/spec.md"
  change "$1" lib/b.rs close
  change "$1" lib/c.rs "squash! close"
  change "$1" docs/more.md "amend! close"
  change "$1" tools/t "fixup!x"
  change "$1" tools/u "fix: a fixup! inside"
}

# One fixup alone, and the revision not due.
revision_fixup() {
  overview "$1" '**Last design revision:** 2026-01-01, due after 9 changes.'
  change "$1" README.md start
  change "$1" src/a.rs "amend! start"
}

revision_none_yet() {
  overview "$1" '**Last design revision:** none yet, due after 4 changes.'
  change "$1" README.md start
  changes_since "$1"
}

# A date not committed yet counts nothing.
revision_uncommitted() {
  overview "$1" '**Last design revision:** none yet, due after 4 changes.'
  change "$1" README.md start
  changes_since "$1"
  overview "$1" '**Last design revision:** 2026-02-02, due after 4 changes.'
}

revision_no_line() {
  overview "$1" 'No line.'
  change "$1" README.md start
}

revision_no_overview() { change "$1" README.md start; }

revision_unreadable() {
  overview "$1" '**Last design revision:** soon, due after some changes.'
  change "$1" README.md start
}

# revision_planned <dir> <spec>... — the plan of each spec, its spec.md and two tickets, then the
# line of a revision, due after 3 changes, committed after it.
revision_planned() {
  local spec
  for spec in "${@:2}"; do
    mkdir -p "$1/docs/plan/$spec"
    printf 'spec\n' > "$1/docs/plan/$spec/spec.md"
    printf 'one\n' > "$1/docs/plan/$spec/01-a.md"
    printf 'two\n' > "$1/docs/plan/$spec/02-b.md"
  done
  change "$1" README.md plan
  overview "$1" '**Last design revision:** 2026-01-01, due after 3 changes.'
  change "$1" README.md revision
}

# revision_merge <dir> <branch> <message> — merge the branch into main without fast-forward.
revision_merge() {
  sp_git "$1" switch -q main
  sp_git "$1" merge -q --no-ff -m "$3" "$2"
}

# A spec closed by a pull request's merge after two ticket branches' merges, one a pull request's
# and one git's, and a change on main whose message names a ticket of it: from v0.13.0, the count
# leaves out what the spec covers and names it; before, it counts every change.
revision_closed_spec() {
  revision_planned "$1" s1
  sp_git "$1" switch -q -c ticket/s1/01-a
  change "$1" src/a.rs one
  sp_git "$1" rm -q docs/plan/s1/01-a.md
  sp_git "$1" commit -q -m "land ticket"
  revision_merge "$1" ticket/s1/01-a "Merge pull request #1 from o/ticket/s1/01-a"
  sp_git "$1" switch -q -c ticket/s1/02-b
  change "$1" src/b.rs two
  revision_merge "$1" ticket/s1/02-b "Merge branch 'ticket/s1/02-b'"
  change "$1" lib/x.rs "Lands ticket 03 of s1."
  change "$1" tools/t other
  change "$1" src/c.rs other
  sp_git "$1" switch -q -c revise
  change "$1" src/d.rs survey
  sp_git "$1" rm -q docs/plan/s1/spec.md
  sp_git "$1" commit -q -m close
  revision_merge "$1" revise "Merge pull request #3 from o/revise"
  change "$1" src/e.rs after
}

# Four closed specs, each with a change whose message names a ticket of it: the report names three
# and the number of the rest.
revision_closed_specs() {
  local spec
  revision_planned "$1" s1 s2 s3 s4
  for spec in s1 s2 s3 s4; do
    change "$1" "src/$spec.rs" "ticket 01 of $spec"
    sp_git "$1" rm -q "docs/plan/$spec/spec.md"
    sp_git "$1" commit -q -m "close $spec"
  done
  change "$1" tools/t other
}

# A closing merge of a ticket branch of the open spec s2 that also closes s1: from v0.13.1, s1 takes
# none of the commits the merge gives to s2; at v0.13.0, it takes every commit the merge brings in.
revision_closing_gathers() {
  revision_planned "$1" s1 s2
  sp_git "$1" switch -q -c ticket/s2/01-a
  change "$1" src/survey.rs survey
  sp_git "$1" rm -q docs/plan/s1/spec.md
  sp_git "$1" commit -q -m close
  change "$1" src/a.rs work
  sp_git "$1" rm -q docs/plan/s2/01-a.md
  sp_git "$1" commit -q -m "land"
  change "$1" src/b.rs "more, ticket 02 of s2"
  revision_merge "$1" ticket/s2/01-a "Merge pull request #4 from o/ticket/s2/01-a"
  change "$1" tools/t other
}

# tests_on_main <dir> — main with test files of several toolchains and paths git quotes.
tests_on_main() {
  change "$1" src/lib.rs lib
  change "$1" tests/a_test.rs a
  change "$1" tests/moved_test.rs moved
  change "$1" tests/kept_test.rs kept
  change "$1" spec/x.spec.js x
  change "$1" "test dir/my test.py" py
  change "$1" $'t\xc3\xabst/\xc3\xbc.rs' umlaut
  change "$1" src/Widget.java java
}

# tests_branch <dir> — a branch off main that deletes, moves, and adds markers in each toolchain,
# in files of another toolchain, in a file without an extension, in an upper-case extension, and in
# a path the sensor leaves out.
tests_branch() {
  tests_on_main "$1"
  sp_git "$1" switch -q -c feature
  sp_git "$1" rm -q tests/a_test.rs
  sp_git "$1" rm -q $'t\xc3\xabst/\xc3\xbc.rs'
  mkdir -p "$1/src/moved"
  sp_git "$1" mv tests/moved_test.rs src/moved/kept.rs
  sp_git "$1" mv tests/kept_test.rs tests/renamed_test.rs
  sp_git "$1" commit -q -m moves
  change "$1" tests/b_test.rs $'fn x() {}\n#[ignore]\nfn fit() {}'
  change "$1" web/app.test.js $'it.only("x", f)\n  describe.skip(1)\nxit(2)\na.it.only(3)\nfit(4)'
  change "$1" web/UPPER.TS 'test.only(5)'
  change "$1" "test dir/my test.py" '@pytest.mark.skip'
  change "$1" pkg/x_test.go 'func T(t *testing.T) { t.SkipNow() }'
  change "$1" src/Widget.java $'@Disabled\nenabled = false'
  change "$1" src/W.cs 'Skip = "why"'
  change "$1" Makefile '#[ignore]'
  mkdir -p "$1/scripts"
  change "$1" scripts/sensor-tests-kept.sh '#[ignore] it.only('
}

tests_kept_branch() { tests_branch "$1"; }

# The same commits, the change named by its base and head.
tests_kept_named() { tests_branch "$1"; sp_git "$1" tag base main; }

# On main, the merge base is the head.
tests_kept_same() { tests_on_main "$1"; }

# A history without a main: nothing to compare.
tests_kept_no_main() { tests_on_main "$1"; sp_git "$1" branch -q -m trunk; }

# A base that names no commit.
tests_kept_bad_ref() { tests_on_main "$1"; }

# entry <dir> <name> <text> — one commit that writes a backlog entry.
entry() { change "$1" "docs/backlog/$2" "$3"; }

backlog_no_commit() { :; }

backlog_none() { change "$1" README.md start; }

# Entries on main, with and without a heading, one that is no Markdown; a branch that adds one, a
# branch main holds, a branch cut before main deleted an entry, and one that adds an entry main
# has as well.
backlog_branches() {
  entry "$1" one.md $'Intro\n# First entry\n# Later'
  entry "$1" two.md 'no heading'
  entry "$1" notes.txt '# not an entry'
  sp_git "$1" switch -q -c feat/old
  sp_git "$1" switch -q main
  sp_git "$1" rm -q docs/backlog/two.md
  sp_git "$1" commit -q -m gone
  sp_git "$1" switch -q -c feat/new
  entry "$1" three.md $'#  Spaced title\r'
  entry "$1" one-more.md '#'
  sp_git "$1" switch -q -c feat/same main
  entry "$1" one.md 'again'
  sp_git "$1" switch -q main
  sp_git "$1" branch -q merged
}

# origin/main stands behind main: it is the one read.
backlog_origin() {
  entry "$1" one.md '# One'
  sp_git "$1" update-ref refs/remotes/origin/main HEAD
  entry "$1" two.md '# Two'
}

# ticket <dir> <path> <blocked by> <mode> — a ticket file, not committed.
ticket() {
  mkdir -p "$(dirname "$1/$2")"
  printf '# Ticket\n\n## What to build\n\n<!-- a comment\nthat spans -->\n\n## Blocked by\n\n%s\n\n## Mode\n\n%s\n' "$3" "$4" > "$1/$2"
}

plan_none() { change "$1" README.md start; }

plan_tickets() {
  change "$1" README.md start
  ticket "$1" docs/plan/s/01-first.md '- None (can start immediately)' 'unattended: the test decides'
  ticket "$1" docs/plan/s/02-second.md '- docs/plan/s/01-first.md' 'with the human'
  ticket "$1" docs/plan/s/03-third.md $'- docs/plan/s/09-gone.md\n- docs/plan/s/03-third.md' '<!-- x --> unattended'
  ticket "$1" docs/plan/s/04-claimed.md '- None' 'with the human'
  ticket "$1" docs/plan/t/01-remote.md '* docs/plan/s/02-second.md and docs/plan/s/01-first.md' '  unattended'
  ticket "$1" docs/plan/t/02-empty.md '' ''
  printf 'not a ticket\n' > "$1/docs/plan/s/README.md"
  printf 'not a ticket\n' > "$1/docs/plan/s/1-x.md"
  mkdir -p "$1/docs/plan/s/deeper"
  ticket "$1" docs/plan/s/deeper/05-nested.md '- None' 'x'
  ln -s 01-first.md "$1/docs/plan/s/06-link.md"
  sp_git "$1" branch -q ticket/s/04-claimed
  sp_git "$1" update-ref refs/remotes/origin/ticket/t/01-remote HEAD
}

# A ticket whose blocker is a link, which the sensor cannot place.
plan_odd() {
  change "$1" README.md start
  ticket "$1" docs/plan/s/01-first.md '- [second](02-second.md)' 'x'
  ticket "$1" docs/plan/s/02-second.md '- None' 'x'
}

plan_no_mode() {
  change "$1" README.md start
  printf '## Blocked by\n\nNone\n' > "$1/docs/plan/01-flat.md"
  mkdir -p "$1/docs/plan/s"
  printf '## Blocked by\n\nNone\n' > "$1/docs/plan/s/01-a.md"
}

# workflow <dir> <name> <text> — a workflow file, not committed.
workflow() {
  mkdir -p "$1/.github/workflows"
  printf '%s\n' "$3" > "$1/.github/workflows/$2"
}

refs_none() { change "$1" README.md start; }

# Every form and every finding, in a .yml and a .yaml, a hidden workflow and a directory the glob
# lists, a comment, quotes, a carriage return, and a byte that is no UTF-8.
refs_mixed() {
  workflow "$1" b.yml $'jobs:\n  x:\n    steps:\n      - uses: actions/checkout@v4\n      - uses: "a/b@1.2.3"  # pinned\n      - uses: c/d@0123456789abcdef0123456789abcdef01234567\n      - uses: e/f@main\n      - uses: ./local\n      - uses: docker://alpine\n      - uses: docker://host:5000/img:1\n      - uses: g/h\n      # - uses: i/j@main\n      - uses: \'k/l@v2\'\r\n        run: |\n          uses: m/n@\xff\n'
  workflow "$1" a.yaml $'steps:\n  - uses: o/p@v1#x'
  workflow "$1" .hidden.yml $'- uses: q/r@main'
  mkdir -p "$1/.github/workflows/dir.yml"
}

# One form alone, a major tag, with a Dependabot entry for the actions.
refs_major() {
  workflow "$1" ci.yml $'- uses: a/b@v4\n- uses: c/d@3'
  printf 'version: 2\nupdates:\n  - package-ecosystem: "github-actions"\n' > "$1/.github/dependabot.yml"
}

refs_sha() { workflow "$1" ci.yml $'- uses: a/b@0123456789abcdef0123456789abcdef01234567'; }

# The identifier of the fixture's NUC- ADR, assembled so that no reader of references reads one.
PLAIN_NUC="NUC""-rule-y"

# plain_main <dir> — main with AGENTS.md and ADRs named by category, the base's among them, a draft,
# and a numbered one the sensor does not read, each section with one short paragraph, as the
# template's self-test of the sensor builds it; then the branch work.
plain_main() {
  mkdir -p "$1/docs/adr"
  printf '# Agent Guide\n\n## 1. Rules\n\n- The human decides.\n- Old line that says should.\n' > "$1/AGENTS.md"
  local name
  for name in FIX-rule-x "$PLAIN_NUC" 0001-old draft-new; do
    printf '# %s: X\n\n- **Status:** accepted\n\n## Context\n\nThe human decides.\n\n## Decision\n\nThe human decides.\n\n## Enforcement\n\nThe human decides.\n' \
      "$name" > "$1/docs/adr/$name.md"
  done
  sp_git "$1" add -A
  sp_git "$1" commit -q -m start
  sp_git "$1" switch -q -c work
}

# plain_after <dir> <file> <heading> <text> — the text as a paragraph right after the heading, not
# committed.
plain_after() {
  T="$4" awk -v h="$3" '{ print } $0 == h { print ""; print ENVIRON["T"] }' "$1/$2" > "$1/$2.new"
  mv "$1/$2.new" "$1/$2"
}

# plain_glossary <dir> — a glossary whose entries list words under _Avoid:_ in each form the reader
# takes: a qualifier, a wrapped item, items it cannot read, and a sub-list.
# shellcheck disable=SC2016 # the backticks are Markdown, not a command substitution
plain_glossary() {
  mkdir -p "$1/docs"
  printf '%s\n' '# Glossary' '' 'One term per concept; list under _Avoid:_ the synonyms it displaces.' '' \
    '- **Git hook** — a script git runs.' '  _Avoid:_ hook script, trigger.' \
    '- **Node shape** — the form in which a node is drawn.' '  _Avoid:_ *shape* alone, figure.' \
    '- **Loop** — an edge from a node back to itself.' '  _Avoid:_ self-edge in prose, self-loop.' \
    '- **Culling** — leaving out what lies outside the viewport.' \
    '  _Avoid:_ frustum culling, outside the wording of the constraint that requires it.' \
    '- **Chapter** — a part of the book.' '  _Avoid:_ include' '  file, part,' '  ci/cd.' \
    '- **User interface** — what a human sees.' '  _Avoid:_ UI, daemon; `pin`, -flag, Größe.' \
    '- **Ticket** — one slice of work.' '  _Avoid:_ story,' '  - kept apart from boards,' '    lanes.' \
    '- **Spec** — the destination of a feature.' '  It is disposable.' '  _Avoid:_ epic, <placeholder>.' \
    > "$1/docs/GLOSSARY.md"
}

# plain_added <dir> — on the branch, rules added in every form the reader tells apart,
# committed: long sentences, soft modal verbs, and avoided words in prose, in italics, in
# code spans, wrapped, in fences, in quotes, in identifiers, and across a paragraph.
# shellcheck disable=SC2016 # the backticks and the dollar sign are Markdown and the rule's text
plain_added() {
  local long="The session that reads this rule before it starts any work must find every single word of it in the glossary and must also know who acts here."
  plain_glossary "$1"
  printf '# ADRs\n\n## Categories\n\n- **UI** — K.\n' > "$1/docs/adr/README.md"
  plain_after "$1" AGENTS.md "## 1. Rules" "$(printf -- '- The session should read the glossary.\n- **Plain.** Say *must*; _should_ leaves the reader guessing.\n- **Cache.** A session writes with *write\n  mode*, and it could flush before the *next* run.\n- **Stop.** Run `make it so it\n  should stop` first.\n- The run_should_stop flag might be set.\n> A quote that should not count.\n- Compute a * b from $_ENV, and then\n  run a hook script.\n- Each Trigger runs.')"
  plain_after "$1" docs/adr/FIX-rule-x.md "## Decision" "$(printf '%s\n%s\n\n%s\n\n%s\n\n%s\n%s\n\n%s\n\n%s\n\n%s' \
    "$long" "${long%% before it*}" "before it${long#* before it}" \
    "${long/ any work / any [\`docs/GLOSSARY.md\`](docs/GLOSSARY.md). Then it }" \
    "It runs a hook" "  script before each commit, and the shape of the node shape." \
    "Each glyph, self-edge, frustum culling, include file, story, and lanes; the UI and [UI-some-view](UI-some-view.md) and NUC-container-hides-host-daemon and xNUC-a-b-daemon run." \
    "It runs on each hook" "Script authors read it. A card, an epic, Größe, and a pin.")"
  plain_after "$1" docs/adr/FIX-rule-x.md "## Enforcement" "$(printf '````md\n```sh\nit should run\n````\n\nIt might run.\n\n```md\n## Notes\n```\n\nIt ideally runs.')"
  plain_after "$1" docs/adr/FIX-rule-x.md "## Context" "$long It should run."
  plain_after "$1" "docs/adr/$PLAIN_NUC.md" "## Decision" "Each trigger should run."
  plain_after "$1" docs/adr/0001-old.md "## Decision" "The session should read it, a hook script."
  plain_after "$1" docs/adr/draft-new.md "## Decision" "The check might run."
  printf '%s should\n' "$long" > "$1/README-more.md"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m rules
}

# The rules added on a branch, read against main; the base of zeros reads main's merge base.
plain_branch() { plain_main "$1"; plain_added "$1"; }

# A renamed ADR: the lines its rename changes are read, not the whole file.
plain_rename() {
  plain_main "$1"
  plain_after "$1" docs/adr/FIX-rule-x.md "## Decision" "The session should read it."
  sp_git "$1" commit -q -am decision
  sp_git "$1" branch -q -f main HEAD
  sp_git "$1" mv docs/adr/FIX-rule-x.md docs/adr/FIX-rule-z.md
  sp_git "$1" mv "docs/adr/$PLAIN_NUC.md" docs/adr/FIX-rule-w.md
  plain_after "$1" docs/adr/FIX-rule-w.md "## Enforcement" "It could run."
  sp_git "$1" add -A
  sp_git "$1" commit -q -m rename
}

# The change in the working tree: the committed rules, an uncommitted edit, an untracked ADR, and a
# glossary only the working tree has.
plain_worktree() {
  plain_main "$1"
  plain_added "$1"
  sp_git "$1" rm -q --cached docs/GLOSSARY.md
  sp_git "$1" commit -q -m "no glossary"
  plain_after "$1" AGENTS.md "## 1. Rules" "- It runs a hook script, and it should."
  printf '# FIX-rule-y: Y\n\n## Decision\n\nWe might do it, with each trigger.\n' > "$1/docs/adr/FIX-rule-y.md"
}

# With a head, the glossary is the head's, not the working tree's.
plain_head() { plain_branch "$1"; rm "$1/docs/GLOSSARY.md"; }

# This repository's record on a branch off a main that has none of it: every line is added.
plain_record() {
  change "$1" README.md start
  sp_git "$1" switch -q -c work
  mkdir -p "$1/docs/adr"
  cp "$ROOT"/docs/adr/*.md "$1/docs/adr/"
  cp "$ROOT/AGENTS.md" "$1/AGENTS.md"
  cp "$ROOT/docs/GLOSSARY.md" "$1/docs/GLOSSARY.md"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m record
}

# A change outside the rules: nothing to report.
plain_outside() { plain_main "$1"; change "$1" src/x.rs should; }

# A history without a main: nothing to compare.
plain_no_main() { plain_main "$1"; sp_git "$1" branch -q -D main; }

# A filter on a file outside the rules, as Git LFS names one, the file's stat changed: the bash's
# git runs its clean command, a harmless cat here, and nuc's runs none, with the same report.
plain_filtered() {
  plain_main "$1"
  printf '*.png filter=bait\n' > "$1/.gitattributes"
  printf 'image\n' > "$1/a.png"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m image
  sp_git "$1" config filter.bait.clean cat
  touch -d '+1 min' "$1/a.png"
  plain_after "$1" "docs/adr/FIX-rule-x.md" "## Decision" "It should run a hook script."
}

# A branch that adds an ADR beside an image under a filter, committed and checked out clean, as CI
# runs the gate: no path is deleted, so no rename can pair otherwise, and both report alike.
plain_filtered_added() {
  plain_main "$1"
  printf '*.png filter=bait\n' > "$1/.gitattributes"
  printf '# FIX-rule-n: N\n\n## Decision\n\nIt should run.\n' > "$1/docs/adr/FIX-rule-n.md"
  printf 'image\n' > "$1/d.png"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m "adr and image"
  sp_git "$1" config filter.bait.clean cat
}

# plain_status <dir> <name> <status> <text> — a project ADR with the status, its Decision the text.
plain_status() {
  mkdir -p "$1/docs/adr"
  printf '# %s: X\n\n- **Status:** %s\n\n## Decision\n\n%s\n' "$2" "$3" "$4" > "$1/docs/adr/$2.md"
}

# A long sentence added to a project ADR proposed at the base and accepted on the branch, and to
# one proposed at one commit of the branch only, accepted by the next: from v0.13.0, --require
# fails on both; before, it reports them.
plain_proposed() {
  local long="The session that reads this rule before it starts any work must find every single word of it in the glossary and must also know who acts here."
  plain_status "$1" FIX-rule-x "🟡 proposed" "The human decides."
  plain_status "$1" FIX-rule-z "🟢 accepted" "The human decides."
  sp_git "$1" add -A
  sp_git "$1" commit -q -m start
  sp_git "$1" switch -q -c work
  plain_status "$1" FIX-rule-x "🟢 accepted" "$long"
  plain_status "$1" FIX-rule-z "🟡 proposed" "$long"
  sp_git "$1" commit -q -am proposed
  plain_status "$1" FIX-rule-z "🟢 accepted" "$long"
  sp_git "$1" commit -q -am accepted
}

# The identifier of the fixture's base ADR, assembled so that no reader of references reads one.
BIND_NUC="NUC""-base-rule"

# bind_adr <dir> <name> <status> <applies to> [<body>] — an ADR with a header, and the body after
# it, sections of one paragraph each by default.
bind_adr() {
  mkdir -p "$1/docs/adr"
  printf '# %s: Fixture\n\n- **Status:** %s\n- **Date:** 2026-01-01\n- **Applies to:** %s\n\n%s\n' \
    "${2%.md}" "$3" "$4" \
    "${5:-$'## Context\n\nWhy it came up.\n\n## Decision\n\nWe will do it.\n\n## Alternatives considered\n\n- None.\n\n## Enforcement\n\nA sensor lists it.'}" \
    > "$1/docs/adr/$2"
}

# bind_checks <dir> <a> <b> <one> <two> — a script with checks named by rule key and by number,
# their bodies as given, and an item of the header that carries old keys.
bind_checks() {
  mkdir -p "$1/scripts"
  printf '#!/usr/bin/env bash\n#\n#   t/a\n#   t/b (was: t/old, t/older)\nset -u\n\ncheck_a() {  # t/a\n  %s\n}\n\nhelper() {\n  :\n}\n\ncheck_b() {  # t/b\n  %s\n}\n\ncheck_one() {  # check 1\n  %s\n}\n\ncheck_two() {  # check 2\n  %s\n}\n' \
    "$2" "$3" "$4" "$5" > "$1/scripts/c.sh"
}

# bind_main <dir> — main with ADRs named by category and drafts, beside the numbered ones of an
# older record and an index with its Binding table, which the sensor does not read; and the files
# they name. Then the branch work.
# shellcheck disable=SC2016 # the backticks are Markdown, not a command substitution
bind_main() {
  local d="$1" kind
  for kind in 0 FIX; do
    n() { [[ "$kind" == 0 ]] && printf '%04d-%s.md' "$1" "$2" || printf 'FIX-%s-rule.md' "$2"; }
    bind_adr "$d" "$(n 1 plan)" "🟢 accepted" 'the plan under `docs/plan/` and `README.md`'
    bind_adr "$d" "$(n 2 gone)" "⚪ superseded" 'everything under `src/`'
    bind_adr "$d" "$(n 3 code)" "🟡 proposed" 'the code under `src/`, and the `pull request` template'
    bind_adr "$d" "$(n 4 graph)" "🟢 accepted" 'the graph of `crates/engine/src/graph.rs`, the root `crates/engine/src/lib.rs`, and `build.rs`'
    bind_adr "$d" "$(n 5 numbers)" "🟢 accepted" 'checks 2 of `scripts/c.sh`'
    bind_adr "$d" "$(n 6 keys)" "🟢 accepted" 'the rules `t/c`, `t/older`, and `t/x` of `scripts/c.sh`'
    bind_adr "$d" "$(n 7 names)" "🟢 accepted" 'the `Makefile`, the hooks under `.githooks`, `docs/über.md`, `odd"name.txt`, and the `plan-feature` skill'
    bind_adr "$d" "$(n 8 fenced)" "🟢 accepted" '`tools/`, `lib/x.sh`, and `Makefile`' \
      $'## Decision\n\nWe will fence.\n\n```md\n## Notes\n\nInside the fence.\n```\n\nAfter the fence.\n\n## Enforcement\n\nIt holds.\n\n## Decision\n\nA second one.'
    bind_adr "$d" "$(n 9 rejected)" "🔴 rejected" '`Makefile`'
    bind_adr "$d" "$(n 10 first)" "🟢 accepted" 'checks 1 and 3 of `scripts/c.sh`'
    bind_adr "$d" "$(n 11 akey)" "🟢 accepted" 'the rule `t/a` of `scripts/c.sh`'
  done
  bind_adr "$d" draft-new.md "🟡 proposed" 'the tools under `tools/` and the rule `t/b` of `scripts/c.sh`'
  bind_adr "$d" "$BIND_NUC.md" "🟡 proposed" 'every ADR, `scripts/base.sh`'
  printf '# ADRs\n\n## Mechanics\n\nHow the record is kept.\n\n### Binding\n\n| ADR | Title | Applies to |\n|---|---|---|\n| [0001](0001-plan.md) | Plan | the plan under `docs/plan/` and `README.md` |\n| [0003](0003-code.md) | Code |  the code under `src/`  |\n| [0008](0008-fenced.md) | Fenced | `tools/`, `lib/x.sh`, and `Makefile` |\n| [0099](0099-gone.md) | Gone | a row only |\n\n## Later\n\n| [0098](x.md) | After | after the table |\n' \
    > "$d/docs/adr/README.md"
  mkdir -p "$d/docs/plan" "$d/src" "$d/crates/engine/src/lib" "$d/build" "$d/.githooks" "$d/tools"
  printf 'plan\n' > "$d/docs/plan/README.md"
  printf 'code\n' > "$d/src/app.sh"
  printf 'old\n' > "$d/src/old.sh"
  printf 'x\n' > "$d/crates/engine/src/lib/part.rs"
  printf 'x\n' > "$d/build/asset.txt"
  printf 'all:\n' > "$d/Makefile"
  printf 'x\n' > "$d/.githooks/pre-push"
  printf 'ü\n' > "$d/docs/über.md"
  bind_checks "$d" : : : :
  sp_git "$d" add -A
  sp_git "$d" commit -q -m base
  sp_git "$d" switch -q -c work
}

# bind_changes <dir> — on the branch, committed: a path under a directory, a module of a Rust file,
# files under the directories of a library root and a build script, a file that only begins like
# one named, five files under one directory, paths git quotes, a deletion, and edits inside a check
# of each kind.
bind_changes() {
  local d="$1" i
  printf 'more\n' >> "$d/docs/plan/README.md"
  mkdir -p "$d/crates/engine/src/graph"
  printf 'mod\n' > "$d/crates/engine/src/graph/hit.rs"
  printf 'more\n' >> "$d/crates/engine/src/lib/part.rs"
  printf 'more\n' >> "$d/build/asset.txt"
  printf 'x\n' > "$d/README.md.bak"
  for i in 1 2 3 4 5; do printf '%s\n' "$i" > "$d/src/f$i.sh"; done
  printf 'more\n' >> "$d/docs/über.md"
  printf 'x\n' > "$d/odd\"name.txt"
  printf 'x\n' > "$d/tab	name.txt"
  sp_git "$d" rm -q src/old.sh
  bind_checks "$d" : true : true
  sp_git "$d" add -A
  sp_git "$d" commit -q -m changes
}

# The committed change, and in the working tree an edit between two checks, an ADR flipped, and an
# untracked file.
# shellcheck disable=SC2016 # the backticks are Markdown, not a command substitution
bind_branch() {
  bind_main "$1"
  bind_changes "$1"
  printf 'more\n' >> "$1/Makefile"
  printf 'new\n' > "$1/tools/new.sh"
  bind_adr "$1" FIX-plan-rule.md "🔴 rejected" 'the plan under `docs/plan/` and `README.md`'
  bind_adr "$1" 0001-plan.md "🔴 rejected" 'the plan under `docs/plan/` and `README.md`'
}

# An edit inside the check of the rule t/b alone, in the working tree: it binds the ADR that names
# its old key, and no ADR that names only another rule.
bind_inside_key() {
  bind_main "$1"
  bind_checks "$1" : true : :
  printf 'more\n' >> "$1/.githooks/pre-push"
}

# An edit inside the function of the numbered check 1 alone: it lies outside every check of a rule
# key, so every ADR that names the file, whole or by its rules, binds.
bind_inside_number() {
  bind_main "$1"
  bind_checks "$1" : : true :
}

# The last line deleted, its next line past the end of the file: every ADR that names it binds.
bind_tail() {
  bind_main "$1"
  sed '$d' "$1/scripts/c.sh" > "$1/c.sh.tmp" && cat "$1/c.sh.tmp" > "$1/scripts/c.sh" && rm "$1/c.sh.tmp"
}

# On main, nothing changed.
bind_same() { bind_main "$1"; sp_git "$1" switch -q main; }

# A history without a main: nothing to compare.
bind_no_main() { bind_main "$1"; sp_git "$1" branch -q -D main; }

# A proposed ADR that supersedes two, its Supersedes field wrapped, beside an accepted one that
# supersedes the first, an Applies to wrapped after a list of paths, and one joined by 'or': from
# v0.13.0 the report lists the paths the proposed one drops, a directory with its slash, and from
# v0.13.1 --sections prints neither Applies to as prose.
# shellcheck disable=SC2016 # the backticks are Markdown, not a command substitution
bind_drops() {
  local body=$'## Decision\n\nWe will.\n\n## Enforcement\n\nA sensor lists it.'
  bind_adr "$1" FIX-a-rule.md "🟢 accepted" '`src/a.rs`, `src/b.rs`, `tools/`, and `docs/x/y.md`'
  bind_adr "$1" FIX-b-rule.md "🟢 accepted" '`a.sh` or `b c`'
  bind_adr "$1" FIX-c-rule.md "🟡 proposed" '`src/a.rs` and `docs/x/`' \
    $'- **Supersedes:** [FIX-a-rule](FIX-a-rule.md), and\n  FIX-b-rule\n\n'"$body"
  bind_adr "$1" FIX-d-rule.md "🟢 accepted" '`x`' $'- **Supersedes:** FIX-a-rule\n\n'"$body"
  bind_adr "$1" FIX-e-rule.md "🟢 accepted" $'`src/a.rs`, `src/b.rs`, and\n  the `plan-feature` skill'
  printf '# ADRs\n\n## Categories\n\n- **FIX** — fixtures.\n' > "$1/docs/adr/README.md"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m record
  sp_git "$1" switch -q -c work
  change "$1" zzz work
}

# This repository's record and checks on a branch off a main that has them, the branch editing
# inside a rule's check, a source file, and the parity harness.
bind_record() {
  mkdir -p "$1/docs/adr" "$1/scripts" "$1/src/shell" "$1/tests/parity"
  cp "$ROOT"/docs/adr/*.md "$1/docs/adr/"
  cp "$ROOT/scripts/check-docs.sh" "$1/scripts/check-docs.sh"
  printf 'x\n' > "$1/src/shell/git.rs"
  printf 'x\n' > "$1/tests/parity/corpus.toml"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m record
  sp_git "$1" switch -q -c work
  awk '/^check_relative_links\(\)/ { c = 1 } c && /^}/ { print "  : # edited"; c = 0 } { print }' \
    "$1/scripts/check-docs.sh" > "$1/check-docs.new"
  mv "$1/check-docs.new" "$1/scripts/check-docs.sh"
  printf 'y\n' >> "$1/src/shell/git.rs"
  printf 'y\n' >> "$1/tests/parity/corpus.toml"
  sp_git "$1" commit -q -am edits
}

# A filter on a file outside the record, as Git LFS names one, the file older than the index by
# whole seconds and its stat unchanged: neither stat-dirty nor racily clean, so the bash's git runs
# no clean command for it, and nuc refuses nothing, with the same report. nuc refuses a stat-dirty
# or racily clean one, which tests/contract.rs holds.
bind_filtered() {
  bind_main "$1"
  printf '*.png filter=bait\n' > "$1/.gitattributes"
  printf 'image\n' > "$1/a.png"
  touch -d '-1 min' "$1/a.png"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m image
  sp_git "$1" config filter.bait.clean cat
  printf 'more\n' >> "$1/src/app.sh"
}

# bind_gitlink_staged <dir> [<ignore>] — on main, a submodule that is not checked out, an empty
# directory as git leaves it, its .gitmodules entry ignoring as given; then another commit of it
# staged, not committed.
bind_gitlink_staged() {
  local first
  bind_main "$1"
  sp_git "$1" switch -q main
  first="$(sp_git "$1" rev-parse HEAD)"
  mkdir -p "$1/tools/sub"
  printf '[submodule "tools/sub"]\n\tpath = tools/sub\n\turl = ./sub.git\n' > "$1/.gitmodules"
  [[ -z "${2:-}" ]] || printf '\tignore = %s\n' "$2" >> "$1/.gitmodules"
  sp_git "$1" add .gitmodules
  sp_git "$1" update-index --add --cacheinfo "160000,$first,tools/sub"
  sp_git "$1" commit -q -m submodule
  sp_git "$1" update-index --cacheinfo "160000,$(sp_git "$1" rev-parse HEAD),tools/sub"
}

# The staged commit of a submodule not checked out is a change; under ignore = all it is none, as
# the repository's setting has git read it.
bind_gitlink() { bind_gitlink_staged "$1"; }
bind_gitlink_ignored() { bind_gitlink_staged "$1" all; }

# bind_sub <dir> [<ignore>] — on main, a submodule checked out at tools/sub, cloned from a
# repository in the git directory with a file a.md, its .gitmodules entry ignoring as given, all
# committed; the working tree changes nothing else.
bind_sub() {
  local src="$1/.git/sub-src"
  bind_main "$1"
  sp_git "$1" switch -q main
  git init -q -b main "$src"
  printf 'a\n' > "$src/a.md"
  sp_git "$src" add -A
  sp_git "$src" commit -q -m sub
  sp_git "$1" -c protocol.file.allow=always submodule -q add "$src" tools/sub
  [[ -z "${2:-}" ]] || sp_git "$1" config -f .gitmodules submodule.tools/sub.ignore "$2"
  sp_git "$1" add -A
  sp_git "$1" commit -q -m submodule
}

# bind_sub_moved_in <dir> — a commit of the submodule's own on top of the one recorded.
bind_sub_moved_in() {
  printf 'b\n' > "$1/tools/sub/b.md"
  sp_git "$1/tools/sub" add -A
  sp_git "$1/tools/sub" commit -q -m moved
}

# A submodule checked out reads as git reads its status, under the effective ignore setting of
# .gitmodules and the configuration: clean it is no change; an untracked file, a changed file, and
# a commit of its own each make it one, unless ignore says otherwise.
bind_sub_clean() { bind_sub "$1"; }
bind_sub_untracked() { bind_sub "$1"; printf 'n\n' > "$1/tools/sub/new.md"; }
bind_sub_changed() { bind_sub "$1"; printf 'c\n' >> "$1/tools/sub/a.md"; }
bind_sub_moved() { bind_sub "$1"; bind_sub_moved_in "$1"; }
bind_sub_untracked_ignored() { bind_sub "$1" untracked; printf 'n\n' > "$1/tools/sub/new.md"; }
bind_sub_changed_ignored() { bind_sub "$1" dirty; printf 'c\n' >> "$1/tools/sub/a.md"; }
bind_sub_moved_ignored() { bind_sub "$1" all; bind_sub_moved_in "$1"; }
bind_sub_config_ignored() {
  bind_sub "$1"
  sp_git "$1" config diff.ignoreSubmodules dirty
  printf 'c\n' >> "$1/tools/sub/a.md"
}
bind_sub_config_overridden() {
  bind_sub "$1" none
  sp_git "$1" config diff.ignoreSubmodules all
  printf 'c\n' >> "$1/tools/sub/a.md"
}

# A submodule checked out within the submodule, changed there: the outer one is a change.
bind_sub_nested() {
  local nested="$1/.git/nested-src"
  bind_sub "$1"
  git init -q -b main "$nested"
  printf 'x\n' > "$nested/x.md"
  sp_git "$nested" add -A
  sp_git "$nested" commit -q -m nested
  sp_git "$1/tools/sub" -c protocol.file.allow=always submodule -q add "$nested" inner
  sp_git "$1/tools/sub" commit -q -m inner
  sp_git "$1" add tools/sub
  sp_git "$1" commit -q -m inner
  printf 'c\n' >> "$1/tools/sub/inner/x.md"
}

# rb_note <dir> <name> <text> — a hand-off under notes/, which no commit carries, its text as
# printf's %b reads it.
rb_note() {
  mkdir -p "$1/notes"
  printf '%b\n' "$3" > "$1/notes/$2"
}

# rb_adr <dir> <name> <status> <date> <body> — an ADR with a header and a body of one paragraph.
rb_adr() {
  mkdir -p "$1/docs/adr"
  printf '# %s: Fixture\n\n- **Status:** %s\n- **Date:** %s\n- **Deciders:** t\n\n%s\n' \
    "${2%.md}" "$3" "$4" "$5" > "$1/docs/adr/$2"
}

# rb_commit <dir> <message> — commit everything the working tree changed.
rb_commit() {
  sp_git "$1" add -A
  sp_git "$1" commit -q -m "$2"
}

# rb_main <dir> — main with an ADR of each record, numbered and named by category, and the index,
# tagged base; then the branch work, notes/ left untracked.
rb_main() {
  printf 'notes/\n' >> "$1/.git/info/exclude"
  rb_adr "$1" 0001-rule.md "🟡 proposed" 2026-01-01 "We will do it."
  rb_adr "$1" FIX-rule.md "🟡 proposed" 2026-01-01 "We will do it."
  printf '# ADRs\n\n| ADR | Title |\n|---|---|\n' > "$1/docs/adr/README.md"
  rb_commit "$1" base
  sp_git "$1" tag base
  sp_git "$1" switch -q -c work
}

# rb_branch <dir> — on the branch, linearly: the text of both ADRs with five other paths; their
# Status and Date lines with code; the index with code; ADRs whose names git quotes or awk splits,
# with paths git quotes; an ADR's text alone; and a fix. The hand-offs name the head in the ways a
# line may, an earlier commit with a comma after it, and what binds nothing, a tag at the head named
# like a hash, which git prefers to the object, among it.
rb_branch() {
  local d="$1" i head
  rb_main "$d"
  rb_adr "$d" 0001-rule.md "🟡 proposed" 2026-01-01 "We will do it, narrowed."
  rb_adr "$d" FIX-rule.md "🟡 proposed" 2026-01-01 "We will do it, narrowed."
  mkdir -p "$d/src"
  for i in a b c d e; do printf '%s\n' "$i" > "$d/src/$i.py"; done
  rb_commit "$d" "narrow and implement"
  rb_adr "$d" 0001-rule.md "🟢 accepted" 2026-02-01 "We will do it, narrowed."
  rb_adr "$d" FIX-rule.md "🟢 accepted" 2026-02-01 "We will do it, narrowed."
  printf 'more\n' >> "$d/src/a.py"
  rb_commit "$d" "accept"
  printf '| [0001](0001-rule.md) | Rule |\n' >> "$d/docs/adr/README.md"
  printf 'more\n' >> "$d/src/b.py"
  rb_commit "$d" "index"
  rb_adr "$d" "0002-a b.md" "🟡 proposed" 2026-01-01 "Spaced."
  rb_adr "$d" "FIX-a b.md" "🟡 proposed" 2026-01-01 "Spaced."
  rb_adr "$d" "0003-ü.md" "🟡 proposed" 2026-01-01 "Umlaut."
  rb_adr "$d" "FIX-ü.md" "🟡 proposed" 2026-01-01 "Umlaut."
  printf 'x\n' > "$d/src/ü.py"
  printf 'x\n' > "$d/src/tab	name.py"
  rb_commit "$d" "names — über"
  rb_adr "$d" FIX-rule.md "🟢 accepted" 2026-02-01 "We will do it, reworded."
  rb_commit "$d" "reword"
  printf 'fix\n' >> "$d/src/c.py"
  rb_commit "$d" "fix after review"
  head="$(sp_git "$d" rev-parse --short HEAD)"
  rb_note "$d" at-head.md "## Review\n\n- Reviewed at: \`$head\` (the head)"
  rb_note "$d" earlier.md "* Reviewed at: $(sp_git "$d" rev-parse HEAD~2), before the fixes"
  rb_note "$d" upper.md "Reviewed at: $(sp_git "$d" rev-parse HEAD | cut -c1-12 | tr a-f A-F)"
  rb_note "$d" crlf.md "Summary.\r\n\r\nReviewed at:\t$head\r"
  rb_note "$d" name.md "Reviewed at: work"
  rb_note "$d" base.md "Reviewed at: $(sp_git "$d" rev-parse --short base)"
  rb_note "$d" none.md "No review line.\nReviewed at:\nReviewed at: \`\`"
  rb_note "$d" bogus.md "Reviewed at: 0123456789abc"
  rb_note "$d" first.md "- Reviewed at: HEAD\n- Reviewed at: $head"
  sp_git "$d" tag abcdef0
  rb_note "$d" ref.md "Reviewed at: abcdef0"
}

# rb_merges <dir> — on the branch: a topic merged with a review at its tip, one reviewed before its
# last commit, which mixes ADR text with code, one without a line, a commit outside a merge, and
# main, which gained a commit, taken up by a merge.
rb_merges() {
  local d="$1"
  rb_main "$d"
  sp_git "$d" switch -q -c topic1
  change "$d" src/one.py one
  change "$d" src/one.py two
  sp_git "$d" switch -q work
  sp_git "$d" merge -q --no-ff -m "Merge topic1" \
    -m "## Review" -m "- Reviewed at: \`$(sp_git "$d" rev-parse --short topic1)\`" topic1
  sp_git "$d" switch -q -c topic2
  change "$d" src/two.py three
  rb_adr "$d" FIX-rule.md "🟡 proposed" 2026-01-01 "We will do it, mixed."
  printf 'four\n' >> "$d/src/two.py"
  rb_commit "$d" "mixed on the topic"
  sp_git "$d" switch -q work
  sp_git "$d" merge -q --no-ff -m "Merge topic2" \
    -m "Reviewed at: $(sp_git "$d" rev-parse --short topic2~1)" topic2
  sp_git "$d" switch -q -c topic3
  change "$d" src/three.py five
  sp_git "$d" switch -q work
  sp_git "$d" merge -q --no-ff -m "Merge topic3" topic3
  change "$d" src/direct.py six
  sp_git "$d" switch -q main
  change "$d" main.txt seven
  sp_git "$d" switch -q work
  sp_git "$d" merge -q --no-ff -m "Merge branch 'main' into work" main
  rb_note "$d" at-head.md "Reviewed at: $(sp_git "$d" rev-parse --short HEAD)"
  rb_note "$d" earlier.md "Reviewed at: $(sp_git "$d" rev-parse --short HEAD~2)"
  rb_note "$d" none.md "No review line."
}

# A history apart from main, its root commit the text of an ADR with code and the README, whose
# release line nuc reads: --root lists it.
rb_orphan() {
  rb_main "$1"
  sp_git "$1" switch -q --orphan orphan
  sp_git "$1" checkout main -- README.md
  rb_adr "$1" FIX-other.md "🟡 proposed" 2026-01-01 "Apart."
  printf 'x\n' > "$1/apart.py"
  rb_commit "$1" "apart"
  change "$1" apart.py more
  rb_note "$1" root.md "Reviewed at: $(sp_git "$1" rev-parse --short HEAD~1)"
  rb_note "$1" fold.md "- Reviewed at: $(sp_git "$1" rev-parse HEAD)\n- Folded from: \
$(sp_git "$1" rev-parse HEAD), tree $(sp_git "$1" rev-parse 'HEAD^{tree}'), base \
$(sp_git "$1" rev-parse main)"
  rb_note "$1" lost.md "- Reviewed at: $(sp_git "$1" rev-parse HEAD)\n- Folded from: \
abcdef0, tree $(sp_git "$1" rev-parse 'HEAD^{tree}'), base $(sp_git "$1" rev-parse main)"
}

# rb_fold <dir> — on the branch, a commit and its fixup folded into one commit of the same tree on
# the same base. The hand-offs name the fold on 'Folded from:': as a list item and at the left
# margin; with the base's tree; with a base of main's history it does not stand on, the folded head
# found or not; without tree and base; and with a tree and a folded head no clone holds.
rb_fold() {
  local d="$1" folded tree base head other
  rb_main "$d"
  change "$d" src/a.py work
  change "$d" src/a.py "fixup! work"
  folded="$(sp_git "$d" rev-parse HEAD)" tree="$(sp_git "$d" rev-parse 'HEAD^{tree}')"
  base="$(sp_git "$d" rev-parse base)" other="$(sp_git "$d" rev-parse 'base^{tree}')"
  sp_git "$d" reset -q --soft base
  sp_git "$d" commit -q -m work
  head="$(sp_git "$d" rev-parse --short HEAD)"
  rb_note "$d" kept.md "- Reviewed at: $head\n- Folded from: \`$folded\`, tree $tree, base ${base:0:9}"
  rb_note "$d" margin.md "Folded from: $folded, tree $tree, base $base\nReviewed at: $head"
  rb_note "$d" tree.md "- Reviewed at: $head\n- Folded from: abcdef0, tree $other, base $base"
  rb_note "$d" own-tree.md "- Reviewed at: $head\n- Folded from: ${folded:0:7}, tree $other, base $base"
  rb_note "$d" base.md "- Reviewed at: $head\n- Folded from: abcdef0, tree $tree, base $head"
  rb_note "$d" own-base.md "- Reviewed at: $head\n- Folded from: $folded, tree $tree, base $folded"
  rb_note "$d" bare.md "- Reviewed at: $head\n- Folded from: $folded"
  rb_note "$d" lost.md "- Reviewed at: $head\n- Folded from: abcdef0123, tree 1234567890abcdef, base $base"
}

# rb_fields <dir> — on the branch, one commit; a pull request template with a comment, a field in
# bold, and a heading of the project's own; hand-offs whose 'Reviewed at:' continues prose, stands
# in a comment or a fence, or follows a field at the left margin, and one whose inline code quotes
# a comment's opener.
rb_fields() {
  local d="$1" head
  rb_main "$d"
  mkdir -p "$d/.github"
  printf '%s\n' '<!-- The hand-off.' '- Hidden: inside -->' '' '## Summary' '' '- Tests:' \
    '- Demo:  <!-- where a test cannot show it' '  - Gone: still inside -->' '' '## Doubts' '' \
    '- **Bold:**' '' '## Review' '' '- Reviewed at:' > "$d/.github/PULL_REQUEST_TEMPLATE.md"
  printf '.github/\n' >> "$d/.git/info/exclude"
  change "$d" src/a.py work
  head="$(sp_git "$d" rev-parse --short HEAD)"
  rb_note "$d" prose.md "## Review\n\nA sentence that wraps\nReviewed at: $head by accident."
  rb_note "$d" comment.md "## Summary\n\n- Tests: none\n<!--\n- Demo: none\n-->\n- Reviewed at: $head"
  rb_note "$d" fence.md "\`\`\`\n- Reviewed at: $head\n\`\`\`"
  rb_note "$d" trailer.md "## Summary\n\nTests: none\nReviewed at: $head\n\n## Doubts\n\n- **Bold:** x\n## Review"
  rb_note "$d" code.md "## Summary\n\nQuote \`<!--\` here.\n\n- Tests: x\n- Demo: y\n\n## Doubts\n\n- **Bold:** z\n\n## Review\n\n- Reviewed at: $head"
}

# rb_handoff <dir> <message> <trailer>... — an empty commit at the head, a hand-off commit where
# its trailers make it one.
rb_handoff() {
  local d="$1" message="$2" trailer args=()
  shift 2
  for trailer in "$@"; do args+=(--trailer "$trailer"); done
  sp_git "$d" commit -q --allow-empty -m "$message" ${args[@]+"${args[@]}"}
}

# rb_reviewed <dir> <commit> — the trailers of a hand-off commit that reviewed the commit: its tree
# and its merge base with main, one a line.
rb_reviewed() {
  printf 'Reviewed-tree: %s\nReviewed-base: %s\n' "$(sp_git "$1" rev-parse "$2^{tree}")" \
    "$(sp_git "$1" merge-base "$2" main)"
}

# rb_commits <dir> — a branch from base for each way the hand-off commit of v0.13.1 binds: at the
# head, kept by a fold, fixes before it and a commit after it, a moved base, a trailer missing, a
# hand-off that changes files, a tree no commit has, values in backticks, upper case, and a
# carriage return, a ticket's hand-off on a feat/ branch with its base as written, and the
# feat/ branch's own after it, a merge and an ADR mixed with code beside a hand-off, and a history
# apart from main. 'tip' tags where the feat/ branch starts, 'moved' a base the branch moved to.
rb_commits() {
  local d="$1" x h tree
  local -a t
  rb_main "$d"
  sp_git "$d" switch -q -c h-head base
  change "$d" src/a.py first
  change "$d" src/b.py second
  mapfile -t t < <(rb_reviewed "$d" HEAD)
  rb_handoff "$d" "docs(handoff): at the head" "${t[@]}"
  h="$(sp_git "$d" rev-parse HEAD)"
  sp_git "$d" switch -q -c h-fold
  sp_git "$d" reset -q --soft base
  sp_git "$d" commit -q -m "feat: one topic"
  sp_git "$d" cherry-pick --allow-empty --keep-redundant-commits "$h" > /dev/null
  sp_git "$d" switch -q -c h-fixes base
  change "$d" src/a.py reviewed
  x="$(sp_git "$d" rev-parse HEAD)"
  change "$d" src/b.py "fix one"
  change "$d" src/c.py "fix two"
  mapfile -t t < <(rb_reviewed "$d" "$x")
  rb_handoff "$d" "docs(handoff): before the fixes" "${t[@]}"
  change "$d" src/d.py "after the hand-off"
  sp_git "$d" switch -q -c h-moved base
  change "$d" main.txt "main moves"
  sp_git "$d" tag moved
  change "$d" src/a.py reviewed
  rb_handoff "$d" "docs(handoff): on the old base" \
    "Reviewed-tree: $(sp_git "$d" rev-parse 'HEAD^{tree}')" "Reviewed-base: $(sp_git "$d" rev-parse base)"
  sp_git "$d" switch -q -c h-no-tree base
  change "$d" src/a.py reviewed
  rb_handoff "$d" "docs(handoff): no tree" "Reviewed-base: $(sp_git "$d" rev-parse base)"
  sp_git "$d" switch -q -c h-no-base base
  change "$d" src/a.py reviewed
  rb_handoff "$d" "docs(handoff): no base" "Reviewed-tree: $(sp_git "$d" rev-parse 'HEAD^{tree}')" \
    "Reviewed-base: none"
  sp_git "$d" switch -q -c h-files base
  change "$d" src/a.py reviewed
  printf 'staged\n' > "$d/src/b.py"
  sp_git "$d" add -A
  sp_git "$d" commit -q -m "docs(handoff): with a change" \
    --trailer "Reviewed-tree: $(sp_git "$d" rev-parse 'HEAD^{tree}')" \
    --trailer "Reviewed-base: $(sp_git "$d" rev-parse base)"
  sp_git "$d" switch -q -c h-changed base
  change "$d" src/a.py reviewed
  mapfile -t t < <(rb_reviewed "$d" HEAD)
  rb_handoff "$d" "docs(handoff): then folded with a change" "${t[@]}"
  h="$(sp_git "$d" rev-parse HEAD)"
  sp_git "$d" reset -q --soft base
  printf 'changed in the fold\n' > "$d/src/a.py"
  sp_git "$d" add -A
  sp_git "$d" commit -q -m "feat: one topic, changed"
  sp_git "$d" cherry-pick --allow-empty --keep-redundant-commits "$h" > /dev/null
  sp_git "$d" switch -q -c h-cased base
  change "$d" src/a.py reviewed
  tree="$(sp_git "$d" rev-parse 'HEAD^{tree}')"
  rb_handoff "$d" "docs(handoff): cased" "Reviewed-tree: \`$(printf '%s' "${tree:0:9}" | tr a-f A-F)\`" \
    "Reviewed-base: \` $(sp_git "$d" rev-parse base | tr a-f A-F) \`"
  sp_git "$d" switch -q -c h-cr base
  change "$d" src/a.py reviewed
  printf 'docs(handoff): carriage returns\r\n\r\nReviewed-tree: %s\r\nReviewed-base: %s\r\n' \
    "$(sp_git "$d" rev-parse 'HEAD^{tree}')" "$(sp_git "$d" rev-parse base)" > "$d/.git/cr-message"
  sp_git "$d" commit -q --allow-empty --cleanup=verbatim -F .git/cr-message
  sp_git "$d" switch -q -c h-ticket base
  change "$d" docs/notes.md "the feat/ branch starts"
  sp_git "$d" tag tip
  change "$d" src/a.py "ticket one"
  rb_handoff "$d" "docs(handoff): the ticket" "Reviewed-tree: $(sp_git "$d" rev-parse 'HEAD^{tree}')" \
    "Reviewed-base: $(sp_git "$d" rev-parse tip | tr a-f A-F)"
  sp_git "$d" switch -q -c h-feat
  mapfile -t t < <(rb_reviewed "$d" HEAD)
  rb_handoff "$d" "docs(handoff): the feat/ branch" "${t[@]}"
  sp_git "$d" switch -q -c h-merged base
  sp_git "$d" switch -q -c h-topic
  change "$d" src/t.py "merged work"
  sp_git "$d" switch -q h-merged
  sp_git "$d" merge -q --no-ff -m "Merge topic" h-topic
  rb_adr "$d" FIX-rule.md "🟡 proposed" 2026-01-01 "We will do it, mixed."
  printf 'code\n' > "$d/src/m.py"
  rb_commit "$d" "decide and implement"
  mapfile -t t < <(rb_reviewed "$d" HEAD)
  rb_handoff "$d" "docs(handoff): beside a merge" "${t[@]}"
  sp_git "$d" switch -q --orphan h-apart
  sp_git "$d" checkout main -- README.md
  change "$d" apart.py apart
  rb_handoff "$d" "docs(handoff): apart" "Reviewed-tree: $(sp_git "$d" rev-parse 'HEAD^{tree}')" \
    "Reviewed-base: $(sp_git "$d" rev-parse main)"
  sp_git "$d" switch -q h-fixes
}

# rb_correction <dir> — from the base 'correct', a commit for each way a correction of accepted
# NUC- ADRs with their lines of the budget is the template's own, or is not: as the rule wants it;
# another item's line beside theirs; a path beside the budget; an ADR of the project; an ADR the
# commit adds; one it proposes again; and, TEMPLATE-SETUP.md gone, the first again.
rb_correction() {
  local d="$1" own=NUC a b new
  a="$own-parity-one.md" b="$own-parity-two.md" new="$own-parity-new.md"
  rb_main "$d"
  mkdir -p "$d/scripts"
  rb_adr "$d" "$a" "🟢 accepted" 2026-01-01 "We will."
  rb_adr "$d" "$b" "🟢 accepted" 2026-01-01 "We will."
  rb_adr "$d" FIX-own.md "🟢 accepted" 2026-01-01 "We will."
  echo setup > "$d/TEMPLATE-SETUP.md"
  printf '%s\n' '9 AGENTS.md' "2 docs/adr/$a" "2 docs/adr/$b" > "$d/scripts/budget.txt"
  rb_commit "$d" accepted
  sp_git "$d" branch -f correct
  rb_adr "$d" "$a" "🟢 accepted" 2026-01-01 "We will, corrected."
  rb_adr "$d" "$b" "🟢 accepted" 2026-01-01 "We will, corrected."
  sed -i.bak 's/^2 /3 /' "$d/scripts/budget.txt"
  rm "$d/scripts/budget.txt.bak"
  rb_commit "$d" "a correction"
  rb_adr "$d" "$a" "🟢 accepted" 2026-01-01 "We will, again."
  printf '%s\n' '10 AGENTS.md' "4 docs/adr/$a" "3 docs/adr/$b" > "$d/scripts/budget.txt"
  rb_commit "$d" "another item"
  rb_adr "$d" "$a" "🟢 accepted" 2026-01-01 "We will, with a path."
  printf '%s\n' '10 AGENTS.md' "5 docs/adr/$a" "3 docs/adr/$b" > "$d/scripts/budget.txt"
  echo x > "$d/beside.txt"
  rb_commit "$d" "a path beside"
  rb_adr "$d" FIX-own.md "🟢 accepted" 2026-01-01 "We will, our own."
  printf '%s\n' '10 AGENTS.md' "6 docs/adr/$a" "3 docs/adr/$b" > "$d/scripts/budget.txt"
  rb_commit "$d" "an ADR of the project"
  rb_adr "$d" "$new" "🟢 accepted" 2026-01-01 "We will, new."
  echo "2 docs/adr/$new" >> "$d/scripts/budget.txt"
  rb_commit "$d" "a new ADR"
  rb_adr "$d" "$b" "🟡 proposed" 2026-01-01 "We will, proposed."
  printf '%s\n' '10 AGENTS.md' "6 docs/adr/$a" "4 docs/adr/$b" > "$d/scripts/budget.txt"
  rb_commit "$d" "proposed again"
  rm "$d/TEMPLATE-SETUP.md"
  rb_commit "$d" "setup done"
  rb_adr "$d" "$a" "🟢 accepted" 2026-01-01 "We will, as a project."
  printf '%s\n' '10 AGENTS.md' "7 docs/adr/$a" "4 docs/adr/$b" > "$d/scripts/budget.txt"
  rb_commit "$d" "no template"
}

# The branch at main, with a hand-off.
rb_none() { rb_main "$1"; rb_note "$1" h.md "Reviewed at: work"; }

# A history without a main: nothing to compare.
rb_no_main() { rb_none "$1"; sp_git "$1" branch -q -m main trunk; }

# wm_at <author date> <committer date> <dir> <git args...> — git in the fixture at the two dates.
wm_at() {
  local author="$1" committer="$2"
  shift 2
  GIT_AUTHOR_DATE="$author" GIT_COMMITTER_DATE="$committer" sp_git "$@"
}

# wm_main <dir> — main with one commit, at a date of its own.
wm_main() {
  echo base > "$1/base.txt"
  sp_git "$1" add -A
  wm_at 2026-11-01T08:00:00Z 2026-11-01T08:00:00Z "$1" commit -q -m base
}

# wm_merge <dir> <branch> <first authored> <first committed> <merged> <subject> [<message>
# [<base>]] — the branch from main: a commit authored and committed at the first two dates, then
# at the third a hand-off commit with the message and the trailers of a review against the base,
# main's merge base by default, or without a message a fix; merged into main with the subject at
# the third date. A message is committed verbatim, its carriage returns and spaces kept.
wm_merge() {
  local d="$1" branch="$2" authored="$3" committed="$4" merged="$5" subject="$6" message="${7:-}"
  local base="${8:-}"
  sp_git "$d" switch -q -c "$branch" main
  echo "$branch" >> "$d/work.txt"
  sp_git "$d" add -A
  wm_at "$authored" "$committed" "$d" commit -q -m "work on $branch"
  echo more >> "$d/work.txt"
  if [[ -n "$message" ]]; then
    [[ -n "$base" ]] || base="$(sp_git "$d" merge-base HEAD main)"
    printf '%b\n' "docs(handoff): $branch\n\n$message\n\nReviewed-tree: abc1234\nReviewed-base: $base" \
      > "$d/.git/handoff-message"
    wm_at "$merged" "$merged" "$d" commit -q -a --cleanup=verbatim -F "$d/.git/handoff-message"
  else
    wm_at "$merged" "$merged" "$d" commit -q -am "fix $branch"
  fi
  sp_git "$d" switch -q main
  wm_at "$merged" "$merged" "$d" merge -q --no-ff -m "$subject" "$branch"
}

# wm_merges <dir> — twelve merges on main, the oldest two past the ten read: a ticket whose dates
# differ by author and committer and by time zone, with rounds and repeats; one without a hand-off;
# one whose hand-off names another base; another subject; a subject echo reads as its option; a
# first commit authored after the merge; rounds in octal and two repeats fields; a branch with a
# merge and two hand-offs, the newest read; a merge of a branch main holds; and a line verbatim,
# with a tab and a carriage return. The tokens stand once, as a figure, as '-', before a carriage
# return, and twice.
wm_merges() {
  local d="$1" side
  wm_main "$d"
  wm_merge "$d" fix/m1 2026-11-01T09:00:00Z 2026-11-01T09:00:00Z 2026-11-01T10:00:00Z \
    "Merge pull request #1 from owner/fix/m1"
  wm_merge "$d" fix/m2 2026-11-01T11:00:00Z 2026-11-01T11:00:00Z 2026-11-01T12:00:00Z \
    "Merge pull request #2 from owner/fix/m2" "- Measures: review rounds 1"
  wm_merge "$d" ticket/spec/01-one 2026-11-02T08:00:00+05:00 2026-11-02T20:00:00-08:00 \
    2026-11-03T10:00:00Z "Merge pull request #3 from owner/ticket/spec/01-one" \
    '## Proof\n\n- Measures: tokens 1200 + 34000 cached | checks 24 s | review rounds 2 | repeats 1\n\n## Review'
  wm_merge "$d" fix/four 2026-11-04T08:00:00-03:30 2026-11-04T08:00:00Z 2026-11-04T12:00:00+01:00 \
    "Merge pull request #4 from owner/fix/four"
  wm_merge "$d" ticket/spec/05-five 2026-11-05T08:00:00Z 2026-11-05T08:00:00Z \
    2026-11-05T09:30:00Z "Merge pull request #5 from owner/ticket/spec/05-five" \
    '- Measures: checks 20 s | review rounds 5' "$(sp_git "$d" rev-parse HEAD~1)"
  wm_merge "$d" feature 2026-11-06T08:00:00Z 2026-11-06T08:00:00Z 2026-11-06T11:00:00Z \
    "Merge branch 'feature' into 'main'" '- Measures: checks 20 s | review rounds 1 | tokens -'
  wm_merge "$d" fix/seven 2026-11-07T08:00:00Z 2026-11-07T08:00:00Z 2026-11-07T18:59:59Z "-n" \
    '- Measures: review rounds 08'
  wm_merge "$d" fix/late 2026-12-01T08:00:00Z 2026-11-08T07:00:00Z 2026-11-08T08:00:00Z \
    "Merge pull request #8 from owner/fix/late" '- Measures: review rounds 010 | repeats 2 | repeats 3'
  sp_git "$d" switch -q -c feat/nine main
  wm_at 2026-11-09T10:00:00Z 2026-11-09T12:00:00Z "$d" commit -q --allow-empty -m "nine a"
  wm_at 2026-11-09T09:00:00Z 2026-11-09T13:00:00Z "$d" commit -q --allow-empty -m "nine b" \
    -m "- Measures: review rounds 9" --trailer "Reviewed-tree: abc1234"
  side="$(sp_git "$d" rev-parse HEAD)"
  sp_git "$d" switch -q -c feat/nine-side main
  wm_at 2026-11-09T07:00:00Z 2026-11-09T14:00:00Z "$d" commit -q --allow-empty -m "nine side"
  sp_git "$d" switch -q feat/nine
  wm_at 2026-11-09T15:00:00Z 2026-11-09T15:00:00Z "$d" merge -q --no-ff -m "Merge side" feat/nine-side
  wm_at 2026-11-09T16:00:00Z 2026-11-09T16:00:00Z "$d" commit -q --allow-empty -m "nine c" \
    -m "- Measures: checks 1 s | review rounds 4 | repeats 3" --trailer "Reviewed-tree: abc1234" \
    --trailer "Reviewed-base: $(sp_git "$d" merge-base HEAD main)"
  sp_git "$d" switch -q main
  wm_at 2026-11-09T17:00:00Z 2026-11-09T17:00:00Z "$d" merge -q --no-ff \
    -m "Merge pull request #9 from owner/feat/nine" feat/nine
  sp_git "$d" update-ref refs/heads/main "$(wm_at 2026-11-10T08:00:00Z 2026-11-10T08:00:00Z "$d" \
    commit-tree 'HEAD^{tree}' -p HEAD -p "$side" -m "Merge pull request #10 from owner/feat/held")"
  wm_merge "$d" fix/eleven 2026-11-11T08:00:00Z 2026-11-11T08:00:00Z 2026-11-11T09:00:00Z \
    "Merge pull request #11 from owner/fix/eleven" '- Measures: review rounds 3 \t| repeats 1 | tokens 7 + 8 cached\r'
  wm_merge "$d" fix/twelve 2026-11-12T08:00:00Z 2026-11-12T08:00:00Z 2026-11-12T09:00:00Z \
    "Merge pull request #12 from owner/fix/twelve" '- Measures: review rounds 6 | repeats 2 (ticket 03) |\ttokens 007 + 0 cached | tokens 1 + 2 cached'
}

# wm_origin <dir> — origin/main stands at the fourth merge of wm_merges: it is the one read.
wm_origin() {
  wm_merges "$1"
  sp_git "$1" update-ref refs/remotes/origin/main 'HEAD~8'
}

# wm_one <dir> — one merge, of a branch with its hand-off.
wm_one() {
  wm_main "$1"
  wm_merge "$1" fix/one 2026-11-01T09:00:00Z 2026-11-01T09:00:00Z 2026-11-03T09:00:00Z \
    "Merge pull request #1 from owner/fix/one" '- Measures: checks 3 s | review rounds 2 | repeats 0 | tokens 5 + 6 cached '
}

# A history without a merge on main.
wm_none() { wm_main "$1"; }

# A history without a main: no merge to read.
wm_no_main() { wm_one "$1"; sp_git "$1" branch -q -m main trunk; }

# rn_merge <dir> <branch> <subject> <merge message> [<hand-off message> [<base>]] — the branch from
# main: a commit, and a hand-off commit with the message and the trailers of a review against the
# base, main's merge base by default, where one is given; merged into main with the subject and the
# merge message after it. Each message is committed verbatim.
rn_merge() {
  local d="$1" branch="$2" subject="$3" message="$4" handoff="${5:-}" base="${6:-}"
  sp_git "$d" switch -q -c "$branch" main
  change "$d" "$branch.txt" "work on $branch"
  if [[ -n "$handoff" ]]; then
    [[ -n "$base" ]] || base="$(sp_git "$d" merge-base HEAD main)"
    printf '%b\n' "docs(handoff): $branch\n\n$handoff\n\nReviewed-tree: abc1234\nReviewed-base: $base" \
      > "$d/.git/handoff-message"
    sp_git "$d" commit -q --allow-empty --cleanup=verbatim -F "$d/.git/handoff-message"
  fi
  sp_git "$d" switch -q main
  printf '%b\n' "$subject${message:+\n\n$message}" > "$d/.git/merge-message"
  sp_git "$d" merge -q --no-ff --no-commit "$branch"
  sp_git "$d" commit -q --cleanup=verbatim -F "$d/.git/merge-message"
}

# rn_merges <dir> — tags v0.9.0 and then v0.10.0 on main, v0.11.0 on a branch main does not hold,
# and v0.2.0 later, below v0.10.0; after v0.10.0, a merge for each way the field is found: in the
# hand-off commit as none, as lines, empty, or not at all; in the merge message alone, or in
# neither; a hand-off that names another base, its merge message read; and a field written with
# carriage returns.
rn_merges() {
  local d="$1"
  change "$d" README.md start
  sp_git "$d" tag v0.9.0
  rn_merge "$d" feat/a "Merge pull request #1 from owner/feat/a" '- A derived project acts on: early'
  sp_git "$d" tag -a -m "Release v0.10.0" v0.10.0
  sp_git "$d" switch -q -c side
  change "$d" side.txt side
  sp_git "$d" tag v0.11.0
  sp_git "$d" switch -q main
  rn_merge "$d" feat/none "Merge pull request #2 from owner/feat/none" \
    '- A derived project acts on: ignored' '## Doubts\n\n- A derived project acts on: None.'
  rn_merge "$d" feat/lines "Merge pull request #3 from owner/feat/lines" '' \
    '- A derived project acts on:\n  - run nuc upgrade\n\t- then check\n\n## Next'
  sp_git "$d" tag v0.2.0
  rn_merge "$d" feat/message "Merge branch 'feat/message'" \
    '- A derived project acts on: renames x\n  and y\nTrailer: z'
  rn_merge "$d" feat/neither "Merge pull request #5 from owner/feat/neither" 'no field'
  rn_merge "$d" feat/no-field "Merge pull request #6 from owner/feat/no-field" \
    '- A derived project acts on: ignored' '## Doubts\n\n- Disagreed: none'
  rn_merge "$d" feat/empty "-e" '' '- A derived project acts on:\n\n- Other: x'
  rn_merge "$d" feat/other "Merge pull request #8 from owner/feat/other" \
    '- A derived project acts on: Nothing.' '- A derived project acts on: hidden' \
    "$(sp_git "$d" rev-parse HEAD~1)"
  rn_merge "$d" feat/cr "Merge pull request #9 from owner/feat/cr" '' \
    '- A derived project acts on: one\r\n  two \r\n'
  sp_git "$d" tag x1
}

# rn_no_tag <dir> — merges, and no tag v* main holds.
rn_no_tag() {
  change "$1" README.md start
  sp_git "$1" tag x1
  rn_merge "$1" feat/a "Merge pull request #1 from owner/feat/a" '- A derived project acts on: x'
}

# rn_at_tag <dir> — a merge, then the tag v1.0.0 at the head: no merge since.
rn_at_tag() { rn_no_tag "$1"; sp_git "$1" tag v1.0.0; }
