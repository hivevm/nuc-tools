//! The catalogue of the template's blobs (API-gate-blobs-of-latest-known §3, §4): the blob of
//! each script `nuc gate` runs in-process, and of each library such a script sources or runs by
//! bash, at v0.14.2 and at each later template release the list names, and the blob of the host
//! loop's library. `nuc gate` and the rule-load sensor of `nuc sense` hold a tree's scripts to it
//! (API-sensors-at-latest-known-release); the newest release it names is the one every command
//! places a tree at that names none it can place.

use std::collections::BTreeMap;

use crate::config::Version;

/// The library whose `host_scripts` the runner's host loop runs.
pub const HOST_LIBRARY: &str = "scripts/lib/host.sh";

/// The blob of each script `nuc gate` runs in-process, and of each library under `scripts/lib/`
/// such a script sources, at v0.14.2 and at each later template release the list names
/// (API-gate-blobs-of-latest-known §4):
/// `<release> <blob> <file> [<library>...]` a line, each named
/// as in the template's `scripts/`; after the file, the libraries the template's file of that
/// release sources, and the scripts it runs by bash, which count as its libraries
/// (API-gate-blobs-of-latest-known §4). The blob of `lib/host.sh` stands in [`HOST_BLOBS`]
/// alone. `scripts/check-parity.sh` holds each to the template's tag.
pub const BLOBS: &str = include_str!("gate.blobs");

/// The catalogue `nuc` carries, of the lists [`BLOBS`] and [`HOST_BLOBS`] one after the other,
/// read by one parser, so that the blob of `lib/host.sh` a script sources is the host loop's.
pub const TEMPLATE: Catalogue<'static> = Catalogue::new(concat!(
    include_str!("gate.blobs"),
    include_str!("gate.host.blobs")
));

/// A line of the blob list: its release, its blob, its file, and the libraries that file sources,
/// each by its path from the root.
pub type BlobLine<'a> = (Version, &'a str, String, Vec<String>);

/// The blob of the bytes of each file a plan compares, by its path, as the shell hashed it, or why
/// it has none: no file, or one git cannot hash without running a command.
pub type Blobs = BTreeMap<String, Result<String, String>>;

/// A catalogue of the template's blobs, read from a blob list in the form of [`BLOBS`]: the one
/// `nuc` carries, [`TEMPLATE`], or one a test builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Catalogue<'a> {
    list: &'a str,
}

impl<'a> Catalogue<'a> {
    /// The catalogue of the blob list `list`.
    pub const fn new(list: &'a str) -> Self {
        Self { list }
    }

    /// The lines of the blob list, comments and blank lines left out. A line that does not read so
    /// is none of them, which the test of the list refuses.
    pub fn lines(&self) -> impl Iterator<Item = BlobLine<'a>> + use<'a> {
        self.list
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| {
                let mut fields = line.split(' ');
                let release = Version::parse(fields.next()?.strip_prefix('v')?)?;
                let blob = fields.next()?;
                let file = fields.next()?;
                let sources = fields.map(|library| format!("scripts/{library}")).collect();
                Some((release, blob, format!("scripts/{file}"), sources))
            })
    }

    /// The blob of `file`, a script or a library, at `release`, none where the list names none: a
    /// release it does not know, or one whose `scripts/` lacks the file.
    pub fn blob(&self, release: Version, file: &str) -> Option<&'a str> {
        self.lines()
            .find(|(at, _, named, _)| *at == release && named == file)
            .map(|(_, blob, _, _)| blob)
    }

    /// The release a tree of `release` is compared at: the latest one the list names at or before
    /// it, so the newest for a release newer than any it names; none before the first
    /// (API-gate-blobs-of-latest-known §4).
    pub fn compared(&self, release: Version) -> Option<Version> {
        self.lines()
            .map(|(at, _, _, _)| at)
            .filter(|at| *at <= release)
            .max()
    }

    /// The files of `script` a tree of `release` is compared with, at the release
    /// [`Catalogue::compared`] names, each with its blob: the script, then each library it
    /// sources, directly or through another library, once. None where the list names no blob of
    /// one of them at that release. A script another runs by bash counts as its library, so the
    /// files of the rule-load sensor take in the binding ADRs sensor's
    /// (API-sensors-at-latest-known-release).
    pub fn files(&self, release: Version, script: &str) -> Option<Vec<(String, &'a str)>> {
        let compared = self.compared(release)?;
        let mut files = vec![script.to_owned()];
        let mut found = Vec::new();
        while let Some(file) = files.get(found.len()).cloned() {
            let (_, blob, _, sources) = self
                .lines()
                .find(|(at, _, named, _)| *at == compared && *named == file)?;
            found.push((file, blob));
            for library in sources {
                if !files.contains(&library) {
                    files.push(library);
                }
            }
        }
        Some(found)
    }

    /// Whether the `script` of a tree of `release`, and each library the template's script of the
    /// release [`Catalogue::compared`] names sources or runs by bash, is the template's of that
    /// release by its blob in the list, of `blobs`; why it is not.
    pub fn the_template_s(
        &self,
        release: Version,
        script: &str,
        blobs: &Blobs,
    ) -> Result<(), String> {
        let (Some(compared), Some(files)) = (self.compared(release), self.files(release, script))
        else {
            return Err(format!(
                "nuc carries no blob of {script} to compare a tree of template release v{release} \
                 with"
            ));
        };
        // A newer tree's script may be the template's of a release `nuc` does not know.
        let newer = if compared == release {
            String::new()
        } else {
            format!(", the one nuc compares a tree of v{release} at")
        };
        for (file, template) in files {
            let hashed = blobs.get(&file).map_or(Err("it was not hashed"), |blob| {
                blob.as_ref().map_err(String::as_str)
            });
            let (named, kind) = if file == script {
                (file, "script")
            } else {
                (
                    format!("{file}, which {script} sources or runs,"),
                    "library",
                )
            };
            match hashed {
                Ok(blob) if blob == template => {}
                Ok(_) => {
                    return Err(format!(
                        "{named} is not the template's {kind} of release v{compared}{newer}, by its blob"
                    ));
                }
                Err(why) => return Err(format!("{named} has no blob to compare: {why}")),
            }
        }
        Ok(())
    }
}

/// The newest template release `nuc` knows, the newest of the blob list: `placement::newest`, where
/// every command places a tree that names `unreleased`, or no release it can place.
pub fn newest() -> Version {
    TEMPLATE
        .lines()
        .map(|(release, _, _, _)| release)
        .max()
        .expect("the blob list names a release")
}

/// The blob of `scripts/lib/host.sh` of each template release whose runner has the host loop
/// (API-gate-blobs-of-latest-known §3): `<release> <blob> lib/host.sh` a line, in the form of
/// [`BLOBS`]. It is a list of its own beside `gate.blobs`, whose releases are those `nuc gate` runs
/// a script in-process at, and the one place its blob stands: [`TEMPLATE`] reads it after
/// `gate.blobs` for the scripts that source it. `scripts/check-parity.sh` holds each line to the
/// template's tag.
pub const HOST_BLOBS: &str = include_str!("gate.host.blobs");

/// The blobs of the host loop's library, each with its release: the lines of [`HOST_BLOBS`], read
/// as [`Catalogue::lines`] reads every list, that name the library and nothing it sources.
pub fn host_blobs() -> impl Iterator<Item = (Version, &'static str)> {
    Catalogue::new(HOST_BLOBS)
        .lines()
        .filter(|(_, _, file, sources)| file == HOST_LIBRARY && sources.is_empty())
        .map(|(release, blob, _, _)| (release, blob))
}
