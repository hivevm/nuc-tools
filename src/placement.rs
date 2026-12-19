//! The template release a command places a tree at, from the Template release line of its README
//! as `rules::docs_template_release::carried` reads it, or why it places the tree nowhere
//! (API-releases-decided-new-hooks-off). `nuc check`, `nuc sense`, `nuc hook`, `nuc branch`, and
//! `nuc gate` each ask it and decide no release of their own. It reads no file: the shell reads the
//! README and hands its text over.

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
    /// and refuses it.
    Unreadable,
}

/// The newest release `nuc` knows, the newest of the blob lists `catalogue::TEMPLATE` reads, as
/// `catalogue::newest` finds it: where a command places a tree of `unreleased`, and one whose
/// README names no release it can place.
pub fn newest() -> Version {
    crate::catalogue::newest()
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
    /// otherwise.
    pub fn release(self) -> Version {
        match self {
            Checked::At(release) => release,
            Checked::Unreleased | Checked::OnEveryRelease => newest(),
        }
    }
}

/// Where `nuc check` places a tree, `reported` where `docs/template-release` is among the rules
/// it runs, or why nowhere, whatever rules are turned on: no README, a release before
/// [`EARLIEST`] (API-releases-decided-new-hooks-off §5), a tag it cannot place, and a line that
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

/// The release a hook decides a tree as (API-releases-decided-new-hooks-off §11), and the one
/// whose runner words what `nuc gate` prints: the one the README names, [`EARLIEST`] for one
/// before it, and the newest for any other form.
pub fn decided_as(placed: &Placed) -> Version {
    match placed {
        Placed::At(release) => *release,
        Placed::Before(_) => EARLIEST,
        Placed::Unreleased
        | Placed::NoLine
        | Placed::Unplaceable(_)
        | Placed::NoReadme
        | Placed::Unreadable => newest(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = "- **Template release:** ";

    /// Where `nuc check` places a form without and with `docs/template-release`, `nuc sense` and
    /// `nuc branch` from the earliest release, and a hook.
    type Placements = (
        Option<Checked>,
        Option<Checked>,
        Result<Version, Version>,
        Version,
    );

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
            of(Some(&naming("v0.10.0"))),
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
                Placed::Before(Version(0, 10, 0)),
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
    /// branch` at the release named or the newest, refused before the first; a hook at the
    /// release named, lifted to the earliest, or the newest.
    /// Verifies: API-releases-decided-new-hooks-off
    #[test]
    fn each_command_places_each_form() {
        let past = Version(newest().0 + 1, 0, 0);
        let want: [Placements; 9] = [
            (
                Some(Checked::At(EARLIEST)),
                Some(Checked::At(EARLIEST)),
                Ok(EARLIEST),
                EARLIEST,
            ),
            (
                Some(Checked::At(past)),
                Some(Checked::At(past)),
                Ok(past),
                past,
            ),
            (None, None, Err(Version(0, 10, 0)), EARLIEST),
            (
                Some(Checked::Unreleased),
                Some(Checked::Unreleased),
                Ok(newest()),
                newest(),
            ),
            (None, Some(Checked::OnEveryRelease), Ok(newest()), newest()),
            (None, Some(Checked::OnEveryRelease), Ok(newest()), newest()),
            (None, None, Ok(newest()), newest()),
            (None, None, Ok(newest()), newest()),
            (
                Some(Checked::At(newest())),
                Some(Checked::At(newest())),
                Ok(newest()),
                newest(),
            ),
        ];
        for (placed, (alone, reported, acted, decided)) in forms().iter().zip(want) {
            assert_eq!(checked_as(placed, false).ok(), alone, "{placed:?}");
            assert_eq!(checked_as(placed, true).ok(), reported, "{placed:?}");
            assert_eq!(acted_as(placed, EARLIEST), acted, "{placed:?}");
            assert_eq!(decided_as(placed), decided, "{placed:?}");
        }
        // A sensor or a subcommand refuses a release before its own first.
        assert_eq!(acted_as(&Placed::At(EARLIEST), newest()), Err(EARLIEST));
        assert_eq!(acted_as(&Placed::Unreleased, past), Ok(newest()));
        // Where neither places the tree, the shell's refusal names why.
        for (placed, why) in [
            (Placed::NoLine, "no Template release line names"),
            (Placed::NoReadme, "not found"),
            (
                Placed::Before(Version(0, 10, 0)),
                "v0.10.0 is before v0.11.0",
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
