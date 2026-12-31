//! Check 8 of the template's `scripts/check-docs.sh`: the `**Supersedes:**` field of an ADR and
//! the `⚪ superseded by <CAT>-<slug>` status line of every ADR it names agree, both ways. A name
//! that matches no file is the reference rule's. The old line flips when a human accepts the new
//! ADR: a proposed or rejected one names old ADRs that keep their status, and an old ADR names no
//! successor that is not accepted. One superseded in its turn counts as accepted, so a chain stays
//! whole. The `Extends:` and `Narrows:` fields of a superseded or rejected ADR are not read
//! (API-inactive-adr-fields-unread).

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-supersessions";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &[
        "unflipped",
        "unnamed",
        "unclaimed",
        "unaccepted",
        "base",
        "field",
        "clause",
    ],
    explain: "The '**Supersedes:**' field of a new ADR and the '⚪ superseded by <CAT>-<slug>' \
              status line of every old one it names, one or several it consolidates, name each \
              other. The two halves stand in two files, and the index check sees neither one \
              missing. Every name of a Supersedes field counts, on whichever line it sits. The \
              old line flips only when a human accepts the new ADR, so a proposed one leaves the \
              old ones in force. No project ADR supersedes an ADR of the base, and each clause an \
              Extends or Narrows field names is a numbered clause of that ADR's Decision. The \
              Extends and Narrows fields of an ADR whose status holds ⚪ or 🔴 are not read.",
    decides: &[
        "NUC-adrs-are-named-by-category §4",
        "NUC-base-is-fixed §1",
        "NUC-base-is-fixed §2",
        "NUC-base-is-fixed §3",
        "API-inactive-adr-fields-unread",
    ],
    reads: &[Input::Adr],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// Whether a status line holds 🟢 or ⚪, as `status_emoji` gives its emoji.
fn accepted_or_superseded(status: &[u8]) -> bool {
    matches!(adr::status_emoji(status).0, Some("🟢" | "⚪"))
}

/// The check by identifier: once an ADR is accepted, each it supersedes says it is superseded by
/// it; a superseded one names its successor, which claims it and is accepted; no project ADR
/// supersedes the base; and an Extends or Narrows field of an ADR that is neither superseded nor
/// rejected names clauses of the base that its Decision has.
fn check(inputs: &Inputs) -> Vec<Finding> {
    let headers = adr::named_headers(&inputs.adr);
    let categories = adr::categories(inputs.adr.get("README.md").map(Vec::as_slice));
    let id_of = |name: &str| name.strip_suffix(".md").unwrap_or(name).to_owned();
    let by_id: std::collections::BTreeMap<String, &str> =
        headers.keys().map(|name| (id_of(name), *name)).collect();
    let refs = |text: &[u8]| -> Vec<String> {
        adr::named_references(text, &categories)
            .into_iter()
            .map(show)
            .collect()
    };
    let at = |name: &str, reason, message: String| Finding {
        rule: RULE_ID,
        reason,
        file: format!("docs/adr/{name}"),
        line: None,
        message,
    };
    let mut found = Vec::new();
    for (name, header) in &headers {
        let nr = id_of(name);
        let status = header.field("Status").unwrap_or(b"");
        let accepted = accepted_or_superseded(status);
        for target in refs(&header.supersedes) {
            if target.starts_with("NUC-") && !name.starts_with("NUC-") {
                found.push(at(name, "base", format!(
                    "supersedes {target} — no project ADR supersedes the base; extend or narrow its clause, or fork the template (NUC-base-is-fixed §1)"
                )));
            }
            if let Some(&target_name) = by_id.get(&target).filter(|_| accepted) {
                let target_status = headers[target_name].field("Status").unwrap_or(b"");
                if adr::named_successor(target_status, &categories).as_deref() != Some(nr.as_str())
                {
                    found.push(at(target_name, "unflipped", format!(
                        "{name} supersedes it, but its status line does not say 'superseded by {nr}'"
                    )));
                }
            }
        }
        match adr::named_successor(status, &categories) {
            None if adr::status_emoji(status).0 == Some("⚪") => found.push(at(
                name,
                "unnamed",
                "status is ⚪ but the line names no superseding ADR".to_owned(),
            )),
            None => {}
            Some(next) => {
                if let Some(&next_name) = by_id.get(&next) {
                    if !refs(&headers[next_name].supersedes).contains(&nr) {
                        found.push(at(next_name, "unclaimed", format!(
                            "{name} says it supersedes, but it carries no '**Supersedes:**' field naming {nr}"
                        )));
                    }
                    if !accepted_or_superseded(headers[next_name].field("Status").unwrap_or(b"")) {
                        found.push(at(name, "unaccepted", format!(
                            "superseded by {next}, which is not accepted — the status line flips when the human accepts {next}"
                        )));
                    }
                }
            }
        }
        for (field, text) in [("Extends", &header.extends), ("Narrows", &header.narrows)] {
            // A superseded or rejected ADR binds nothing, so its fields name no clause in force.
            if text.is_empty() || adr::names_inactive(status) {
                continue;
            }
            let named = adr::clauses(text);
            if named.is_empty() {
                found.push(at(name, "field", format!(
                    "the {field} field names no clause of a NUC- ADR, 'NUC-<slug> §n' (NUC-base-is-fixed §1)"
                )));
            }
            for (target, number) in named {
                let Some(&target_name) = by_id.get(&target) else {
                    continue;
                };
                let decision = adr::section(&inputs.adr[target_name], "Decision");
                let clause = format!("{number}. ");
                if !decision
                    .iter()
                    .any(|line| line.starts_with(clause.as_bytes()))
                {
                    found.push(at(
                        name,
                        "clause",
                        format!("{field} {target} §{number}, a clause its Decision does not have"),
                    ));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    /// The key, `<rule ID>:<reason>`, and the file of each finding.
    fn found(adrs: &[(String, String)]) -> Vec<(String, String)> {
        let inputs = Inputs {
            adr: adrs
                .iter()
                .map(|(id, text)| (format!("{id}.md"), text.as_bytes().to_vec()))
                .collect(),
            ..Inputs::default()
        };
        check(&inputs)
            .into_iter()
            .map(|f| (format!("{}:{}", f.rule, f.reason), f.file))
            .collect()
    }

    fn adr(id: &str, status: &str, supersedes: &str) -> (String, String) {
        (
            id.to_owned(),
            format!("# {id}: x\n\n- **Status:** {status}\n{supersedes}- **Applies to:** x\n"),
        )
    }

    #[test]
    fn an_adr_of_the_base_may_supersede_the_base_and_a_project_adr_may_not() {
        let (new, old) = (cat_id("NUC", "new-rule"), cat_id("NUC", "old-rule"));
        let field = format!("- **Supersedes:** {old}\n");
        let base = [
            adr(&new, "🟢 accepted", &field),
            adr(&old, &format!("⚪ superseded by {new}"), ""),
        ];
        assert_eq!(found(&base), []);
        let project = cat_id("SEC", "own-rule");
        let mut adrs = base.to_vec();
        adrs.push(adr(&project, "🟡 proposed", &field));
        assert_eq!(
            found(&adrs),
            [(
                "docs/adr-supersessions:base".to_owned(),
                format!("docs/adr/{project}.md")
            )]
        );
    }

    #[test]
    fn a_superseded_status_without_a_successor_fails() {
        let id = cat_id("SEC", "old-rule");
        assert_eq!(
            found(&[adr(&id, "⚪ superseded", "")]),
            [(
                "docs/adr-supersessions:unnamed".to_owned(),
                format!("docs/adr/{id}.md")
            )]
        );
    }
}
