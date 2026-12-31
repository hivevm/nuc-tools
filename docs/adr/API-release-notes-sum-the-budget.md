# API-release-notes-sum-the-budget: `nuc sense release-notes` prints the release sum of the budget list where a list exists, and finds the last release tag beside `main`

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the sensor `release-notes` of `nuc sense`, in `src/sense/release_notes.rs`, `src/sense/release_notes/tests.rs`, and `src/shell/sense.rs`, the tag it reads as the last release, its lines on `docs/budget.txt`, and its tests in `tests/contract.rs`

## Context

`nuc sense release-notes` prints the field `A derived project acts on` of each merge since the last
release tag. API-sensors-ported-settings-read-inside ports it with its item *Standard output*: the
report stands byte for byte as the bash sensor wrote it. Two needs now ask more of it.

The first is the release sum. OPS-template-rule-text-is-budgeted §5 asks the notes of each template
release to name each line of `docs/budget.txt` that rose or entered since the previous release. No
command of `nuc` computes that sum today. The template's maintainer sums the lines by hand.

The second is the last release tag. From `nuc` 0.16.1 on, OPS-release-tag-on-pinned-commit puts
`vX.Y.Z` on a release commit whose one parent is the source commit on `main`. No merge brings the
release commit into `main`. Without `--since`, the sensor asks `git tag --merged HEAD --list 'v*'`.
On `main` of this repository that answer stays `v0.16.0`. So the list grows by every merge since
0.16.0, and `nuc gate` shows it so. The backlog entry `release-notes-miss-a-tag-off-main` records
the gap.

No template release from the floor v0.16.0 on ships bash (API-floor-at-v0-16-0). A change of what a
sensor reports is this repository's to make (DEV-checks-change-here-against-copies §2). This ADR
sets aside two decisions for `release-notes` alone, where its budget lines stand:

- the item *Standard output* of API-sensors-ported-settings-read-inside, the bash's report byte for
  byte;
- API-floor-at-v0-16-0 §6, where the sensor of a tree's release printed no budget line.

API-tests-kept-skips-the-plan changed a ported sensor's report in the same way, and
API-binding-adrs-prints-compact added output that no bash holds.

The `Narrows:` field names a clause of a `NUC-` ADR alone (NUC-base-is-fixed §1). So this header
carries none, and the Context names the items it sets aside.

Q-6 bounds the change. A tree without a budget list, with every tag `v*` on a commit `HEAD` holds,
reports as `nuc` 0.16.9 reported it. A derived tree loses its list with the take-up of template
release v0.19.0, which ticket 09 plans (API-budget-silent-on-derived-trees).

## Decision

We will have `nuc sense release-notes` print the release sum of the budget list, and find a
last release tag beside `main`.

1. **The last release.** Without `--since`, the last release is the first tag `v*` by
   `--sort=-v:refname` that counts.
   - A tag counts where `HEAD` holds the commit it peels to, `<tag>^{commit}`.
   - It also counts where that commit has exactly one parent and `HEAD` holds that parent.
   - A tag that peels to no commit is skipped.
   - A commit with no parent, or with two parents or more, counts by itself alone.
   - Where no tag counts, the sensor prints its line of no tag `v*`, as before.
   - The merges it lists are those of `<tag>..HEAD` on the first-parent line, as before.
2. **`--since`.** A tag named by `--since` replaces the last release, for the merges and the sum.
   The sensor refuses a name that is no tag, as before.
3. **Where the sum stands.** The sensor reads `docs/budget.txt` through git, at the tag's commit
   and at `HEAD`. It reads no file of the working tree.
   - The list is a regular file there, of mode 100644 or 100755. A symbolic link is none.
   - Where `HEAD` holds no such file at that path, the sensor prints no line on the budget.
   - Where the tag's commit holds no such file there, each entry at `HEAD` counts as entered.
   - Where the sensor finds no last release, it prints no line on the budget.
4. **The reading.** The sensor splits each list with `budget::lines`, then reads it by the rules
   of this ADR.
   - An item that several entries name counts by its first entry. A later entry of an item already
     named prints nothing.
   - A line that holds a NUL byte counts as malformed, its NUL bytes dropped in the print.
   - A count beyond the range of a `u64` counts as malformed.
   - A malformed line at the tag's commit names no item and is not read.
5. **A rise.** An entry at `HEAD` rose where the tag's list names its item with a lower count. It
   entered where the tag's list names no such item. Its rise is the difference, or its whole count
   where it entered. A line that fell, kept its count, or left the list prints nothing.
   - `<sum>` is the sum of the rises, and a fall subtracts nothing.
   - The sensor sums in a `u128`, so the sum cannot overflow.
6. **The lines.** The budget lines follow the report of the merges, or the line of no merge. No
   blank line stands between them. `<since>` is the tag of clause 1 or clause 2.
   - The lines take these forms. `<w>` is `word` where `<sum>` is 1, else `words`. `<s>` is `s`
     unless `<k>` is 1. `<n>` is the line's number from 1, as `budget/list` names it.

     ```text
     Release notes sensor: the release sum of docs/budget.txt since <since> is +<sum> <w>, in <k> line<s>:
       - <item>: +<rise>, from <old> to <new>
       - <item>: +<new>, entered
     Release notes sensor: no line of docs/budget.txt rose or entered since <since>.
       - line <n> of docs/budget.txt is malformed and not counted: <line>
     ```

   - With a rise, the first line opens the lines on the budget. One line follows for each rise, in
     the order of the list at `HEAD`, of the second form where it rose, else of the third.
   - Without a rise, the fourth line opens them.
   - One line of the fifth form follows for each malformed line at `HEAD`, in its order.
   - Each line ends in a newline. Counts and rises are decimal without leading zeros. An item and a
     malformed line stand as their bytes.
   - A malformed line stops nothing, and the sensor exits 0 as before.
7. **Parity.** Every line but the budget lines keeps the form `nuc` 0.16.9 printed. Clause 1
   decides which merges it lists. A tree whose `HEAD` holds no list, with every tag `v*` on a commit
   `HEAD` holds, reports byte for byte as 0.16.9.
8. **The release.** The change decides every tree `nuc` decides, from `nuc` 0.16.10 on. No case of
   the copied tables moves, since they keep no table of this sensor. The commit that lands the
   change deletes the backlog entry `release-notes-miss-a-tag-off-main`.

**Out of scope:**

- a list kept elsewhere than `docs/budget.txt`, or a key of `nuc.toml` that names one;
- a check that fails on a rise, which the budget rules decide;
- the tolerance of a rise and the human's acceptance of it (OPS-template-rule-text-is-budgeted §3);
- the wording of the release notes the maintainer writes from the report;
- every other sensor, which the item *Standard output* still holds.

## Latitude

None.

## Alternatives considered

- **Supersede API-sensors-ported-settings-read-inside.** Its successor would restate a long
  record to change one sensor. DEV-checks-change-here-against-copies §2 lets an ADR of this
  repository change a sensor's report, as API-tests-kept-skips-the-plan did.
- **Leave the sum to the maintainer.** The sum is a count over two commits, which a person gets
  wrong and git answers exactly.
- **An option of `nuc budget`.** The sum belongs in the notes of a release, which this sensor
  already drafts. A second command would ask for the last release twice.
- **Print the sum only on the template's tree, by its setup file, as
  API-budget-silent-on-derived-trees keeps the budget rules.** A derived tree of v0.16.0 to v0.18.0
  would stay quiet. But the sensor reads the list at two commits and fails nothing, and the list
  alone tells where a sum can be read.
- **Read the working tree's list.** The notes describe commits. An edit not yet committed would
  enter a sum no tag holds.
- **Keep `--since source/vX.Y.Z` as the only fix.** Every session of the maintainer names it by
  hand, and `nuc gate` keeps the long list.
- **Take the newest tag by date.** Versions order releases; a re-cut tag keeps its version.

## Sources / Prior art

- `src/sense/release_notes.rs` and `src/budget.rs` as they stood on 2026-12-31.
- The backlog entry `docs/backlog/release-notes-miss-a-tag-off-main.md`, observed on 2026-12-28.
- The ticket of the release sum in `docs/plan/template-governance/`.
- `git tag --merged` and `git rev-list --parents` in the git manual: `--merged` asks reachability
  alone, so a tag beside the line it walks escapes it.

## Consequences

- Positive: the maintainer reads the release sum from the sensor, as
  OPS-template-rule-text-is-budgeted §5 asks of the notes.
- Positive: `nuc gate` on `main` lists the merges since the last release again, not since 0.16.0.
- Negative / trade-offs: a derived tree of v0.16.0 to v0.18.0 keeps its list, so its report gains
  the budget lines until it takes up v0.19.0. The report fails nothing, so no tree turns red.
- Negative / trade-offs: a tag `v*` on a branch commit whose parent `main` holds counts as a
  release. A project that tags so names its release with `--since`.
- Negative / trade-offs: API-sensors-ported-settings-read-inside reads as if `release-notes`
  printed the bash's report. The next normalization folds this exception into its item *Standard
  output*.
- Negative / trade-offs: where no merge stands since the last release, the line `— nothing to
  report.` is followed by the budget lines. The report keeps that oddity for the parity of clause 7.
- Negative / trade-offs: the sensor asks git once per tag `v*` until one counts, where it asked
  once in all before.
- Follow-ups: the release notes of `nuc` 0.16.10 name this ADR and the sensor, as
  DEV-checks-change-here-against-copies §4 asks. The sensor's `decides` and its `nuc explain` text
  name the release sum.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-release-notes-sum-the-budget`. Its
fixture repositories, built as TEST-fixtures-keep-own-home decides, must check the following:

- Two tags and a list with a line that rose and one that entered print both lines and the sum,
  byte for byte.
- A list whose lines only fell or kept their counts prints the line of no rise.
- A malformed line at `HEAD` is named in its line, and the sensor exits 0.
- A tree whose `HEAD` holds no list prints no budget line, byte for byte as 0.16.9.
- A tag `vX.Y.Z` on a release commit whose parent is on `main`, beside an older tag on `main`,
  is the last release.
- A history with every tag on `main` names the tag that 0.16.9 named.
- `--since` with an older tag sums since that tag.
- A tag on a two-parent commit whose first parent `HEAD` holds is not the last release.
- An annotated tag counts as a lightweight one does.
- A list absent at the tag but present at `HEAD` prints each entry as entered.
- A malformed line at the tag is not read.

The unit tests of the core in `src/sense/release_notes/tests.rs` cite this ADR. They hold clauses
4 and 5 on lists given as values. Among them are a repeated item, a count beyond a `u64`, and a
line with a NUL byte. The NUL case is a unit test alone, since the core takes each list as a value.
