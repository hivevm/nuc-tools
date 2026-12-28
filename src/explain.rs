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
/// ID and its keys, then one per such sensor, its name; none where no entry names it.
pub fn lines(adr: &str, clause: Option<u32>) -> Vec<String> {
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
