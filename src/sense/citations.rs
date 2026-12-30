//! `nuc sense citations`: a sensor of `nuc`'s own, which no template release ships
//! (API-sensors-ported-settings-read-inside). For each accepted ADR it names the files whose
//! `Verifies:` markers cite it, read as traceability/coverage reads them, so that a reviewer sees
//! which decision rests on a single file. It fails nothing.

use std::collections::{BTreeMap, BTreeSet};

use super::Sensor;
use crate::adr;
use crate::bash;
use crate::rules::docs_base_blobs::Base;
use crate::rules::traceability_coverage::{Exemption, cited_by_nuc, exemption};
use crate::traceability;

/// The sensor.
pub const SENSOR: Sensor = Sensor {
    name: "citations",
    explain: "A sensor of nuc's own. It reads the Verifies: markers of the files git does not \
              ignore that are not Markdown, as traceability/coverage reads them, and the ADRs. \
              It reports one line for each accepted ADR, naming the files whose markers cite it, \
              marked (1 file) where one file alone does; an ADR whose Enforcement declares it not \
              mechanically decidable is shown so, and a NUC- ADR the tests of nuc cite is shown as \
              cited by nuc. It fails nothing and takes no --require.",
    decides: &["API-sensors-ported-settings-read-inside"],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &["markers", "file", super::ENVIRONMENT, super::FLOOR],
};

/// The label that opens the report.
pub const LABEL: &str = "Citations sensor";

/// The report: a line for each accepted ADR of `record`, in the byte order of their names, with
/// the files of `markers` that cite it, in the byte order of their paths.
pub fn report(markers: &BTreeMap<String, Vec<u8>>, record: &adr::Dir, base: &Base) -> Vec<u8> {
    let mut files: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for citation in traceability::citations(markers) {
        files.entry(citation.id).or_default().insert(
            markers
                .get_key_value(&citation.file)
                .map_or("", |(k, _)| k.as_str()),
        );
    }
    let by_nuc: BTreeSet<String> = cited_by_nuc(base).into_iter().collect();
    let mut lines = Vec::new();
    for (name, header) in adr::named_headers(record) {
        let status = header.field("Status").unwrap_or(b"");
        if !bash::contains(status, "🟢".as_bytes()) {
            continue;
        }
        let id = name.strip_suffix(".md").unwrap_or(name);
        let citing = files.get(id);
        let mut parts = Vec::new();
        if let Some(citing) = citing {
            let named: Vec<&str> = citing.iter().copied().collect();
            let mut part = named.join(", ");
            if named.len() == 1 {
                part.push_str(" (1 file)");
            }
            parts.push(part);
        }
        if by_nuc.contains(id) {
            parts.push("cited by nuc".to_owned());
        }
        match exemption(&record[name]) {
            Exemption::Reasoned => parts.push("not mechanically decidable".to_owned()),
            Exemption::Unreasoned => {
                parts.push("not mechanically decidable, without a reason".to_owned());
            }
            Exemption::None => {}
        }
        if parts.is_empty() {
            parts.push("no file".to_owned());
        }
        lines.push(format!("  - {id}: {}\n", parts.join("; ")));
    }
    let mut report = format!(
        "{LABEL}: the files whose Verifies: markers cite each of the {} accepted ADRs:\n",
        lines.len()
    );
    report.extend(lines);
    report.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cat_id;

    fn adr_file(id: &str, status: &str, enforcement: &str) -> (String, Vec<u8>) {
        (
            format!("{id}.md"),
            format!(
                "# {id}: T\n\n- **Status:** {status}\n\n## Decision\n\nWe will.\n\n\
                 ## Enforcement\n\n{enforcement}\n"
            )
            .into_bytes(),
        )
    }

    #[test]
    fn each_accepted_adr_names_its_files_and_one_file_is_marked() {
        let (a, b, c, d) = (
            cat_id("SEC", "a-rule"),
            cat_id("SEC", "b-rule"),
            cat_id("SEC", "c-rule"),
            cat_id("SEC", "d-rule"),
        );
        let e = cat_id("SEC", "e-rule");
        let record: adr::Dir = [
            adr_file(&a, "🟢 accepted", "A test."),
            adr_file(&b, "🟢 accepted", "Tests."),
            adr_file(
                &c,
                "🟢 accepted",
                "**Not mechanically decidable:** no test can.",
            ),
            adr_file(&d, "🟡 proposed", "A test."),
            adr_file(&e, "🟢 accepted", "**Not mechanically decidable:**"),
        ]
        .into_iter()
        .collect();
        let markers: BTreeMap<String, Vec<u8>> = [
            (
                "tests/one.rs".to_owned(),
                format!("// Verifies: {a}, {b}\n").into_bytes(),
            ),
            (
                "tests/two.rs".to_owned(),
                format!("// Verifies: {b}\n// {a}\n").into_bytes(),
            ),
        ]
        .into_iter()
        .collect();
        let report = String::from_utf8(report(&markers, &record, &Base::default())).unwrap();
        assert_eq!(
            report,
            format!(
                "{LABEL}: the files whose Verifies: markers cite each of the 4 accepted ADRs:\n  \
                 - {a}: tests/one.rs (1 file)\n  - {b}: tests/one.rs, tests/two.rs\n  \
                 - {c}: not mechanically decidable\n  - {e}: not mechanically decidable, without a \
                 reason\n"
            )
        );
    }
}
