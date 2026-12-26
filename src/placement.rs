//! The template release a command places a tree at, from the Template release line of its README
//! as `rules::docs_template_release::carried` reads it, or why it places the tree nowhere
//! (API-releases-from-v0-15-0). `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, and `nuc hook`
//! without a runner each ask it and decide no release of their own. It reads no file: the shell
//! reads the README and hands its text over.

use crate::config::Version;
use crate::rules::{Carried, EARLIEST, docs_template_release};

/// The form of a README, as its Template release line places the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placed {
    /// A release the README names, from [`EARLIEST`] on, one newer than any `nuc` knows among
    /// them.
    At(Version),
    /// A release the README names before [`EARLIEST`].
    Before(Version),
    /// A README whose line names `unreleased`.
    Unreleased,
    /// A README whose line names no release, or that has no line.
    NoLine,
    /// A README whose line names a tag past the range of a version, this tag.
    Unplaceable(String),
    /// No README.
    NoReadme,
    /// A README that cannot be read. Each command refuses it as it reads it; only `nuc gate`
    /// places it, at the newest release, so that the command it runs in-process reads it again
    /// and refuses it. It does so where a runner lies in the tree; without one,
    /// `gate::lists::source` does not decide the tree.
    Unreadable,
}

/// The template releases `nuc` knows, the earliest first: the floor, v0.14.2
/// (API-releases-from-v0-15-0 §1), and each later one whose blobs or list of checks `nuc` carries.
/// Every other list of releases, in the source and in the data of the tests and the parity
/// harness, is derived from it or held to it by a test.
pub const KNOWN: &[Version] = &[
    Version(0, 14, 2),
    Version(0, 14, 4),
    Version(0, 14, 5),
    Version(0, 15, 0),
];

/// The newest release `nuc` knows, the last of [`KNOWN`]: where a command places a tree of
/// `unreleased`, and one whose README names no release it can place.
pub fn newest() -> Version {
    *KNOWN.last().expect("nuc knows a release")
}

/// The release a tree of `release` is compared at among `known`: the latest at or before it, so
/// the newest for a release newer than any of them; none before the first. `nuc check`, the
/// catalogue of `nuc gate` and the rule-load sensor, and the lists of the hooks each compare by it
/// (API-releases-from-v0-15-0 §3, §7).
pub fn compared(known: impl IntoIterator<Item = Version>, release: Version) -> Option<Version> {
    known.into_iter().filter(|at| *at <= release).max()
}

/// The form of a README, by its text; none where there is no README.
pub fn of(readme: Option<&str>) -> Placed {
    let Some(readme) = readme else {
        return Placed::NoReadme;
    };
    match docs_template_release::carried(readme) {
        Some(Carried::Release(release)) if release < EARLIEST => Placed::Before(release),
        Some(Carried::Release(release)) => Placed::At(release),
        Some(Carried::Unreleased) => Placed::Unreleased,
        None => {
            docs_template_release::unplaceable(readme).map_or(Placed::NoLine, Placed::Unplaceable)
        }
    }
}

/// Where `nuc check` places a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checked {
    /// At this release.
    At(Version),
    /// At none the README names: `unreleased`, which the rules check as the newest release.
    Unreleased,
    /// At none: a README that names no release, where `docs/template-release` reports its line,
    /// and a rule that reads the release reports only what it reports on every release.
    OnEveryRelease,
}

impl Checked {
    /// The release whose scripts the placement compares against: the one it is at, the newest
    /// otherwise. The catalogue compares it with the releases it carries.
    pub fn release(self) -> Version {
        match self {
            Checked::At(release) => release,
            Checked::Unreleased | Checked::OnEveryRelease => newest(),
        }
    }
}

/// Where `nuc check` places a tree, `reported` where `docs/template-release` is among the rules
/// it runs, or why nowhere, whatever rules are turned on: no README, a release before
/// [`EARLIEST`] (API-releases-from-v0-15-0 §1), a tag it cannot place, and a line that
/// names no release unless the rule `reported` fails the run on it (§9). A README that cannot be
/// read is at the newest release, as `nuc gate` places it.
pub fn checked_as(placed: &Placed, reported: bool) -> Result<Checked, String> {
    match placed {
        Placed::At(release) => Ok(Checked::At(*release)),
        Placed::Unreleased => Ok(Checked::Unreleased),
        Placed::Unreadable => Ok(Checked::At(newest())),
        Placed::NoLine if reported => Ok(Checked::OnEveryRelease),
        Placed::NoLine => Err(
            "README.md: no Template release line names the release the tree carries — not decided"
                .to_owned(),
        ),
        Placed::NoReadme => Err(
            "README.md: not found — the tree names no template release — not decided".to_owned(),
        ),
        Placed::Before(release) => Err(format!(
            "README.md: template release v{release} is before v{EARLIEST}, the earliest whose \
             checks this nuc ports — not decided"
        )),
        Placed::Unplaceable(tag) => Err(format!(
            "README.md: the Template release line names {tag}, which nuc cannot place — not decided"
        )),
    }
}

/// The release a sensor of `nuc sense` reports as, and a subcommand of `nuc branch` acts as: the
/// one the README names, and the newest for any other form. The error is the release the README
/// names where it is before `since`, the first release of the sensor or of the subcommand.
pub fn acted_as(placed: &Placed, since: Version) -> Result<Version, Version> {
    match placed {
        Placed::At(release) | Placed::Before(release) if *release < since => Err(*release),
        Placed::At(release) | Placed::Before(release) => Ok(*release),
        Placed::Unreleased
        | Placed::NoLine
        | Placed::Unplaceable(_)
        | Placed::NoReadme
        | Placed::Unreadable => Ok(newest()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = "- **Template release:** ";

    /// Where `nuc check` places a form without and with `docs/template-release`, `nuc sense` and
    /// `nuc branch` from the earliest release.
    type Placements = (Option<Checked>, Option<Checked>, Result<Version, Version>);

    /// A README whose release line names `value`.
    fn naming(value: &str) -> String {
        format!("# Project\n\n{LINE}{value}\n")
    }

    /// Each form of the README the commands place, as `of` reads it.
    fn forms() -> Vec<Placed> {
        let past = Version(newest().0 + 1, 0, 0);
        vec![
            of(Some(&naming(&format!("v{EARLIEST}")))),
            of(Some(&naming(&format!("v{past}")))),
            of(Some(&naming("v0.14.1"))),
            of(Some(&naming("unreleased"))),
            of(Some(&naming("none"))),
            of(Some("# Project\n")),
            of(Some(&naming("v99999999999999999999.0.0"))),
            of(None),
            Placed::Unreadable,
        ]
    }

    #[test]
    fn a_readme_reads_as_its_form() {
        let past = Version(newest().0 + 1, 0, 0);
        assert_eq!(
            forms(),
            [
                Placed::At(EARLIEST),
                Placed::At(past),
                Placed::Before(Version(0, 14, 1)),
                Placed::Unreleased,
                Placed::NoLine,
                Placed::NoLine,
                Placed::Unplaceable("v99999999999999999999.0.0".to_owned()),
                Placed::NoReadme,
                Placed::Unreadable,
            ]
        );
    }

    /// Each command places each form as it did before the commands asked this module: `nuc
    /// check` at a release, at `unreleased`, on every release, or nowhere; `nuc sense` and `nuc
    /// branch` at the release named or the newest, refused before the first. A hook places no
    /// tree.
    /// Verifies: API-releases-from-v0-15-0
    #[test]
    fn each_command_places_each_form() {
        let past = Version(newest().0 + 1, 0, 0);
        let want: [Placements; 9] = [
            (
                Some(Checked::At(EARLIEST)),
                Some(Checked::At(EARLIEST)),
                Ok(EARLIEST),
            ),
            (Some(Checked::At(past)), Some(Checked::At(past)), Ok(past)),
            (None, None, Err(Version(0, 14, 1))),
            (
                Some(Checked::Unreleased),
                Some(Checked::Unreleased),
                Ok(newest()),
            ),
            (None, Some(Checked::OnEveryRelease), Ok(newest())),
            (None, Some(Checked::OnEveryRelease), Ok(newest())),
            (None, None, Ok(newest())),
            (None, None, Ok(newest())),
            (
                Some(Checked::At(newest())),
                Some(Checked::At(newest())),
                Ok(newest()),
            ),
        ];
        for (placed, (alone, reported, acted)) in forms().iter().zip(want) {
            assert_eq!(checked_as(placed, false).ok(), alone, "{placed:?}");
            assert_eq!(checked_as(placed, true).ok(), reported, "{placed:?}");
            assert_eq!(acted_as(placed, EARLIEST), acted, "{placed:?}");
        }
        // A sensor or a subcommand refuses a release before its own first.
        assert_eq!(acted_as(&Placed::At(EARLIEST), past), Err(EARLIEST));
        assert_eq!(acted_as(&Placed::Unreleased, past), Ok(newest()));
        // Where neither places the tree, the shell's refusal names why.
        for (placed, why) in [
            (Placed::NoLine, "no Template release line names"),
            (Placed::NoReadme, "not found"),
            (
                Placed::Before(Version(0, 14, 1)),
                "v0.14.1 is before v0.14.2",
            ),
            (Placed::Unplaceable("v9x".to_owned()), "names v9x, which"),
        ] {
            let refusal = checked_as(&placed, false).expect_err("nowhere");
            assert!(refusal.contains(why), "{refusal}");
            assert!(refusal.ends_with(" — not decided"), "{refusal}");
        }
    }

    #[test]
    fn a_placement_compares_at_its_release_or_the_newest() {
        assert_eq!(Checked::At(EARLIEST).release(), EARLIEST);
        assert_eq!(Checked::Unreleased.release(), newest());
        assert_eq!(Checked::OnEveryRelease.release(), newest());
    }
}
