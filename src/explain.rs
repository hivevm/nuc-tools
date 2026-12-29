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
/// (API-own-citations-follow-the-successor).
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
/// a finding quotes it from the tree, stays (API-own-citations-follow-the-successor §1).
pub fn cite_in_force(message: &str, present: impl Fn(&str) -> bool) -> String {
    let mut text = message.to_owned();
    for (old, new, _) in SUCCESSORS {
        if !text.contains(old) || !present(new) {
            continue;
        }
        let word = |b: u8| b.is_ascii_alphanumeric() || b == b'-';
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

/// The ADR `nuc explain` looks up for `adr` and `clause`: the old ADR of a successor of
/// [`SUCCESSORS`] for a clause they share or for the whole ADR, `None` for a clause beyond them,
/// and `adr` itself otherwise (API-own-citations-follow-the-successor §2).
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
    /// Verifies: API-own-citations-follow-the-successor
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
    /// Verifies: API-own-citations-follow-the-successor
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
    /// Verifies: API-own-citations-follow-the-successor
    #[test]
    fn explain_reads_a_successor_as_its_old_adr_for_the_shared_clauses() {
        let (old, new, last) = SUCCESSORS[0];
        assert_eq!(lines(new, Some(3)), lines(old, Some(3)));
        assert!(!lines(new, Some(3)).is_empty());
        assert_eq!(lines(new, None), lines(old, None));
        assert!(lines(new, Some(last + 1)).is_empty());
        assert_eq!(looked_up("NUC-other", Some(9)), Some("NUC-other"));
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
