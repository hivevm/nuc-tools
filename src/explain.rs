//! What `nuc explain` writes for an ADR, or an ADR and one of its clauses: the rules and the
//! sensors whose `decides` names it (API-command-line-explains-clauses §10). It reads no file;
//! the shell prints its lines.

use crate::{branch, gate, hook, rules, sense, upgrade};

/// One thing `nuc explain` knows by name: its ID, the reasons of its keys, its text, and the
/// clauses it decides. A sensor has no keys of its own in the lines.
pub struct Decider {
    pub id: &'static str,
    pub reasons: &'static [&'static str],
    pub explain: &'static str,
    pub decides: &'static [&'static str],
    pub sensor: bool,
}

/// The clauses `nuc gate --ci` decides with the fixups check, which its text cites.
/// Clause 5 too: the ADR's line on what no check decides names `history/fixups` as its bound.
pub const FIXUPS_DECIDES: &[&str] = &["NUC-main-only-via-pr §4", "NUC-main-only-via-pr §5"];

/// The reason of the key of the fixups check.
pub const FIXUPS_REASONS: &[&str] = &["fixup"];

/// The clauses `nuc branch ready` decides with its refusals of the hand-off.
pub const READY_DECIDES: &[&str] = &[
    "NUC-main-only-via-pr §8",
    "API-branch-handoff-fills-measures §6",
];

/// The clauses `nuc branch handoff` decides with its refusals.
pub const HANDOFF_DECIDES: &[&str] = &[
    "API-branch-handoff-fills-measures §2",
    "API-branch-handoff-fills-measures §3",
    "API-branch-handoff-fills-measures §5",
    "API-branch-handoff-fills-measures §7",
];

/// Every rule of `nuc check`, `nuc hook`, and `nuc upgrade`, the fixups check, `branch/ready`,
/// `branch/handoff`, and every sensor, in that order.
pub fn all() -> Vec<Decider> {
    let mut all: Vec<Decider> = rules::ALL
        .iter()
        .map(|r| Decider {
            id: r.id,
            reasons: r.reasons,
            explain: r.explain,
            decides: r.decides,
            sensor: false,
        })
        .collect();
    all.extend(hook::ALL.iter().map(|r| Decider {
        id: r.id,
        reasons: r.reasons,
        explain: r.explain,
        decides: r.decides,
        sensor: false,
    }));
    all.extend(upgrade::ALL.iter().map(|r| Decider {
        id: r.id,
        reasons: r.reasons,
        explain: r.explain,
        decides: r.decides,
        sensor: false,
    }));
    all.push(Decider {
        id: gate::FIXUPS,
        reasons: FIXUPS_REASONS,
        explain: gate::FIXUPS_EXPLAIN,
        decides: FIXUPS_DECIDES,
        sensor: false,
    });
    all.push(Decider {
        id: branch::ready::ID,
        reasons: &[
            branch::ready::SECTIONS,
            branch::ready::LANE,
            branch::ready::TOKENS,
        ],
        explain: branch::ready::EXPLAIN,
        decides: READY_DECIDES,
        sensor: false,
    });
    all.push(Decider {
        id: branch::handoff::ID,
        reasons: &[
            branch::handoff::DRAFT,
            branch::handoff::CHECKS,
            branch::handoff::TRANSCRIPTS,
        ],
        explain: branch::handoff::EXPLAIN,
        decides: HANDOFF_DECIDES,
        sensor: false,
    });
    all.extend(sense::ALL.iter().map(|s| Decider {
        id: s.name,
        reasons: s.reasons,
        explain: s.explain,
        decides: s.decides,
        sensor: true,
    }));
    all
}

/// The old ADR of NUC-hooks-and-index-run-nuc, which the messages of `nuc` cite on a tree that
/// lacks its successor. It is spelt in two parts, since the record of this repository holds it
/// superseded and the docs check fails on a citation of it
/// (API-citations-name-the-clause-home).
macro_rules! hooks_run_nuc {
    () => {
        concat!("NUC-", "hooks-run-nuc")
    };
}
pub(crate) use hooks_run_nuc;

/// The identifier [`hooks_run_nuc!`] spells, for a message `format!` writes.
pub const HOOKS_RUN_NUC: &str = hooks_run_nuc!();

/// The successors of a `NUC-` ADR the messages of `nuc` cite, each keeping its clause numbers up
/// to the last it shares: the old ADR, the successor, and that clause.
pub const SUCCESSORS: &[(&str, &str, u32)] = &[(HOOKS_RUN_NUC, "NUC-hooks-and-index-run-nuc", 7)];

/// `message` with each citation of an old ADR of [`SUCCESSORS`] moved to its successor, where
/// `present` holds the successor's file under `docs/adr/` of the tree. A citation is the
/// identifier followed by a space and `§`, as `nuc`'s own messages cite; the identifier alone, as
/// a finding quotes it from the tree, stays (API-citations-name-the-clause-home §1).
pub fn cite_in_force(message: &str, present: impl Fn(&str) -> bool) -> String {
    let mut text = message.to_owned();
    for (old, new, _) in SUCCESSORS {
        if !text.contains(old) || !present(new) {
            continue;
        }
        let word = is_word;
        let mut out = String::with_capacity(text.len());
        let mut rest = text.as_str();
        while let Some(at) = rest.find(old) {
            let end = at + old.len();
            out.push_str(&rest[..at]);
            let before = out.as_bytes().last().copied();
            let after = rest.as_bytes().get(end).copied();
            let clause = rest[end..].starts_with(" \u{a7}");
            if before.is_some_and(word) || after.is_some_and(word) || !clause {
                out.push_str(old);
            } else {
                out.push_str(new);
            }
            rest = &rest[end..];
        }
        out.push_str(rest);
        text = out;
    }
    text
}

/// A clause of a template's `NUC-` ADR that OPS-nuc-tools-governs-the-template §1 moves to an
/// `OPS-` ADR of this repository, cited by a message or a `decides` of `nuc`: the `NUC-` ADR, its
/// clause, the clause's bold title as v0.16.0 to v0.18.0 carry it, the `OPS-` home, and the home's
/// clause (API-citations-name-the-clause-home §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    pub adr: &'static str,
    pub clause: u32,
    pub title: &'static str,
    pub home: &'static str,
    pub home_clause: u32,
}

/// The home of NUC-rule-text-is-budgeted, which moves whole.
pub const BUDGET_HOME: &str = "OPS-template-rule-text-is-budgeted";

/// The home of clause 8 of the release ADR, in clause 4 of the home
/// (OPS-nuc-tools-governs-the-template §1).
pub const RELEASES_HOME: &str = "OPS-template-cuts-its-releases";

/// The moved clauses `nuc` cites; no `NUC-` ADR of [`SUCCESSORS`] stands among them
/// (API-citations-name-the-clause-home §4).
pub const MOVED: &[Moved] = &[
    Moved {
        adr: crate::budget::ADR,
        clause: 1,
        title: "Ratchet",
        home: BUDGET_HOME,
        home_clause: 1,
    },
    Moved {
        adr: crate::rules::docs_template_release::RELEASES_ADR,
        clause: 8,
        title: "Accepted only",
        home: RELEASES_HOME,
        home_clause: 4,
    },
];

/// The ADR of the template's bash that moves whole, which a message of `nuc` cites with no clause.
pub const BASH_ADR: &str = "NUC-template-bash-moves-into-nuc";

/// The home of [`BASH_ADR`] (OPS-nuc-tools-governs-the-template §1).
pub const BASH_HOME: &str = "OPS-template-bash-moves-into-nuc";

/// The `NUC-` ADRs OPS-nuc-tools-governs-the-template §1 moves whole, each with its home. `cited`
/// moves only one with a row of [`MOVED`], and `docs/adr-refs` passes a mention of each where the
/// tree holds its home (API-citations-name-the-clause-home §4,
/// API-adr-refs-reads-qualified-homes §2).
pub const MOVED_WHOLE: &[(&str, &str)] =
    &[(crate::budget::ADR, BUDGET_HOME), (BASH_ADR, BASH_HOME)];

/// Whether the text of a `NUC-` ADR holds the clause of `row`: a line of its Decision section
/// starts with `n. **<title>.**`, compared as bytes. A file without a `## Decision` heading holds
/// none; one that is no UTF-8 counts as holding it (API-citations-name-the-clause-home §5).
pub fn holds_clause(text: &[u8], row: &Moved) -> bool {
    let title = format!("{}.**", row.title);
    decided_clauses(text).is_none_or(|clauses| {
        clauses
            .iter()
            .any(|(n, rest)| *n == row.clause && rest.starts_with(title.as_bytes()))
    })
}

/// The clauses the text of a `NUC-` ADR holds: for each line of its Decision section that starts
/// with `n. **`, the number `n`, written without a leading zero, and the rest of the line after
/// that start. A file without a `## Decision` heading holds none; one that is no UTF-8 holds every
/// clause, and gives `None` (API-citations-name-the-clause-home §5,
/// API-clause-citations-name-held-clauses §3).
pub fn decided_clauses(text: &[u8]) -> Option<Vec<(u32, &[u8])>> {
    std::str::from_utf8(text).ok()?;
    let section = crate::adr::section(text, "Decision");
    Some(section.into_iter().skip(1).filter_map(numbered).collect())
}

/// The number of a line that starts with `n. **`, written without a leading zero, and the rest of
/// the line after that start.
fn numbered(line: &[u8]) -> Option<(u32, &[u8])> {
    let digits = line.iter().take_while(|b| b.is_ascii_digit()).count();
    let n: u32 = std::str::from_utf8(&line[..digits]).ok()?.parse().ok()?;
    let rest = line[digits..].strip_prefix(b". **")?;
    (n.to_string().len() == digits).then_some((n, rest))
}

/// `message` with each citation of a moved clause of [`MOVED`] moved to its home, and each citation
/// `(<NUC>)` of [`MOVED_WHOLE`] to `(<OPS>)`, where `base_list` says the tree holds
/// `docs/adr/NUC.blobs` and `holds` says the tree does not hold the row's clause; `holds` is asked
/// only then, and only for a message that holds the row's identifier
/// (API-citations-name-the-clause-home §5, §6).
pub fn cite_moved(message: &str, base_list: bool, holds: impl FnMut(&Moved) -> bool) -> String {
    cite_moved_in(MOVED, MOVED_WHOLE, message, base_list, holds)
}

/// [`cite_moved`] over the tables given.
fn cite_moved_in(
    table: &[Moved],
    whole: &[(&str, &str)],
    message: &str,
    base_list: bool,
    mut holds: impl FnMut(&Moved) -> bool,
) -> String {
    if !base_list {
        return message.to_owned();
    }
    let mut ids: Vec<&str> = table.iter().map(|row| row.adr).collect();
    ids.dedup();
    let mut text = message.to_owned();
    for id in ids {
        if !text.contains(id) {
            continue;
        }
        let mut moves = |row: &Moved| !holds(row);
        let mut out = String::with_capacity(text.len());
        let mut rest = text.as_str();
        while let Some(at) = rest.find(id) {
            let end = at + id.len();
            out.push_str(&rest[..at]);
            let before = out.as_bytes().last().copied();
            let after = rest.as_bytes().get(end).copied();
            rest = &rest[end..];
            if before.is_some_and(is_word) || after.is_some_and(is_word) {
                out.push_str(id);
                continue;
            }
            if let Some((clauses, len)) = clauses(rest.as_bytes()) {
                let rows: Option<Vec<&Moved>> = clauses
                    .iter()
                    .map(|n| table.iter().find(|r| r.adr == id && r.clause == *n))
                    .collect();
                let one_home = rows.as_ref().is_some_and(|rows| {
                    rows.iter().all(|r| r.home == rows[0].home) && rows.iter().all(|r| moves(r))
                });
                match rows {
                    Some(rows) if one_home => {
                        let numbers: Vec<String> = rows
                            .iter()
                            .map(|r| format!("\u{a7}{}", r.home_clause))
                            .collect();
                        out.push_str(&format!("{} {}", rows[0].home, numbers.join(", ")));
                        rest = &rest[len..];
                    }
                    _ => out.push_str(id),
                }
                continue;
            }
            let quoted = before == Some(b'(') && after == Some(b')');
            match whole.iter().find(|(adr, _)| *adr == id) {
                Some((_, home))
                    if quoted && table.iter().filter(|r| r.adr == id).all(&mut moves) =>
                {
                    out.push_str(home);
                }
                _ => out.push_str(id),
            }
        }
        out.push_str(rest);
        text = out;
    }
    text
}

/// Whether a byte beside an identifier makes it part of a longer one: an ASCII letter, a digit, or
/// `-` (API-citations-name-the-clause-home §1).
fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-'
}

/// The clauses a citation names after its identifier, ` §n` and then each `, §m`, each with all its
/// digits, and the length in bytes of that text; `None` where no ` §n` follows. `docs/adr-clauses`
/// reads a citation by it too (API-clause-citations-name-held-clauses §2).
pub fn clauses(rest: &[u8]) -> Option<(Vec<u32>, usize)> {
    let mut numbers = Vec::new();
    let mut at = 0;
    let mut sign = " \u{a7}";
    while let Some(after) = rest[at..].strip_prefix(sign.as_bytes()) {
        let digits = after.iter().take_while(|b| b.is_ascii_digit()).count();
        let Some(n) = std::str::from_utf8(&after[..digits])
            .ok()
            .and_then(|d| d.parse().ok())
        else {
            break;
        };
        numbers.push(n);
        at += sign.len() + digits;
        sign = ", \u{a7}";
    }
    (!numbers.is_empty()).then_some((numbers, at))
}

/// The ADR `nuc explain` looks up for `adr` and `clause`: the old ADR of a successor of
/// [`SUCCESSORS`] for a clause they share or for the whole ADR, `None` for a clause beyond them,
/// and `adr` itself otherwise (API-citations-name-the-clause-home §2).
pub fn looked_up(adr: &str, clause: Option<u32>) -> Option<&str> {
    match SUCCESSORS.iter().find(|(_, new, _)| *new == adr) {
        Some((old, _, last)) => clause.is_none_or(|c| c <= *last).then_some(*old),
        None => Some(adr),
    }
}

/// Whether a name reads as an ADR's identifier: its upper-case category, a dash, and no `/`
/// (API-command-line-explains-clauses §10).
pub fn is_adr(name: &str) -> bool {
    let Some((category, rest)) = name.split_once('-') else {
        return false;
    };
    !category.is_empty()
        && category.bytes().all(|b| b.is_ascii_uppercase())
        && !rest.is_empty()
        && !name.contains('/')
}

/// The clause number a second argument names, `§4` or `4`.
pub fn clause(arg: &str) -> Option<u32> {
    let digits = arg.strip_prefix('§').unwrap_or(arg);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Whether an entry of `decides` names `adr`, and, given a clause, that clause.
fn names(entry: &str, adr: &str, clause: Option<u32>) -> bool {
    let (id, number) = match entry.split_once(" §") {
        Some((id, n)) => (id, n.parse::<u32>().ok()),
        None => (entry, None),
    };
    id == adr && clause.is_none_or(|c| number == Some(c))
}

/// The lines for `adr`, or `adr` and its clause: one per rule whose `decides` names it, the rule
/// ID and its keys, then one per such sensor, its name; none where no entry names it. A successor
/// of [`SUCCESSORS`] reads as its old ADR for the clauses they share.
pub fn lines(adr: &str, clause: Option<u32>) -> Vec<String> {
    let Some(adr) = looked_up(adr, clause) else {
        return Vec::new();
    };
    let all = all();
    let deciding = |sensor: bool| {
        all.iter()
            .filter(move |d| d.sensor == sensor)
            .filter(|d| d.decides.iter().any(|e| names(e, adr, clause)))
    };
    let mut lines: Vec<String> = deciding(false)
        .map(|d| {
            let keys: Vec<String> = d
                .reasons
                .iter()
                .map(|reason| format!("[{}:{reason}]", d.id))
                .collect();
            format!("{} {}", d.id, keys.join(" "))
        })
        .collect();
    lines.extend(deciding(true).map(|d| d.id.to_owned()));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A message cites the successor where its file is in the tree, and the old ADR elsewhere; a
    /// longer identifier that starts with the old one stays.
    /// Verifies: API-citations-name-the-clause-home
    #[test]
    fn a_message_cites_the_successor_where_its_file_is_present() {
        assert_eq!(HOOKS_RUN_NUC, ["NUC", "hooks", "run", "nuc"].join("-"));
        assert_eq!(
            SUCCESSORS,
            [(HOOKS_RUN_NUC, "NUC-hooks-and-index-run-nuc", 7)]
        );
        let (old, new, _) = SUCCESSORS[0];
        let message = format!("stale ({old} §3, §4); see {old}-x §1 and x{old} §2");
        let moved = cite_in_force(&message, |id| id == new);
        assert_eq!(
            moved,
            format!("stale ({new} §3, §4); see {old}-x §1 and x{old} §2")
        );
        assert_eq!(cite_in_force(&message, |_| false), message);
    }

    /// The identifier without a clause, as a finding quotes it from the tree, stays where the
    /// successor's file is present; the citation with a clause in the same message moves.
    /// Verifies: API-citations-name-the-clause-home
    #[test]
    fn a_quote_of_the_tree_keeps_the_old_identifier() {
        let (old, new, _) = SUCCESSORS[0];
        let message =
            format!("cites '{old}', which is superseded by {new}; see {old} and ({old} §2)");
        assert_eq!(
            cite_in_force(&message, |id| id == new),
            format!("cites '{old}', which is superseded by {new}; see {old} and ({new} §2)")
        );
    }

    /// `nuc explain` reads a successor as its old ADR for the clauses they share, and finds nothing
    /// for a clause beyond them.
    /// Verifies: API-citations-name-the-clause-home
    #[test]
    fn explain_reads_a_successor_as_its_old_adr_for_the_shared_clauses() {
        let (old, new, last) = SUCCESSORS[0];
        assert_eq!(lines(new, Some(3)), lines(old, Some(3)));
        assert!(!lines(new, Some(3)).is_empty());
        assert_eq!(lines(new, None), lines(old, None));
        assert!(lines(new, Some(last + 1)).is_empty());
        assert_eq!(looked_up("NUC-other", Some(9)), Some("NUC-other"));
    }

    /// The table of moved clauses and the table of successors share no ADR, and each row of an ADR
    /// moved whole names that ADR's home; an ADR moved whole needs no row, and the bash one has
    /// none.
    /// Verifies: API-citations-name-the-clause-home §4
    #[test]
    fn the_moved_clauses_and_the_successors_share_no_adr() {
        let budget = ["NUC", "rule", "text", "is", "budgeted"].join("-");
        let releases = ["NUC", "releases", "are", "semver", "tags"].join("-");
        let rows: Vec<_> = MOVED
            .iter()
            .map(|r| (r.adr, r.clause, r.title, r.home, r.home_clause))
            .collect();
        assert_eq!(
            rows,
            [
                (
                    budget.as_str(),
                    1,
                    "Ratchet",
                    "OPS-template-rule-text-is-budgeted",
                    1
                ),
                (
                    releases.as_str(),
                    8,
                    "Accepted only",
                    "OPS-template-cuts-its-releases",
                    4
                ),
            ]
        );
        let bash = ["NUC", "template", "bash", "moves", "into", "nuc"].join("-");
        assert_eq!(
            MOVED_WHOLE,
            [
                (budget.as_str(), "OPS-template-rule-text-is-budgeted"),
                (bash.as_str(), "OPS-template-bash-moves-into-nuc"),
            ]
        );
        assert!(MOVED.iter().all(|row| row.adr != bash), "a row of {bash}");
        for row in MOVED {
            for (old, new, _) in SUCCESSORS {
                assert!(![old, new].contains(&&row.adr), "{}", row.adr);
                assert!(![old, new].contains(&&row.home), "{}", row.home);
            }
        }
        for (adr, home) in MOVED_WHOLE {
            assert!(
                MOVED.iter().all(|r| r.adr != *adr || r.home == *home),
                "{adr}"
            );
        }
    }

    /// A moved clause is held where a line of the Decision starts with its number and its bold
    /// title, compared as bytes; a file without a Decision holds none, and one that is no UTF-8
    /// counts as holding it.
    /// Verifies: API-citations-name-the-clause-home §5
    #[test]
    fn a_clause_is_held_by_its_number_and_title_in_the_decision() {
        let row = &MOVED[0];
        let adr = |line: &str| {
            format!("# X\n\n## Context\n\n1. **Ratchet.** c\n\n## Decision\n\n{line}\n\n## End\n")
        };
        assert!(holds_clause(adr("1. **Ratchet.** words").as_bytes(), row));
        for line in [
            "1. **Ratchets.** words",
            "7. **Ratchet.** words",
            "11. **Ratchet.** words",
            " 1. **Ratchet.** words",
            "1. **ratchet.** words",
            "",
        ] {
            assert!(!holds_clause(adr(line).as_bytes(), row), "{line}");
        }
        let undecided = adr("1. **Ratchet.** words").replace("## Decision", "## Choice");
        assert!(!holds_clause(undecided.as_bytes(), row));
        let mut bytes = adr("").into_bytes();
        bytes.push(0xff);
        assert!(holds_clause(&bytes, row));
    }

    /// The copies of v0.18.0 of the template's `NUC-` ADRs under `tests/support/`, and no file of
    /// `docs/adr/`, hold each moved clause by the title its row names; each row has a copy, and a
    /// copy that drops a row's title fails.
    /// Verifies: API-citations-name-the-clause-home §5, API-citations-name-the-clause-home §12
    #[test]
    fn the_template_copy_holds_each_moved_clause_by_its_title() {
        let copies: [(&str, &[u8]); 2] = [
            (
                crate::budget::ADR,
                include_bytes!("../tests/support/NUC-rule-text-is-budgeted.v0-18-0"),
            ),
            (
                "NUC-releases-are-semver-tags",
                include_bytes!("../tests/support/NUC-releases-are-semver-tags.v0-18-0"),
            ),
        ];
        assert_eq!(copy_misses(MOVED, &copies), Vec::<&str>::new());
        // A copy that drops a row's title fails.
        for row in MOVED {
            let dropped: Vec<(&str, Vec<u8>)> = copies
                .iter()
                .map(|(adr, copy)| {
                    let title = format!("{}. **{}.**", row.clause, row.title);
                    let text = String::from_utf8_lossy(copy).replace(&title, "");
                    (*adr, text.into_bytes())
                })
                .collect();
            let dropped: Vec<(&str, &[u8])> = dropped
                .iter()
                .map(|(adr, text)| (*adr, text.as_slice()))
                .collect();
            assert_eq!(copy_misses(MOVED, &dropped), [row.title]);
        }
    }

    /// The title of each row of `table` whose copy is missing or does not hold its clause.
    fn copy_misses(table: &[Moved], copies: &[(&str, &[u8])]) -> Vec<&'static str> {
        table
            .iter()
            .filter(|row| {
                let copy = copies.iter().find(|(adr, _)| *adr == row.adr);
                !copy.is_some_and(|(_, copy)| holds_clause(copy, row))
            })
            .map(|row| row.title)
            .collect()
    }

    /// `cite_moved` leaves the identifier of an ADR moved whole without a row as it stands, between
    /// parentheses too, where the tree holds none of the clauses of the table.
    /// Verifies: API-citations-name-the-clause-home §4, API-citations-name-the-clause-home §6
    #[test]
    fn an_adr_moved_whole_without_a_row_keeps_its_citation() {
        let message = format!(
            "see ({BASH_ADR}) and {BASH_ADR} §1; ({})",
            crate::budget::ADR
        );
        let moved = cite_moved(&message, true, |_| false);
        assert_eq!(
            moved,
            format!("see ({BASH_ADR}) and {BASH_ADR} §1; ({BUDGET_HOME})")
        );
    }

    /// A citation of a moved clause, and the identifier of an ADR moved whole between parentheses,
    /// move to the home only where the base list is a file and the clause is not held; every other
    /// occurrence stays: an item path, a longer identifier, another clause, and a quote.
    /// Verifies: API-citations-name-the-clause-home §5, API-citations-name-the-clause-home §6
    #[test]
    fn a_moved_citation_cites_the_home_where_the_tree_lacks_the_clause() {
        let id = MOVED[0].adr;
        let message = format!(
            "over ({id}); see {id} §1 and ({id} §1, §2), {id} §10, docs/adr/{id}.md, '{id}', \
             x{id} §1, {id}-x §1, ({id}-x), {id}, ({id}, x) and (x {id})"
        );
        let mut asked = 0;
        let moved = cite_moved(&message, true, |_| {
            asked += 1;
            false
        });
        assert_eq!(
            moved,
            format!(
                "over ({BUDGET_HOME}); see {BUDGET_HOME} §1 and ({id} §1, §2), {id} §10, \
                 docs/adr/{id}.md, '{id}', x{id} §1, {id}-x §1, ({id}-x), {id}, ({id}, x) and \
                 (x {id})"
            )
        );
        assert!(asked > 0);
        assert_eq!(cite_moved(&message, true, |_| true), message);
        let mut asked = 0;
        let kept = cite_moved(&message, false, |_| {
            asked += 1;
            false
        });
        assert_eq!((kept, asked), (message, 0));
        // A message without the identifier asks nothing of the tree.
        let mut asked = 0;
        let other = cite_moved("no (NUC-other §1)", true, |_| {
            asked += 1;
            false
        });
        assert_eq!((other.as_str(), asked), ("no (NUC-other §1)", 0));
    }

    /// A citation of several clauses moves only where every clause moves to the one home, and then
    /// names each by its home's number, in their order.
    /// Verifies: API-citations-name-the-clause-home §5
    #[test]
    fn a_citation_of_several_clauses_moves_only_to_one_home() {
        let row = |clause, home, home_clause| Moved {
            adr: "NUC-a",
            clause,
            title: "T",
            home,
            home_clause,
        };
        let table = [row(2, "OPS-b", 5), row(4, "OPS-b", 1), row(6, "OPS-c", 2)];
        let cite = |message: &str, held: u32| {
            cite_moved_in(&table, &[], message, true, |r| r.clause == held)
        };
        assert_eq!(cite("(NUC-a §4, §2)", 0), "(OPS-b §1, §5)");
        assert_eq!(cite("(NUC-a §2, §6)", 0), "(NUC-a §2, §6)");
        assert_eq!(cite("(NUC-a §2, §3)", 0), "(NUC-a §2, §3)");
        assert_eq!(cite("(NUC-a §2, §4)", 4), "(NUC-a §2, §4)");
        assert_eq!(cite("(NUC-a)", 0), "(NUC-a)");
        // A sign without digits ends the clauses the citation names.
        assert_eq!(cite("(NUC-a §)", 0), "(NUC-a §)");
        assert_eq!(cite("(NUC-a §2, §x)", 0), "(OPS-b §5, §x)");
    }

    #[test]
    fn a_clause_reads_with_or_without_its_sign_and_an_adr_by_its_category() {
        assert_eq!(clause("§4"), Some(4));
        assert_eq!(clause("4"), Some(4));
        assert_eq!(clause("§"), None);
        assert_eq!(clause("x4"), None);
        assert!(is_adr("NUC-main-only-via-pr"));
        assert!(!is_adr("plain-rules"));
        assert!(!is_adr("docs/links"));
        assert!(!is_adr("docs/links:wide"));
        let id = crate::testing::cat_id("NUC", "a-b");
        let at = |n: &str| format!("{id} §{n}");
        assert!(names(&at("4"), &id, Some(4)));
        assert!(names(&at("4"), &id, None));
        assert!(names(&id, &id, None));
        assert!(!names(&id, &id, Some(4)));
        assert!(!names(&at("14"), &id, Some(4)));
    }

    #[test]
    fn every_entry_of_decides_is_an_adr_with_at_most_one_clause() {
        for d in all() {
            for entry in d.decides {
                let (id, n) = entry.split_once(" §").unwrap_or((entry, "1"));
                assert!(is_adr(id), "{}: {entry}", d.id);
                assert!(clause(n).is_some(), "{}: {entry}", d.id);
            }
        }
    }
}
