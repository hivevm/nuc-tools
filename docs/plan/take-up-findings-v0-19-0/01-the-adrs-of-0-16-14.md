# Ticket: The ADRs of 0.16.14

## What to build

Through `propose-adr`, this ticket proposes the four successors that the spec's *ADR impact*
names. Each restates its old ADR whole, with `Supersedes:`, and changes only the clauses named
there (DEV-own-clauses-change-by-supersession). Each is reviewed, so that its ticket can implement
it while it is still proposed (NUC-decisions-are-proposed-then-accepted §4). Each names its
alternatives, the options the spec's decisions weighed among them:

- **`nuc remap`** (working title `API-remap-lists-what-it-leaves`). It decides:
  - a map line whose new ADR identifier has no file moves nothing in any file. It lists its
    citations as left, and exits 2;
  - the form of a section line without a number, such as `NUC-hooks-run-nuc#latitude -`;
  - how a citation of a section is read, such as a link with a fragment, or the identifier beside
    a section's name;
  - the list of the sections of an ADR moved whole, its heading on stderr, and that it changes no
    exit;
  - the closing line on stderr, its words, and whether `--check` prints one too.
- **`docs/adr-refs`** (working title `API-adr-refs-reads-qualified-homes`). It decides the
  qualified form: an identifier, an optional clause, then ` of hivevm/nuc-tools`. It names whether
  another repository than hivevm/nuc-tools qualifies too. It names which cases of the copied
  tables move, if any.
- **`nuc sense review-binding`** (working title `API-review-binding-passes-take-ups`). It decides
  the two passes of the spec's decision 2. It names what a commit of a normalization or of an
  acceptance that carries `ADR map:` then passes too.
- **`nuc upgrade`** (working title `API-upgrade-names-what-it-leaves`). It decides:
  - the command the `both` judgment names. One candidate is
    `git merge-file -p --object-id HEAD:<path> refs/template/<old>:<path>
    refs/template/<new>:<path>`, redirected to the path. The ADR names the git it needs;
  - the key and the reading of the Action pin: which workflow lines, which version comment, and
    the minimum the plan leaves;
  - the reason for a kept library that a dropped table linted;
  - the rule for a line that names a deleted path. It names how a path is matched and which files
    are read. It words the judgment on an accepted ADR.

Open question for the human: hivevm/nuc#214 also asks that `nuc upgrade` replace or list the
template's comment above the dropped tables. The spec leaves it out. The recommendation is to
answer it on the issue as handwork the notes name.

## Acceptance criteria

- [ ] Given the spec's decisions, when the session ends, then each of the four successors is
      proposed with its index row. Each restates its old ADR whole.
- [ ] Given each proposed ADR, when `nuc gate` and `nuc sense plain-rules --require` run, then
      neither reports it.
- [ ] Given the review of the `propose-adr` skill, when it has run, then each must-fix is fixed.
      The hand-off names the commits of ADRs that the human reviews.
- [ ] Given each successor, when its *Context* is read, then it names each finding it answers by
      its issue number.

## Read first

- Touches: `docs/adr/` (four new ADRs and the index of `docs/adr/README.md`)
- The spec of this directory, its decisions and *ADR impact*.
- `propose-adr` skill, and `propose-adr/supersede.md` for the successors.
- The four old ADRs whole, and the item *Standard output* of
  API-sensors-ported-settings-read-inside.
- The issues: `gh issue view <n> -R hivevm/nuc` for #211, #213 to #219, #221, #222, #224.
- Golden path: API-remap-moves-accepted-citations, the last successor of its kind (6129b9cb).

## Blocked by

- None (can start immediately once this plan has landed)

## Mode

with the human: every ADR waits for the human's review, and DEV-one-agent-one-ticket allows no
unattended work. The stop: once each ADR is proposed and reviewed, the session hands off.
