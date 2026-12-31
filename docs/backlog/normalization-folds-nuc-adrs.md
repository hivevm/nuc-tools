# A normalization of the template can fold the `NUC-` ADRs into about ten

**Observed:** The 81 hand-off commits of hivevm/brood, mbrigl/imedge, and mbrigl/opamp-fleet from
2026-11-25 to 2026-12-23 were read for the review findings each rule caused. Several `NUC-` ADRs
decide one topic between them, and several clauses never caused a finding. Folding them takes a
cut of content, since a fold alone saves little:

- **Remove from the base:** `NUC-template-learns-from-projects`. It is a procedure of the
  template repository, and it caused one finding. Its steps can move into the `design-revision`
  skill or into what applies only to the template.
- **Fold into one ADR each:**
  - `NUC-checks-run-by-nuc` and `NUC-hooks-and-index-run-nuc` into one ADR on `nuc`. Template
    releases v0.15.0 to v0.17.0 removed the bash engine and `NUC-checks-are-bash`, after
    hivevm/nuc-tools#202 and #203. The fold cuts what the two ADRs both state of `nuc`. The blob
    list and the shims stay, since NUC-hooks-and-index-run-nuc §1 and §2 require them.
  - `NUC-adrs-are-named-by-category`, `NUC-decisions-are-proposed-then-accepted`, and
    `NUC-base-is-fixed` into the mechanics of one record. The clause that a slug states the
    decision caused no finding.
  - `NUC-documents-are-fixed` and `NUC-procedures-are-skills` into where text lives. The clauses
    that only the review holds caused no finding.
  - `NUC-large-work-is-planned` and `NUC-design-is-revised` into the life of a feature.
  - `NUC-handoff-has-five-sections` and `NUC-changes-take-three-lanes` into review and hand-off.
- **Keep and change:**
  - `NUC-decisions-cite-tests`: a test cites the ADR, not the clause. Clause-precise citations
    caused 8 findings that had to be fixed.
  - `NUC-main-only-via-pr`: its clause 8 shrinks to the trailers and the `Measures:` line.
  - `NUC-releases-are-semver-tags`: the template's cut (clauses 1 to 3) apart from a project's
    take-up (clauses 4 to 6).
- **Keep as they are:** `NUC-container-hides-host-daemon`, `NUC-host-is-an-adapter`, and
  `NUC-rule-text-is-budgeted`.
- **Not weighed:** `NUC-template-work-is-paced`, accepted after this note was written.

The estimate of 30 to 40 % of the rule text, made on 2026-12-24, counted mostly the bash engine,
which v0.15.0 to v0.17.0 have removed since. The cut is measured again before the normalization,
and it now comes mostly from clauses that caused no finding. A take-up of a normalization costs
each derived project a large round, and the take-ups of the past caused most of the findings
against `NUC-` clauses. So the normalization lands once, after the inventory, with everything
decided by then. The `normalize` skill leaves the `NUC-` files alone, so a normalization of the
template itself has no procedure yet.

**The layers.** The split into `AGENTS.md`, `NUC-` ADRs, skills, and `CONTRIBUTING.md` was measured
on the history of this repository and of the three projects:

- 32 of the 44 merges on `main` that changed a rule touched two or more of the four. The pairs
  that changed together most were an ADR and a skill (25), a skill and `CONTRIBUTING.md` (24), and
  an ADR and `CONTRIBUTING.md` (23).
- About 8 % of the commits only moved citations or built the means to move them. There are about
  500 citations of a `NUC-` clause in 100 files.
- Fourteen of the sixteen items of sections 3 and 6 of `AGENTS.md` carry a link and no rule. The
  rules of the review stand in eight places.
- The projects wrote 45 to 71 ADRs of their own, and only two to four of them extend or narrow a
  `NUC-` ADR. None wrote a skill. All of them write `docs/CONVENTIONS.md`. Less than 0.5 % of their
  review findings concern where a rule stands.

The normalization can take fewer layers: `AGENTS.md` states every binding rule by topic; an ADR
keeps the context, the alternatives, and the sources; a skill states the rules only its procedure
uses; `CONTRIBUTING.md` guides humans and states no rule. Citations by clause, the map script, and
the blob list then shrink or go. `AGENTS.md` grows, and every session loads it whole.

**The checks.** The check rules were matched against the projects' failed CI runs since
2026-12-21, their history, and their hand-offs. A hook leaves no trace of what it refused, so rules
that never fired may still prevent:

- Real catches: `docs/links`, `traceability/*`, `history/fixups`, `docs/skill-pointers`, and the
  plain-rules sensor.
- Catches that were only cosmetic: `docs/prose-width`, 12 times, three of whose rewraps broke
  something.
- Only cost in the projects, as defects, workarounds, or issues: `docs/check-tables`,
  `docs/check-lists`, `github/check-lists`, `budget/*`, `docs/base-blobs`,
  `docs/template-identity`, `docs/adr-supersessions`, and the plan-frontier and binding-adrs
  sensors. Most of them keep the template's own machinery consistent.
- Never fired: the `devcontainer/`, `hooks/`, `boundary/`, and `shell/` rules, which the bash
  scripts ran until v0.15.0, most `hook/` rules, and the backlog, review-binding, release-notes, and
  rule-load sensors.

The rules that guard `main` and the host socket stay, since a breach costs much and the rules cost
little. The rules that keep the template consistent can leave the projects. The rest wait for a
count of what the hooks refuse, which `nuc gate` could keep locally, before any is dropped.

**Where:** the `NUC-` ADRs under `docs/adr/`, `AGENTS.md`, `CONTRIBUTING.md`, the skills,
`docs/budget.txt`, the `rules` list of `nuc.toml`, and the `normalize` skill.

**Source:** moved from `docs/backlog/normalization-folds-nuc-adrs.md` of hivevm/nuc at d7d9d3f9,
where 527fd0c3 added it, under OPS-nuc-tools-governs-the-template §5.
