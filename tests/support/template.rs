//! The copy of template release v0.19.0: the whole tree of its tag, as one file under
//! `tests/support/v0-19-0/`, and the code that writes it into a fixture
//! (TEST-copies-keep-foreign-identifiers §5). The copy keeps the template's identifiers as the tag
//! holds them, and `tests/fixtures.rs` holds it to the tag's tree.
//!
//! The file holds each entry of the tag, in the order `git ls-tree -r` lists them, as a line
//! `== <mode> <length> <path>`, then the entry's bytes, `<length>` of them, then a line break. A
//! symbolic link's bytes are its target. Each marker of a test's citation in the template's text
//! stands as [`MARKER`], so that `traceability/citations` of this repository does not read the
//! template's examples as citations of this record; [`entries`] restores it.

use super::Fixture;

/// The copy, as `tests/support/v0-19-0/template.tree` holds it.
const COPY: &str = include_str!("v0-19-0/template.tree");

/// The tree of the tag v0.19.0 of the template, commit fcd40ccf, whose entries the copy holds.
pub const V0_19_0_TREE: &str = "0c083ed211e768c14d8f7f0125752a99362a6f44";

/// What the copy holds in place of the marker of a test's citation, which [`entries`] restores.
pub const MARKER: (&str, &str) = ("@verifies-marker@", "Verifies:");

/// An entry of the copy: its mode as git writes it, its path, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub mode: String,
    pub path: String,
    pub text: String,
}

/// The entries of the copy of v0.19.0, each marker restored, in the order of the tag.
pub fn entries() -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut rest = COPY;
    while !rest.is_empty() {
        let (header, after) = rest.split_once('\n').expect("an entry has its header line");
        let mut fields = header
            .strip_prefix("== ")
            .unwrap_or_else(|| panic!("a header line starts with '== ': {header}"))
            .splitn(3, ' ');
        let mode = fields.next().expect("a mode").to_owned();
        let length: usize = fields
            .next()
            .and_then(|n| n.parse().ok())
            .expect("a length");
        let path = fields.next().expect("a path").to_owned();
        let text = after[..length].replace(MARKER.0, MARKER.1);
        rest = after[length..]
            .strip_prefix('\n')
            .expect("an entry ends in a line break");
        entries.push(Entry { mode, path, text });
    }
    entries
}

/// The text of `path` in the copy of v0.19.0.
pub fn file(path: &str) -> String {
    entries()
        .into_iter()
        .find(|entry| entry.path == path)
        .unwrap_or_else(|| panic!("v0.19.0 holds no {path}"))
        .text
}

/// Writes each entry of `entries` into the fixture: a file, an executable one where its mode is
/// 100755 and the platform has the bit, and a symbolic link where its mode is 120000 and the
/// platform makes one; elsewhere the link is a file of its target, as git checks it out without
/// links.
pub fn write(fixture: &Fixture, entries: &[Entry]) {
    for entry in entries {
        let path = fixture.root().join(&entry.path);
        std::fs::create_dir_all(path.parent().expect("a file has a parent")).expect("directories");
        match entry.mode.as_str() {
            #[cfg(unix)]
            "120000" => {
                let _ = std::fs::remove_file(&path);
                std::os::unix::fs::symlink(&entry.text, &path).expect("the link is made");
            }
            #[cfg(unix)]
            "100755" => super::write_script(&path, &entry.text),
            _ => {
                fixture.write(&entry.path, &entry.text);
            }
        }
    }
}

/// A fixture of template release v0.19.0: the tree of its tag on `main`, committed as one commit,
/// as `Use this template` makes it.
pub fn v0_19_0(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    write(&fixture, &entries());
    fixture.commit("Initial commit");
    fixture
}
