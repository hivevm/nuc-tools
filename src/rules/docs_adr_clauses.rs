//! `docs/adr-clauses` (API-clause-citations-name-held-clauses): outside `docs/adr/`, each citation
//! of a `NUC-` clause names a clause that the tree's file of that ADR holds. A citation is a
//! `NUC-` identifier as `docs/adr-refs` reads one, followed by ` §n` and each `, §m` after it, on
//! the lines `docs/adr-refs` reads for its reason `inactive`. The file holds the clauses of its
//! Decision, as `nuc explain` reads them ([`crate::explain::decided_clauses`]). An identifier
//! without a file is left to `docs/adr-refs`. `nuc` has no bash check of this kind, and no
//! template release names the rule, so it ships off.

use super::{EARLIEST, Input, Inputs, Rule};
use crate::adr::{self, show};
use crate::bash;
use crate::finding::Finding;

pub const RULE_ID: &str = "docs/adr-clauses";

/// The ADR that decides the rule, which its message cites.
pub const ADR: &str = "API-clause-citations-name-held-clauses";

pub const RULE: Rule = Rule {
    id: RULE_ID,
    reasons: &["absent"],
    explain: "Outside docs/adr/, each citation of a NUC- clause, the identifier followed by ' §n' \
              and each ', §m' after it, names a clause that the tree's docs/adr/<identifier>.md \
              holds: a line of its ## Decision section that starts with 'n. **'. A citation in the \
              text of a Markdown link counts, and one in a Markdown code span does not; the prose \
              form 'clause n of' is not read. It reads the lines docs/adr-refs reads for its \
              reason inactive, so a file .gitattributes marks 'linguist-generated' is not read, \
              nor a pinned hook. A file without a ## Decision heading holds no clause, and one \
              that is no UTF-8 holds every clause; an identifier without a file is left to \
              docs/adr-refs. Each clause of an ADR fails at most once a line. The rule ships off: \
              it runs only where the rules of nuc.toml name it, and no template release up to \
              v0.19.0 names it (API-clause-citations-name-held-clauses).",
    decides: &["NUC-adrs-are-named-by-category §6", ADR],
    reads: &[Input::Adr, Input::TextFiles, Input::Generated],
    since: EARLIEST,
    check: |inputs| check(inputs).into(),
};

/// Each clause a `NUC-` citation outside `docs/adr/` names that the file of its ADR does not hold,
/// at most once a line for one clause of one ADR.
fn check(inputs: &Inputs) -> Vec<Finding> {
    let categories = adr::categories(inputs.adr.get("README.md").map(Vec::as_slice));
    let mut found = Vec::new();
    for (path, text) in &inputs.text_files {
        // The record keeps its text, and a generated file the words of another tree.
        if path.starts_with("docs/adr/") || inputs.generated.contains(path) {
            continue;
        }
        for (n, raw) in bash::awk_lines(text).into_iter().enumerate() {
            if !adr::holds_reference(raw, &categories) {
                continue;
            }
            let line = if path.ends_with(".md") {
                adr::code_spans_out(raw)
            } else {
                raw.to_vec()
            };
            let mut seen: Vec<(String, u32)> = Vec::new();
            for reference in adr::named_references(&line, &categories) {
                if !reference.starts_with(b"NUC-") {
                    continue;
                }
                let end = reference.as_ptr() as usize - line.as_ptr() as usize + reference.len();
                let Some((cited, _)) = crate::explain::clauses(&line[end..]) else {
                    continue;
                };
                let id = show(reference);
                let Some(held) = inputs
                    .adr
                    .get(&format!("{id}.md"))
                    .and_then(|file| crate::explain::decided_clauses(file))
                else {
                    continue;
                };
                let mut numbers: Vec<u32> = held.iter().map(|(n, _)| *n).collect();
                numbers.sort_unstable();
                numbers.dedup();
                for clause in cited {
                    let key = (id.clone(), clause);
                    if numbers.contains(&clause) || seen.contains(&key) {
                        continue;
                    }
                    seen.push(key);
                    found.push(Finding {
                        rule: RULE_ID,
                        reason: "absent",
                        file: path.clone(),
                        line: Some(n + 1),
                        message: message(&id, clause, &numbers),
                    });
                }
            }
        }
    }
    found
}

/// The message on a citation of clause `clause` of `id`, whose file holds `held`. It names the
/// clause as `clause n of`, so that no rewriting of `nuc`'s own citations moves it.
fn message(id: &str, clause: u32, held: &[u32]) -> String {
    let holds = if held.is_empty() {
        "no clause".to_owned()
    } else {
        let numbers: Vec<String> = held.iter().map(u32::to_string).collect();
        format!("clauses {}", numbers.join(", "))
    };
    format!(
        "cites clause {clause} of {id}, which docs/adr/{id}.md does not hold: it holds {holds} \
         ({ADR})"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    /// The findings of the rule on the files, by `file:line: message`.
    fn run(files: &[(&str, &[u8])]) -> Vec<String> {
        let mut inputs = Inputs::default();
        for (path, bytes) in files {
            if let Some(name) = path.strip_prefix("docs/adr/") {
                inputs.adr.insert(name.to_owned(), bytes.to_vec());
            }
            inputs.text_files.insert((*path).to_owned(), bytes.to_vec());
        }
        check(&inputs)
            .into_iter()
            .map(|f| format!("{}:{}: {}", f.file, f.line.unwrap_or(0), f.message))
            .collect()
    }

    /// A citation names the clauses of its ` §n` and each `, §m` after it; one with a clause the
    /// file holds, one of another category, one without a clause, and one in a source file's
    /// text pass; a clause held twice is listed once.
    /// Verifies: API-clause-citations-name-held-clauses §2
    /// Verifies: API-clause-citations-name-held-clauses §4
    #[test]
    fn a_citation_of_a_clause_the_file_lacks_fails_once_a_line() {
        let (x, own) = (cat_id("NUC", "x-rule"), cat_id("OPS", "own-rule"));
        let adr = format!("# {x}\n\n## Decision\n\n1. **A.** a\n3. **C.** c\n3. **C.** c\n");
        let own_adr = format!("# {own}\n\n## Decision\n\n1. **A.** a\n");
        let notes =
            format!("{x} §1, §2, §3, §2.\n{own} §7 and {x}.\n{x}§2 and {x} §\n// see {x} §01\n");
        let found = run(&[
            (&format!("docs/adr/{x}.md"), adr.as_bytes()),
            (&format!("docs/adr/{own}.md"), own_adr.as_bytes()),
            ("src/notes.rs", notes.as_bytes()),
        ]);
        assert_eq!(
            found,
            [format!(
                "src/notes.rs:1: cites clause 2 of {x}, which docs/adr/{x}.md does not hold: it \
                 holds clauses 1, 3 (API-clause-citations-name-held-clauses)"
            )]
        );
    }

    /// The clauses of a Decision start a line with `n. **`, the number without a leading zero.
    /// Verifies: API-clause-citations-name-held-clauses §3
    #[test]
    fn the_clauses_held_are_the_numbered_lines_of_the_decision() {
        let text = b"# X\n\n## Context\n\n4. **Context.** c\n\n## Decision\n\n1. **A.** a\n \
                     2. **B.** b\n03. **C.** c\n5. *E.* e\n6. **F.** f\n\n## End\n\n7. **G.** g\n";
        let held: Vec<u32> = crate::explain::decided_clauses(text)
            .expect("UTF-8")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(held, [1, 6]);
    }
}
