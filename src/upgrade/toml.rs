//! `nuc.toml` decided by its parts (API-upgrade-drops-unchanged-template-tables): the `rules` array
//! merged
//! three ways, `minimum` merged as one value, the setup tables left out of a project set up
//! already, and the rest decided as every other path. The text is read by its lines, as `config`
//! reads it; a file whose `rules` array does not hold each rule on a line of its own, or that has
//! no `minimum`, is not decided here.

use std::collections::BTreeSet;

use crate::finding::Finding;

use super::{BOTH, FILE, SETUP};

/// What a judgment on `nuc.toml` adds where the file is out of the form the merge reads.
pub const NOT_MERGED: &str = "; its rules and its minimum were not merged, since the nuc.toml of \
                              the old release, the new one, or the project does not hold its rules \
                              array with each rule on a line of its own and one minimum";

/// The label a setup table's starts with.
pub const SETUP_LABEL: &str = "Setup ";

/// A line of the `rules` array: a rule with its line, or a comment alone or a blank.
#[derive(Debug, Clone)]
enum Item {
    Rule(String, String),
    Other(String),
}

/// One `nuc.toml` read by its parts: its lines, the lines of its `rules` array, the array's items,
/// the line of `minimum` and its value, and its setup tables, each a label and its lines.
struct Parts<'a> {
    lines: Vec<&'a str>,
    rules: std::ops::RangeInclusive<usize>,
    items: Vec<Item>,
    minimum: usize,
    value: String,
    setup: Vec<(String, std::ops::RangeInclusive<usize>)>,
}

/// The line without a comment that starts outside a string.
fn code(line: &str) -> &str {
    let mut in_string = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..i],
            _ => {}
        }
    }
    line
}

/// The top-level key of a line `key = value`, before the first table header, and its value.
fn key(line: &str) -> Option<(&str, &str)> {
    let (name, value) = code(line).split_once('=')?;
    Some((name.trim(), value.trim()))
}

/// The one quoted string a value is, without its quotes.
fn quoted(value: &str) -> Option<&str> {
    let inner = value.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains('"')).then_some(inner)
}

/// The rule a line of the array names, `"id"` with an optional comma, and nothing else but a
/// comment; none for a line of a comment alone or a blank; an error for any other line.
fn rule_of(line: &str) -> Result<Option<String>, ()> {
    let code = code(line).trim();
    if code.is_empty() {
        return Ok(None);
    }
    let value = code.strip_suffix(',').unwrap_or(code).trim_end();
    quoted(value).map(|id| Some(id.to_owned())).ok_or(())
}

/// Each `[[check]]` table whose label starts with `Setup `: its label and its lines, from the
/// comment lines right above it through the line that ends its last value.
fn setup_tables(lines: &[&str]) -> Vec<(String, std::ops::RangeInclusive<usize>)> {
    let headers: Vec<usize> = (0..lines.len())
        .filter(|&n| code(lines[n]).trim().starts_with('['))
        .collect();
    let mut tables = Vec::new();
    for (at, &start) in headers.iter().enumerate() {
        if code(lines[start]).trim() != "[[check]]" {
            continue;
        }
        let end = headers.get(at + 1).copied().unwrap_or(lines.len());
        let label = (start + 1..end)
            .filter_map(|n| key(lines[n]))
            .find(|(name, _)| *name == "label")
            .and_then(|(_, value)| quoted(value).map(str::to_owned));
        let Some(label) = label.filter(|label| label.starts_with(SETUP_LABEL)) else {
            continue;
        };
        let above = (0..start)
            .rev()
            .take_while(|&n| lines[n].trim_start().starts_with('#'))
            .last()
            .unwrap_or(start);
        // The blank lines that part it from what stands above go with it, so that a table left
        // out leaves no blank behind.
        let above = (0..above)
            .rev()
            .take_while(|&n| lines[n].trim().is_empty())
            .last()
            .unwrap_or(above);
        let through = (start..end)
            .rev()
            .find(|&n| !code(lines[n]).trim().is_empty())
            .unwrap_or(start);
        tables.push((label, above..=through));
    }
    tables
}

/// The parts of `text`, or none where it is not in the form the merge reads.
fn parts(text: &str) -> Option<Parts<'_>> {
    let lines: Vec<&str> = text.split('\n').collect();
    let top = (0..lines.len())
        .find(|&n| code(lines[n]).trim().starts_with('['))
        .unwrap_or(lines.len());
    let (mut rules, mut minimum) = (None, None);
    for (n, line) in lines.iter().enumerate().take(top) {
        match key(line) {
            Some(("rules", "[" | "[]")) if rules.is_none() => rules = Some(n),
            Some(("rules", _)) => return None,
            Some(("minimum", value)) if minimum.is_none() => {
                minimum = Some((n, quoted(value)?.to_owned()));
            }
            Some(("minimum", _)) => return None,
            _ => {}
        }
    }
    let (open, (minimum, value)) = (rules?, minimum?);
    let mut items = Vec::new();
    // An empty array on one line holds each of its no rules on a line of its own.
    let mut close = (key(lines[open]).map(|(_, value)| value) == Some("[]")).then_some(open);
    for (n, line) in lines.iter().enumerate().take(top).skip(open + 1) {
        if close.is_some() {
            break;
        }
        if code(line).trim() == "]" {
            close = Some(n);
            break;
        }
        match rule_of(line).ok()? {
            Some(id) => items.push(Item::Rule(id, (*line).to_owned())),
            None => items.push(Item::Other((*line).to_owned())),
        }
    }
    let close = close?;
    Some(Parts {
        setup: setup_tables(&lines),
        lines,
        rules: open..=close,
        items,
        minimum,
        value,
    })
}

impl Parts<'_> {
    /// The rules of the array, in its order.
    fn ids(&self) -> Vec<&str> {
        self.items
            .iter()
            .filter_map(|item| match item {
                Item::Rule(id, _) => Some(id.as_str()),
                Item::Other(_) => None,
            })
            .collect()
    }

    /// The rule `id` with the lines of a comment alone right above it, or none where the array
    /// does not name it.
    fn with_comments(&self, id: &str) -> Option<Vec<String>> {
        let at = self
            .items
            .iter()
            .position(|item| matches!(item, Item::Rule(rule, _) if rule == id))?;
        let above = self.items[..at]
            .iter()
            .rev()
            .take_while(|item| matches!(item, Item::Other(line) if !line.trim().is_empty()))
            .count();
        Some(
            self.items[at - above..=at]
                .iter()
                .map(|item| match item {
                    Item::Rule(_, line) => with_comma(line),
                    Item::Other(line) => line.clone(),
                })
                .collect(),
        )
    }

    /// The lines after the last rule of the array.
    fn trailing(&self) -> Vec<String> {
        let last = self
            .items
            .iter()
            .rposition(|item| matches!(item, Item::Rule(..)))
            .map_or(0, |at| at + 1);
        self.items[last..]
            .iter()
            .map(|item| match item {
                Item::Other(line) | Item::Rule(_, line) => line.clone(),
            })
            .collect()
    }

    /// The text without the array, the line of `minimum`, and, where `setup` leaves them out, the
    /// setup tables.
    fn rest(&self, without_setup: bool) -> Vec<&str> {
        (0..self.lines.len())
            .filter(|n| !self.rules.contains(n) && *n != self.minimum)
            .filter(|n| !without_setup || !self.setup.iter().any(|(_, span)| span.contains(n)))
            .map(|n| self.lines[n])
            .collect()
    }

    /// The text of the setup table of that label.
    fn table(&self, label: &str) -> Option<String> {
        self.setup
            .iter()
            .find(|(name, _)| name == label)
            .map(|(_, span)| {
                // Compared from its comment lines on, without the blank lines above them.
                let lines = &self.lines[span.clone()];
                let blank = lines.iter().take_while(|l| l.trim().is_empty()).count();
                lines[blank..].join("\n")
            })
    }
}

/// The line of a rule with a comma after its string, so that a rule moved before another still
/// parts from it.
fn with_comma(line: &str) -> String {
    let code_end = code(line).trim_end().len();
    if line[..code_end].ends_with(',') {
        return line.to_owned();
    }
    format!("{},{}", &line[..code_end], &line[code_end..])
}

/// `nuc.toml` as the take-up leaves it, decided by its parts: its text, and the judgments of reason
/// `both` and `setup` on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    pub text: String,
    pub judgments: Vec<Finding>,
}

/// A judgment on `nuc.toml`.
fn judged(reason: &'static str, line: Option<usize>, message: String) -> Finding {
    Finding {
        rule: FILE.id,
        reason,
        file: super::checks::TOML.to_owned(),
        line,
        message,
    }
}

/// The lines of the merged `rules` array: the new release's rules but those the project turned
/// off, then the project's own, each with the comment lines above it, then the project's lines
/// after its last rule.
fn merged_rules(was: &Parts, now: &Parts, have: &Parts) -> Vec<String> {
    let (old_ids, new_ids, own_ids) = (was.ids(), now.ids(), have.ids());
    let mut block = Vec::new();
    for id in &new_ids {
        if old_ids.contains(id) && !own_ids.contains(id) {
            continue;
        }
        block.extend(
            have.with_comments(id)
                .or_else(|| now.with_comments(id))
                .unwrap_or_default(),
        );
    }
    for id in &own_ids {
        if !old_ids.contains(id) && !new_ids.contains(id) {
            block.extend(have.with_comments(id).unwrap_or_default());
        }
    }
    block.extend(have.trailing());
    block
}

/// The judgments `setup` on each setup table the new release adds or changes.
fn setup_judgments(was: &Parts, now: &Parts, (from, to): (&str, &str)) -> Vec<Finding> {
    now.setup
        .iter()
        .filter(|(label, _)| was.table(label) != now.table(label))
        .map(|(label, _)| {
            judged(
                SETUP,
                None,
                format!(
                    "{to} adds or changes the setup check '{label}', which nuc upgrade never \
                     writes in a project without {}; take it up by hand if the project wants it: \
                     git diff refs/template/{from} refs/template/{to} -- nuc.toml",
                    super::TEMPLATE_SETUP
                ),
            )
        })
        .collect()
}

/// The lines of `base` with its `rules` array's lines replaced by `block` and its minimum by
/// `minimum`, its setup tables left out where `leave_setup` says; and the line of `minimum`.
fn written(
    base: &Parts,
    block: &[String],
    minimum: &str,
    leave_setup: bool,
) -> (Vec<String>, usize) {
    let mut out: Vec<String> = Vec::new();
    let mut minimum_line = 0;
    let leave_out: BTreeSet<usize> = if leave_setup {
        base.setup
            .iter()
            .flat_map(|(_, span)| span.clone())
            .collect()
    } else {
        BTreeSet::new()
    };
    for (n, line) in base.lines.iter().enumerate() {
        if leave_out.contains(&n)
            || (base.rules.contains(&n) && n != *base.rules.start() && n != *base.rules.end())
        {
            continue;
        }
        if n == base.minimum {
            minimum_line = out.len() + 1;
            out.push(line.replacen(&format!("\"{}\"", base.value), &format!("\"{minimum}\""), 1));
            continue;
        }
        if n == *base.rules.start() && n == *base.rules.end() && !block.is_empty() {
            // An empty array on one line opens and closes around the merged rules.
            let at = line.find("[]").unwrap_or(line.len());
            out.push(format!("{}[", &line[..at]));
            out.extend(block.iter().cloned());
            out.push(format!("]{}", line.get(at + 2..).unwrap_or_default()));
            continue;
        }
        out.push((*line).to_owned());
        if n == *base.rules.start() && n != *base.rules.end() {
            out.extend(block.iter().cloned());
        }
    }
    (out, minimum_line)
}

/// The merge of the old release's `nuc.toml`, the new release's, and the project's, where
/// `set_up` says the project has no `TEMPLATE-SETUP.md`, the releases named for the messages; none
/// where one of the three is not in the form the merge reads, and the file is decided as every
/// other path (API-upgrade-drops-unchanged-template-tables).
pub fn merge(
    old: &str,
    new: &str,
    head: &str,
    set_up: bool,
    (from, to): (&str, &str),
) -> Option<Merged> {
    let (was, now, have) = (parts(old)?, parts(new)?, parts(head)?);
    let mut judgments = Vec::new();
    let block = merged_rules(&was, &now, &have);
    // The minimum, one value.
    let minimum = if have.value == was.value {
        now.value.clone()
    } else {
        have.value.clone()
    };
    let minimum_judged =
        have.value != was.value && now.value != was.value && have.value != now.value;
    // The rest, decided as every other path.
    let (old_rest, new_rest, own_rest) = (was.rest(set_up), now.rest(set_up), have.rest(set_up));
    let from_new = own_rest == old_rest;
    if !from_new && new_rest != old_rest && own_rest != new_rest {
        judgments.push(judged(
            BOTH,
            None,
            format!(
                "{to} changed the rest of it since {from}, beside its rules and its minimum, and \
                 so did the project; its rules and its minimum are merged, merge the rest by hand: \
                 git diff refs/template/{from} refs/template/{to} -- nuc.toml"
            ),
        ));
    }
    if set_up {
        judgments.extend(setup_judgments(&was, &now, (from, to)));
    }
    let base = if from_new { &now } else { &have };
    let (mut out, minimum_line) = written(base, &block, &minimum, set_up && from_new);
    if set_up && from_new && !have.setup.is_empty() {
        // The project's setup tables follow at the end, before the final newline.
        let ending = out.last().is_some_and(String::is_empty);
        if ending {
            out.pop();
        }
        for (_, span) in &have.setup {
            out.push(String::new());
            let lines = &have.lines[span.clone()];
            let blank = lines.iter().take_while(|l| l.trim().is_empty()).count();
            out.extend(lines[blank..].iter().map(|line| (*line).to_owned()));
        }
        if ending {
            out.push(String::new());
        }
    }
    if minimum_judged {
        judgments.insert(
            0,
            judged(
                BOTH,
                Some(minimum_line),
                format!(
                    "{to} changed minimum since {from} to \"{}\", and the project to \"{}\", \
                     which stays; choose by hand",
                    now.value, have.value
                ),
            ),
        );
    }
    Some(Merged {
        text: out.join("\n"),
        judgments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASES: (&str, &str) = ("v0.16.0", "v0.17.0");

    fn toml(minimum: &str, rules: &[&str], rest: &str) -> String {
        let rules: String = rules.iter().map(|r| format!("  \"{r}\",\n")).collect();
        format!("minimum = \"{minimum}\"\nrules = [\n{rules}]\n{rest}")
    }

    fn merged(old: &str, new: &str, head: &str) -> Merged {
        merge(old, new, head, true, RELEASES).expect("in the form")
    }

    #[test]
    fn the_rules_merge_three_ways_in_the_release_s_order_then_the_project_s_own() {
        let old = toml("0.16.0", &["a/x", "docs/check-lists", "b/off"], "");
        let new = toml("0.16.0", &["a/x", "b/off", "c/new"], "");
        let head = toml("0.16.0", &["own/z", "a/x"], "");
        let out = merged(&old, &new, &head);
        assert_eq!(out.text, toml("0.16.0", &["a/x", "c/new", "own/z"], ""));
        assert!(out.judgments.is_empty());
    }

    #[test]
    fn a_rule_keeps_the_comment_above_it_from_the_project_and_the_last_line_gets_a_comma() {
        let old = "minimum = \"1.0.0\"\nrules = [\n  \"a/x\",\n]\n";
        let new = "minimum = \"1.0.0\"\nrules = [\n  # new\n  \"a/x\",\n  \"c/y\" # z\n]\n";
        let head =
            "minimum = \"1.0.0\"\nrules = [\n  # mine\n  \"a/x\",\n  \"own/q\"\n  # end\n]\n";
        let out = merged(old, new, head);
        assert_eq!(
            out.text,
            "minimum = \"1.0.0\"\nrules = [\n  # mine\n  \"a/x\",\n  \"c/y\", # z\n  \"own/q\",\n  \
             # end\n]\n"
        );
    }

    #[test]
    fn the_minimum_is_one_value_judged_only_where_both_changed_it_apart() {
        let at = |m| toml(m, &["a/x"], "");
        assert_eq!(
            merged(&at("1.0.0"), &at("2.0.0"), &at("1.0.0")).text,
            at("2.0.0")
        );
        assert_eq!(
            merged(&at("1.0.0"), &at("1.0.0"), &at("3.0.0")).text,
            at("3.0.0")
        );
        assert_eq!(
            merged(&at("1.0.0"), &at("2.0.0"), &at("2.0.0")).text,
            at("2.0.0")
        );
        let out = merged(&at("1.0.0"), &at("2.0.0"), &at("3.0.0"));
        assert_eq!(out.text, at("3.0.0"));
        let [judgment] = out.judgments.as_slice() else {
            panic!("{:?}", out.judgments)
        };
        assert_eq!((judgment.reason, judgment.line), (BOTH, Some(1)));
    }

    #[test]
    fn the_rest_is_the_release_s_where_the_project_left_it_and_judged_where_both_changed_it() {
        let old = toml("1.0.0", &["a/x"], "\n[lanes]\nx = 1\n");
        let new = toml("1.0.0", &["a/x"], "\n[lanes]\nx = 2\n");
        let head = toml("1.0.0", &["a/x", "own/q"], "\n[lanes]\nx = 1\n");
        assert_eq!(
            merged(&old, &new, &head).text,
            toml("1.0.0", &["a/x", "own/q"], "\n[lanes]\nx = 2\n")
        );
        let head = toml("1.0.0", &["a/x"], "\n[lanes]\nx = 3\n");
        let out = merged(&old, &new, &head);
        assert_eq!(out.text, head);
        assert_eq!(out.judgments.len(), 1);
        assert_eq!(
            (out.judgments[0].reason, out.judgments[0].line),
            (BOTH, None)
        );
    }

    #[test]
    fn a_setup_table_is_left_out_of_a_project_set_up_and_listed_where_the_release_changes_it() {
        let table = |run: &str| {
            format!("\n# Setup.\n[[check]]\nlabel = \"Setup self-test\"\nrun = [\"{run}\"]\n")
        };
        let old = toml("1.0.0", &["a/x"], &table("old.sh"));
        let new = toml("1.0.0", &["a/x"], &format!("x = 1\n{}", table("new.sh")));
        let head = toml("1.0.0", &["a/x"], "");
        let out = merged(&old, &new, &head);
        assert_eq!(out.text, toml("1.0.0", &["a/x"], "x = 1\n"));
        assert_eq!(out.judgments.len(), 1);
        assert_eq!(out.judgments[0].reason, SETUP);
        let kept = merge(&old, &new, &head, false, RELEASES).expect("in the form");
        assert!(kept.judgments.iter().any(|j| j.reason == BOTH), "{kept:?}");
    }

    #[test]
    fn the_release_s_text_keeps_the_project_s_setup_tables_at_its_end() {
        let table = "\n[[check]]\nlabel = \"Setup mine\"\nrun = [\"m.sh\"]\n";
        let old = toml("1.0.0", &["a/x"], "x = 1\n");
        let new = toml("1.0.0", &["a/x"], "x = 2\n");
        let head = toml("1.0.0", &["a/x"], &format!("x = 1\n{table}"));
        let out = merged(&old, &new, &head);
        assert_eq!(
            out.text,
            toml("1.0.0", &["a/x"], &format!("x = 2\n{table}"))
        );
        assert!(out.judgments.is_empty(), "{:?}", out.judgments);
    }

    #[test]
    fn an_empty_array_on_one_line_is_in_the_form_and_opens_around_the_merged_rules() {
        let empty = "minimum = \"1.0.0\"\nrules = []\n";
        let old = toml("1.0.0", &["a/x"], "");
        let new = toml("1.0.0", &["a/x", "c/y"], "");
        assert_eq!(merged(&old, &new, empty).text, toml("1.0.0", &["c/y"], ""));
        assert_eq!(merged(empty, &new, empty).text, new);
        assert_eq!(merged(&old, empty, &old).text, empty);
    }

    #[test]
    fn a_file_out_of_the_form_is_not_merged() {
        let good = toml("1.0.0", &["a/x"], "");
        for bad in [
            "minimum = \"1.0.0\"\nrules = [\"a/x\"]\n",
            "rules = [\n  \"a/x\",\n]\n",
            "minimum = \"1.0.0\"\nrules = [\n  \"a/x\", \"b/y\",\n]\n",
        ] {
            assert!(merge(&good, &good, bad, true, RELEASES).is_none(), "{bad}");
        }
    }
}
