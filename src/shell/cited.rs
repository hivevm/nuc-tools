//! What `docs/cited-commits` reads, and the paths git tracks for `docs/adr-applies-paths`: the
//! shell asks git, and the rules take the answers as values (ARCH-core-folds-index-rows,
//! API-cited-template-commits-pass §4).

use std::collections::{BTreeMap, BTreeSet};

use super::git;
use super::tree::Tree;
use crate::rules::docs_cited_commits::{self, Cited};

/// Every path git tracks, as bytes.
pub(super) fn read_tracked(tree: &Tree) -> Result<BTreeSet<Vec<u8>>, String> {
    Ok(tree.tracked()?.into_iter().collect())
}

/// The documents `docs/cited-commits` reads, as the working tree holds them, and what git answers
/// for their words: the object each names, once for all words; whether `HEAD` reaches each commit,
/// once per commit; whether a ref under `refs/template/` reaches each commit `HEAD` does not, once
/// per such commit; and, where one is reached by neither or a word names no object, whether the
/// repository is shallow. A path
/// that is no UTF-8 is not decided where its file holds a word, since no finding could name it.
pub(super) fn read_cited(tree: &Tree) -> Result<Cited, String> {
    let mut cited = Cited::default();
    for raw in tree.tracked()? {
        let shown = String::from_utf8_lossy(&raw).into_owned();
        if !docs_cited_commits::reads(&shown) {
            continue;
        }
        let full = tree.root.join(&shown);
        if !tree.is_file(&full) {
            continue;
        }
        let Some(bytes) = tree.read_bytes(&full)? else {
            continue;
        };
        if std::str::from_utf8(&raw).is_err() {
            if docs_cited_commits::words(&bytes).is_empty() {
                continue;
            }
            return Err(format!(
                "{shown}: a path that is no UTF-8 holds a word the rule {} reads, which a finding \
                 could not name — not decided",
                docs_cited_commits::RULE_ID
            ));
        }
        cited.files.insert(shown, bytes);
    }
    let asked: Vec<String> = docs_cited_commits::asked(&cited.files)
        .into_iter()
        .collect();
    if asked.is_empty() {
        return Ok(cited);
    }
    (cited.commits, cited.missing) = objects(tree, &asked)?;
    for commit in cited.commits.values().collect::<BTreeSet<_>>() {
        let reached = ancestor(tree, commit)?;
        if !reached && template_reaches(tree, commit)? {
            cited.template.insert(commit.clone());
        }
        cited.reached.insert(commit.clone(), reached);
    }
    let unreached =
        |(commit, reached): (&String, &bool)| !reached && !cited.template.contains(commit);
    if !cited.missing.is_empty() || cited.reached.iter().any(unreached) {
        cited.shallow = shallow(tree)?;
    }
    Ok(cited)
}

/// The commit each word names, as `git cat-file --batch-check` answers for all of them at once:
/// a word that names more than one object, or one that is no commit, is left out. The words that
/// name no object come second.
fn objects(
    tree: &Tree,
    words: &[String],
) -> Result<(BTreeMap<String, String>, BTreeSet<String>), String> {
    let args = ["cat-file", "--batch-check=%(objectname) %(objecttype)"];
    let input: String = words.iter().map(|word| format!("{word}\n")).collect();
    let out = git::run_bytes_with_input(&tree.root, &args, input.as_bytes())?;
    let out = String::from_utf8_lossy(&out);
    let answers: Vec<&str> = out.lines().collect();
    if answers.len() != words.len() {
        return Err(format!(
            "git cat-file --batch-check answered {} line(s) for {} word(s) — not decided",
            answers.len(),
            words.len()
        ));
    }
    let mut commits = BTreeMap::new();
    let mut missing = BTreeSet::new();
    for (word, answer) in words.iter().zip(answers) {
        match answer.split_once(' ') {
            Some((id, "commit")) => {
                commits.insert(word.clone(), id.to_owned());
            }
            Some((_, "missing")) => {
                missing.insert(word.clone());
            }
            Some((_, "blob" | "tree" | "tag" | "ambiguous")) => {}
            _ => {
                return Err(format!(
                    "git cat-file --batch-check answered '{answer}' for '{word}' — not decided"
                ));
            }
        }
    }
    Ok((commits, missing))
}

/// Whether the commit is an ancestor of `HEAD`, as `git merge-base --is-ancestor` answers: yes
/// or no, else not decided.
fn ancestor(tree: &Tree, commit: &str) -> Result<bool, String> {
    let args = ["merge-base", "--is-ancestor", commit, "HEAD"];
    match git::status_and_output(&tree.root, &args)?.0 {
        0 => Ok(true),
        1 => Ok(false),
        code => Err(format!(
            "git {} exited {code}, neither yes nor no — not decided",
            args.join(" ")
        )),
    }
}

/// Whether a ref under `refs/template/` reaches the commit, as `git for-each-ref --contains`
/// answers: a ref it names means yes (API-cited-template-commits-pass §4).
fn template_reaches(tree: &Tree, commit: &str) -> Result<bool, String> {
    let contains = format!("--contains={commit}");
    let args = [
        "for-each-ref",
        "--count=1",
        "--format=%(refname)",
        &contains,
        "refs/template/",
    ];
    Ok(!git::run(&tree.root, &args)?.trim().is_empty())
}

/// Whether the repository is shallow, as `git rev-parse --is-shallow-repository` answers.
fn shallow(tree: &Tree) -> Result<bool, String> {
    let args = ["rev-parse", "--is-shallow-repository"];
    match git::run(&tree.root, &args)?.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(format!(
            "git {} answered '{other}', neither true nor false — not decided",
            args.join(" ")
        )),
    }
}
