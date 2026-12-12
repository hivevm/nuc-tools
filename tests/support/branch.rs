//! The fixtures of `nuc branch`: a checkout with a local bare remote, as the drop script's
//! self-test builds it, reached by a local path, so that no case reaches a network.

use std::path::PathBuf;
use std::process::Command;

use super::{Fixture, cleared, git_in};

/// A `nuc.toml` that turns on no rule.
pub const NO_RULES: &str = "minimum = \"0.0.0\"\nrules = []\n";

/// A README that carries a release whose drop script `nuc branch drop` acts as.
pub const RELEASE: &str = "# Fixture\n\n- **Template release:** v0.12.0\n";

/// A checkout and its remote, each removed when dropped: `main` pushed to the bare `origin`,
/// `feat/work` pushed with one commit, and `origin`'s `main` merging it by a merge commit, made in
/// a second clone, `other`, as a pull request does. The checkout stays on `feat/work`, its local
/// `main` behind `origin`'s.
pub struct Merged {
    pub checkout: Fixture,
    pub remote: Fixture,
}

impl Merged {
    pub fn new(name: &str, readme: &str) -> Self {
        let checkout = Fixture::project(name, NO_RULES, readme);
        let remote = Fixture::new(&format!("{name}-remote"));
        let origin = remote.root().join("origin.git");
        let origin_path = origin.to_str().expect("a UTF-8 path");
        git_in(
            remote.root(),
            &["init", "-q", "--bare", "-b", "main", origin_path],
        );
        checkout.git(&["remote", "add", "origin", origin_path]);
        git_in(checkout.root(), &["push", "-q", "origin", "main"]);
        checkout.git(&["switch", "-q", "-c", "feat/work"]);
        checkout.write("work.md", "work\n").commit("work");
        git_in(
            checkout.root(),
            &["push", "-q", "-u", "origin", "feat/work"],
        );
        git_in(remote.root(), &["clone", "-q", origin_path, "other"]);
        let merged = Self { checkout, remote };
        merged.other(&[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "Merge pull request",
            "origin/feat/work",
        ]);
        merged.other(&["push", "-q", "origin", "main"]);
        merged
    }

    /// The second clone, which merges as a pull request does.
    pub fn other_dir(&self) -> PathBuf {
        self.remote.root().join("other")
    }

    /// git in the second clone, which must succeed.
    pub fn other(&self, args: &[&str]) {
        git_in(&self.other_dir(), args);
    }

    /// The object a ref of the checkout names, none where it names none.
    pub fn rev(&self, rev: &str) -> Option<String> {
        let output = cleared(&mut Command::new("git"))
            .arg("-C")
            .arg(self.checkout.root())
            .args(["rev-parse", "-q", "--verify", rev])
            .output()
            .expect("git runs")
            .stdout;
        let rev = String::from_utf8(output).expect("UTF-8");
        Some(rev.trim().to_owned()).filter(|rev| !rev.is_empty())
    }

    /// The branch `HEAD` names.
    pub fn head(&self) -> String {
        let output = self
            .checkout
            .git(&["symbolic-ref", "--short", "HEAD"])
            .stdout;
        String::from_utf8(output).expect("UTF-8").trim().to_owned()
    }
}
