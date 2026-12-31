//! git, spawned with a cleared environment into which an allowlist is passed, the repository
//! named by `-C`, and the keys that would run a command neutralized by `-c`
//! (SEC-git-transport-on-users-route); every diff through [`diff`], with the flags that keep the
//! repository's diff drivers from running (SEC-repository-commands-neutralized-in-submodules).

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// The variables passed from the parent, where it has them.
#[cfg(not(windows))]
const PASSED: &[&str] = &["PATH", "HOME"];
#[cfg(windows)]
const PASSED: &[&str] = &["PATH", "HOME", "SystemRoot"];

/// The variables `nuc` sets itself.
const SET: &[(&str, &str)] = &[
    ("LC_ALL", "C"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_OPTIONAL_LOCKS", "0"),
];

/// The configuration keys that would make a git command `nuc` runs start another command, set on
/// every call. The hooks path is the null device, which can hold no hook. No transport is allowed,
/// so that a partial clone's lazy fetch of a missing object, which `show`, `diff`, and `cat-file`
/// would start, runs no command the repository's configuration names, such as `core.sshCommand`
/// (Q-7, Q-11). A diff shows a submodule's change as one line, git's default: `diff.submodule=diff`
/// or `log` would have it start a git in the submodule, which reads no flag of nuc's diff and
/// runs the external diff and the textconv drivers the configuration names. A fetch of `nuc branch`
/// asking for credentials the user's helper does not give would run `core.askPass`, which an
/// empty value turns off; `GIT_TERMINAL_PROMPT=0` keeps git from asking on the terminal. A fetch of
/// a repository that borrows objects from an alternate would run `core.alternateRefsCommand` to
/// list the alternate's refs; `true` lists none and prints nothing, where an empty value would run
/// as a command that fails. A fetch would first fetch the bundles
/// `fetch.bundleURI` names, from a URL the remote's check never saw, which an empty value turns
/// off. A fetch and a merge of `nuc branch` would start `git maintenance run --auto`, which runs
/// the tasks the configuration enables and by default detaches, outliving `nuc`;
/// `maintenance.auto=false` starts none, and `gc.auto=0` keeps a git before 2.29, which starts
/// `git gc --auto` instead, from collecting.
#[cfg(not(windows))]
pub const NEUTRALIZED: &[&str] = &[
    "core.alternateRefsCommand=true",
    "core.askPass=",
    "core.fsmonitor=false",
    "core.hooksPath=/dev/null",
    "diff.submodule=short",
    "fetch.bundleURI=",
    "gc.auto=0",
    "log.showSignature=false",
    "maintenance.auto=false",
    "protocol.allow=never",
];
#[cfg(windows)]
pub const NEUTRALIZED: &[&str] = &[
    "core.alternateRefsCommand=true",
    "core.askPass=",
    "core.fsmonitor=false",
    "core.hooksPath=NUL",
    "diff.submodule=short",
    "fetch.bundleURI=",
    "gc.auto=0",
    "log.showSignature=false",
    "maintenance.auto=false",
    "protocol.allow=never",
];

/// The variables a fetch or a push of `nuc branch` passes from the parent beside the allowlist, for
/// the user's SSH agent and, on Windows, the credential helper git for Windows ships
/// (SEC-git-transport-on-users-route).
#[cfg(not(windows))]
const TRANSPORT_PASSED: &[&str] = &["SSH_AUTH_SOCK"];
#[cfg(windows)]
const TRANSPORT_PASSED: &[&str] = &["SSH_AUTH_SOCK", "USERPROFILE", "APPDATA", "LOCALAPPDATA"];

/// The scheme git's `protocol.<name>.allow` names for the URL of a remote, where it is one a fetch
/// or a push of `nuc branch` allows: `https`, `ssh` for `ssh://`, its aliases, and the scp-like
/// `host:path`, and `file` for `file://` and a local path. None for any other scheme and for a
/// remote helper's `<transport>::<address>` (SEC-git-transport-on-users-route).
pub fn transport_scheme(url: &str) -> Option<&'static str> {
    // `<transport>::<address>` names a remote helper, which git runs.
    if let Some((helper, _)) = url.split_once("::")
        && !helper.is_empty()
        && helper
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    {
        return None;
    }
    if let Some((scheme, _)) = url.split_once("://") {
        return match scheme {
            "https" => Some("https"),
            "ssh" | "git+ssh" | "ssh+git" => Some("ssh"),
            "file" => Some("file"),
            _ => None,
        };
    }
    // git reads `host:path` as ssh where no `/` comes before the colon, and a drive letter on
    // Windows as a local path.
    match url.split_once(':') {
        Some((host, _))
            if !host.contains('/') && !(cfg!(windows) && host.len() == 1) && !host.is_empty() =>
        {
            Some("ssh")
        }
        _ => Some("file"),
    }
}

/// Whether git for `args` on `repo`, each key of `config` set with `-c`, exits 0, its standard
/// output and error passed on: a step of `nuc branch` that changes the repository
/// (ARCH-branch-cores-act-through-shell).
pub fn step(repo: &Path, config: &[&str], args: &[&str]) -> Result<bool, String> {
    let mut all: Vec<&str> = config.iter().flat_map(|key| ["-c", key]).collect();
    all.extend(args);
    passed_on(command(repo, &stepped(&all))?)
}

/// The arguments of a step, with the submodules left alone: `submodule.recurse` set by the
/// repository would have a switch or a merge check out a submodule under its own configuration
/// (Q-7).
fn stepped<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut all = vec!["-c", "submodule.recurse=false"];
    all.extend(args);
    all
}

/// Whether git for `args` on `repo`, a fetch or a push of `nuc branch`, exits 0, its standard
/// output and error passed on: the call of [`command`], with the transport of `scheme` alone
/// allowed and the variables of the user's credentials passed (SEC-git-transport-on-users-route).
/// No other call of `nuc` reaches a remote.
pub fn transport_step(repo: &Path, scheme: &str, args: &[&str]) -> Result<bool, String> {
    passed_on(transport(repo, scheme, &stepped(args))?)
}

/// Whether git for `args` on `repo`, a fetch of `nuc branch` that only asks, exits 0, its standard
/// output and error discarded: the call of [`transport_step`] otherwise
/// (SEC-git-transport-on-users-route).
pub fn transport_quiet(repo: &Path, scheme: &str, args: &[&str]) -> Result<bool, String> {
    let output = transport(repo, scheme, &stepped(args))?
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    Ok(output.status.success())
}

/// The keys of the configuration that name a command or a program the transport of a remote runs,
/// rewrite where it goes, or set its route and the servers it trusts, every key under `http.` among
/// them, as `git config --get-regexp` matches them, lower-cased.
const TRANSPORT_KEYS: &str = r"^(credential\.(.*\.)?helper|core\.sshcommand|ssh\.variant|http\..*|remote\..*\.(uploadpack|receivepack|vcs|proxy)|url\..*\.(pushinsteadof|insteadof))$";

/// An entry of git's configuration, as `git config -z --get-regexp` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    /// The scope `--show-scope` names, such as `local` or `global`; empty without it.
    scope: String,
    /// The key, its section and variable lower-cased, as git writes it.
    key: Vec<u8>,
    /// The value; none where the key has none, as a bare boolean, or where `--name-only` asks for
    /// none.
    value: Option<Vec<u8>>,
}

impl Entry {
    /// The value, empty where the key has none.
    fn text(&self) -> &[u8] {
        self.value.as_deref().unwrap_or_default()
    }
}

/// The entries of the output of `git config -z --get-regexp`, in the order git lists them:
/// `<key> LF <value> NUL` each, the key alone where it has no value, each led by `<scope> NUL`
/// where `scoped` says `--show-scope` asked for it. The one reading of that output: a key may hold
/// a space and a value a newline, so the entries are read by their NULs, and a key ends at its
/// first LF, which no key holds.
fn config_entries(out: &[u8], scoped: bool) -> Vec<Entry> {
    let fields: Vec<&[u8]> = out.split(|&b| b == 0).collect();
    fields
        .chunks_exact(if scoped { 2 } else { 1 })
        .filter_map(|chunk| {
            let (entry, scope) = chunk.split_last()?;
            if entry.is_empty() {
                return None;
            }
            let (key, value) = match entry.iter().position(|&b| b == b'\n') {
                Some(at) => (&entry[..at], Some(entry[at + 1..].to_vec())),
                None => (&entry[..], None),
            };
            Some(Entry {
                scope: String::from_utf8_lossy(scope.first().copied().unwrap_or_default())
                    .into_owned(),
                key: key.to_vec(),
                value,
            })
        })
        .collect()
}

/// The entries of the configuration whose key `pattern` matches, as `git config -z
/// --get-regexp` lists them, each with its scope where `scoped` says so; none, where git exits 1
/// for a pattern no key matches.
fn config_regexp(repo: &Path, pattern: &str, scoped: bool) -> Result<Vec<Entry>, String> {
    let mut args = vec!["config", "-z"];
    if scoped {
        args.push("--show-scope");
    }
    args.extend(["--get-regexp", pattern]);
    let (code, out) = status_and_output(repo, &args)?;
    if code > 1 {
        return Err("git config --get-regexp failed".to_owned());
    }
    Ok(config_entries(&out, scoped))
}

/// A driver an entry of the configuration names a command of, by its key
/// `<kind>.<name>.<command>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Driver<'e> {
    /// The driver's name, between the first and the last dot of the key.
    name: &'e [u8],
    /// The variable after the last dot, the command the entry gives the driver.
    command: &'e [u8],
    /// The entry's value; none where the key has none.
    value: Option<&'e [u8]>,
}

/// The drivers of `kind`, the section of the key, such as `filter`, `diff`, or `merge`, that an
/// entry of `entries` gives one of `commands`, in the order of the entries. The one reading of
/// git's configured drivers: each caller names the commands that make a driver count for it.
fn drivers<'e>(entries: &'e [Entry], kind: &str, commands: &[&str]) -> Vec<Driver<'e>> {
    entries
        .iter()
        .filter_map(|entry| {
            let rest = entry
                .key
                .strip_prefix(kind.as_bytes())?
                .strip_prefix(b".")?;
            let dot = rest.iter().rposition(|&b| b == b'.')?;
            let (name, command) = (&rest[..dot], &rest[dot + 1..]);
            commands
                .iter()
                .any(|counted| counted.as_bytes() == command)
                .then_some(Driver {
                    name,
                    command,
                    value: entry.value.as_deref(),
                })
        })
        .collect()
}

/// The commands of a filter driver git runs to read a file of the working tree, for a status or
/// a hash.
pub const READS: &[&str] = &["clean", "process"];

/// The commands of a filter driver git runs for a step that writes a file of the working tree as
/// well as reads one: `smudge` among them.
pub const WRITES: &[&str] = &["clean", "smudge", "process"];

/// The filter drivers git may run, of `entries` of the configuration, for `commands`, [`READS`] or
/// [`WRITES`]: those that any entry gives one of them, not empty. An entry that empties one later
/// leaves it active, the side that never passes.
fn filter_drivers(entries: &[Entry], commands: &[&str]) -> std::collections::BTreeSet<Vec<u8>> {
    drivers(entries, "filter", commands)
        .into_iter()
        .filter(|driver| !driver.value.unwrap_or_default().is_empty())
        .map(|driver| driver.name.to_vec())
        .collect()
}

/// The filter drivers of the repository's configuration git may run for `commands`, as
/// [`filter_drivers`] reads them.
pub fn active_filters(
    root: &Path,
    commands: &[&str],
) -> Result<std::collections::BTreeSet<Vec<u8>>, String> {
    Ok(filter_drivers(
        &config_regexp(root, r"^filter\.", false)?,
        commands,
    ))
}

/// What of the configuration changes what the bash's porcelain diff compares, where `nuc`'s,
/// under `--no-textconv`, `--no-ext-diff`, and `diff.submodule=short`, compares the raw bytes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DiffDrivers {
    /// The drivers any entry gives a `textconv`.
    pub textconv: std::collections::BTreeSet<Vec<u8>>,
    /// The drivers any entry gives a `command`.
    pub command: std::collections::BTreeSet<Vec<u8>>,
    /// Whether an entry sets `diff.external`.
    pub external: bool,
    /// Whether an entry sets `diff.submodule` to `diff` or `log`, which prints a submodule's hunks.
    pub submodule: bool,
}

impl DiffDrivers {
    /// Whether a path's hunks can read otherwise than its raw bytes: a driver is active, or
    /// `diff.external` set.
    pub fn any(&self) -> bool {
        self.external || !self.textconv.is_empty() || !self.command.is_empty()
    }
}

/// The diff drivers of `entries` of the configuration, `git config -z --get-regexp '^diff\.'`.
/// The `diff.submodule=short` that `nuc` sets itself with `-c` is among them, and reads as no
/// driver. A command set empty counts too: git runs it and fails, and the bash can report as
/// though the diff were empty, so its report is not decided either.
fn diff_drivers(entries: &[Entry]) -> DiffDrivers {
    let mut found = DiffDrivers::default();
    for entry in entries {
        match entry.key.as_slice() {
            b"diff.external" => found.external = true,
            b"diff.submodule" => {
                found.submodule |= entry.text() == b"diff" || entry.text() == b"log";
            }
            _ => {}
        }
    }
    for driver in drivers(entries, "diff", &["textconv", "command"]) {
        match driver.command {
            b"textconv" => found.textconv.insert(driver.name.to_vec()),
            _ => found.command.insert(driver.name.to_vec()),
        };
    }
    found
}

/// The diff drivers of the repository's configuration, as [`diff_drivers`] reads them
/// (SEC-repository-commands-neutralized-in-submodules).
pub fn configured_diff_drivers(root: &Path) -> Result<DiffDrivers, String> {
    Ok(diff_drivers(&config_regexp(root, r"^diff\.", false)?))
}

/// An attribute of a path, as `git check-attr -z` tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attribute<'a> {
    /// The path, as git was given it.
    pub path: &'a [u8],
    /// The attribute's name, such as `filter`.
    pub name: &'a [u8],
    /// The value git prints for it: `set`, `unset`, `unspecified`, or the value given.
    pub value: &'a [u8],
}

/// The attributes of the output of `git check-attr -z`, `<path> NUL <attribute> NUL <value> NUL`
/// each, in the order git tells them. The one reading of that output, and the one rule for its
/// values: git prints `set` both for an attribute set bare, which names no driver, and for a
/// driver named `set`, as it prints `unspecified` and `unset` both for none and for a driver of
/// that name. A caller reads the value as the name of a driver, so that a path counts as under a
/// driver where one of that name counts, the side that never passes. `Tree::hash_files` reads it
/// so too, and refuses every value but `unspecified` and `unset` besides, whatever the
/// configuration.
pub fn attributes(out: &[u8]) -> Vec<Attribute<'_>> {
    let fields: Vec<&[u8]> = out.split(|&b| b == 0).collect();
    fields
        .as_chunks::<3>()
        .0
        .iter()
        .map(|&[path, name, value]| Attribute { path, name, value })
        .collect()
}

/// The scope and the key of each entry of the configuration whose key `pattern` matches, as
/// `git config --show-scope --get-regexp` lists them, the key lower-cased and whole.
fn scoped_keys(repo: &Path, pattern: &str) -> Result<Vec<(String, String)>, String> {
    Ok(config_regexp(repo, pattern, true)?
        .into_iter()
        .map(|entry| {
            (
                entry.scope,
                String::from_utf8_lossy(&entry.key).into_owned(),
            )
        })
        .collect())
}

/// Whether a scope is the repository's own configuration rather than the user's or the system's.
fn own_scope(scope: &str) -> bool {
    matches!(scope, "local" | "worktree" | "command")
}

/// The keys that name the program that signs a commit, as `git config --get-regexp` matches them.
pub const SIGNING_KEYS: &str = r"^(gpg\.program|gpg\..*\.program|gpg\.ssh\.defaultkeycommand)$";

/// The first key `pattern` matches that the repository's own configuration sets, none where none
/// is; a key of the system or global configuration is the user's.
pub fn local_key(repo: &Path, pattern: &str) -> Result<Option<String>, String> {
    Ok(scoped_keys(repo, pattern)?
        .into_iter()
        .find(|(scope, _)| own_scope(scope))
        .map(|(_, key)| key))
}

/// The URL the fetch or the push of `nuc branch` through `remote` goes to, as `git ls-remote
/// --get-url` resolves it; or why it is not decided (SEC-git-transport-on-users-route): the
/// repository's own configuration names a credential helper, an SSH command or variant, an upload
/// or receive pack, a remote helper, a URL rewrite, a proxy, or a key under `http.`, which sets
/// the route and the trust of an HTTPS transport; or the remote's URL is rewritten by any
/// configuration. `remote` is a remote's name, or a URL as the claim's remote may be. A key of the
/// system or global configuration is the user's, and stays in effect, also where a global
/// `includeIf` pulls it from a file in the working tree: the user chose to include it.
pub fn transport_url(repo: &Path, remote: &str) -> Result<Result<String, String>, String> {
    if let Some(why) = directed(&scoped_keys(repo, TRANSPORT_KEYS)?, remote) {
        return Ok(Err(why));
    }
    // A protocol the repository's own configuration allows would undo the `protocol.allow=never`
    // of every call; nuc's own `-c` keys are of the command's scope.
    for (scope, key) in scoped_keys(repo, r"^protocol\.(.*\.)?allow$")? {
        if matches!(scope.as_str(), "local" | "worktree") {
            return Ok(Err(format!(
                "{key}: the {scope} configuration allows a transport, which nuc does not take \
                 from the repository; only the system and global configuration's stay in effect"
            )));
        }
    }
    // A remote of the configuration by its first URL; one named by its URL, as the claim's may be,
    // by that URL. `ls-remote --get-url` resolves both, a rewrite applied.
    let url_key = format!("remote.{remote}.url");
    let configured = probe(repo, &["config", "--get-all", &url_key])?
        .map(|all| all.lines().next().unwrap_or_default().to_owned());
    let (named, configured) = match configured {
        Some(url) => (url_key, url),
        None => (remote.to_owned(), remote.to_owned()),
    };
    let resolved = run(repo, &["ls-remote", "--get-url", remote])?;
    let resolved = resolved.trim_end_matches(['\n', '\r']);
    // A remote git knows by no url key may take its URL from a file of the git directory, under
    // `remotes/` or `branches/`: its URL is the file's, not a rewrite of its name. git reads such
    // a file only for a name that is no path, as its `valid_remote_nick` holds: none with a
    // directory separator, and neither `.` nor `..`. A test of existence at the path git gives
    // reads nothing.
    let nick = !remote.contains(['/', '\\']) && remote != "." && remote != "..";
    if named == remote && nick {
        for dir in ["remotes", "branches"] {
            let path = run(
                repo,
                &["rev-parse", "--git-path", &format!("{dir}/{remote}")],
            )?;
            let path = path.trim_end_matches(['\n', '\r']);
            if repo.join(path).is_file() {
                return Ok(Err(format!(
                    "{remote}: a remote the file {path} defines, whose URL '{resolved}' nuc does \
                     not take from the git directory"
                )));
            }
        }
    }
    if configured.trim_end() != resolved {
        return Ok(Err(format!(
            "{named}: '{}' is rewritten to '{}' by a url.<base>.insteadOf, which nuc does not \
             follow",
            configured.trim_end(),
            resolved
        )));
    }
    Ok(Ok(resolved.to_owned()))
}

/// Why the keys of the transport, `(scope, key)` as [`scoped_keys`] reads them, keep nuc from
/// taking the transport of `remote`: a key of the repository's own configuration, or the remote's
/// `vcs` from any scope. None where none does.
fn directed(keys: &[(String, String)], remote: &str) -> Option<String> {
    keys.iter()
        .find(|(scope, key)| own_scope(scope) || *key == format!("remote.{remote}.vcs"))
        .map(|(scope, key)| {
            format!(
                "{key}: the {scope} configuration names a command, a rewrite, or a route of the \
                 transport, which nuc does not take; only the system and global configuration's \
                 stay in effect"
            )
        })
}

/// Whether the git command exits 0, run with its standard output and error passed on.
fn passed_on(mut git: Command) -> Result<bool, String> {
    let status = git
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    Ok(status.success())
}

/// The git command for a fetch or a push of `nuc branch`, as [`transport_step`] runs it.
fn transport(repo: &Path, scheme: &str, args: &[&str]) -> Result<Command, String> {
    let allow = format!("protocol.{scheme}.allow=always");
    let mut all = vec!["-c", allow.as_str()];
    all.extend(args);
    let mut git = command(repo, &all)?;
    for key in TRANSPORT_PASSED {
        if let Some(value) = env::var_os(key) {
            git.env(key, value);
        }
    }
    Ok(git)
}

/// Why the push of `nuc branch claim` through `remote` would reach a URL other than `url`, the one
/// [`transport_url`] resolved and checked, none where it reaches that one alone
/// (SEC-git-transport-on-users-route). A remote git knows pushes to each `pushurl`, or else to each
/// `url`, each rewritten by a `pushInsteadOf`, as `git remote get-url --push --all` lists them; a
/// URL in place of a remote is rewritten by a `pushInsteadOf` whose prefix it starts with.
pub fn push_refusal(repo: &Path, remote: &str, url: &str) -> Result<Option<String>, String> {
    // Every remote git knows, by its url, its pushurl alone, or a file under `.git/remotes/`, has
    // its push URLs; git ends with exit 2 for a name it knows no remote of, a URL.
    let (code, out) = status_and_output(repo, &["remote", "get-url", "--push", "--all", remote])?;
    if code != 0 && code != 2 {
        return Err(format!("git remote get-url --push --all {remote} failed"));
    }
    if code == 0 {
        let pushes = String::from_utf8_lossy(&out);
        let pushes: Vec<&str> = pushes.lines().collect();
        if pushes != [url] {
            return Ok(Some(format!(
                "remote.{remote}: the push goes to {}, where nuc checked '{url}' alone; a \
                 pushurl, a second url, or a pushInsteadOf sends it elsewhere",
                pushes
                    .iter()
                    .map(|push| format!("'{push}'"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        return Ok(None);
    }
    for entry in config_regexp(repo, r"^url\..*\.pushinsteadof$", false)? {
        // An empty prefix, or none, is the start of every URL, as git matches it.
        if remote.starts_with(String::from_utf8_lossy(entry.text()).as_ref()) {
            return Ok(Some(format!(
                "{}: rewrites the push to '{remote}', which nuc does not follow",
                String::from_utf8_lossy(&entry.key)
            )));
        }
    }
    Ok(None)
}

/// The earliest git that knows `--no-lazy-fetch` (SEC-git-transport-on-users-route).
pub const NO_LAZY_FETCH: (u64, u64, u64) = (2, 45, 0);

/// The git command for `args` on the repository at `repo`, ready to spawn. A git that knows
/// `--no-lazy-fetch` gets it on every call, so that a partial clone fetches no object it lacks
/// through a transport the repository configures (Q-7, Q-11). An older git runs only on a
/// repository that names no promisor remote, the one kind of repository that fetches lazily; on
/// one that does, the run is not decided (SEC-git-transport-on-users-route).
pub fn command(repo: &Path, args: &[&str]) -> Result<Command, String> {
    let blocks = blocks_lazy_fetch()?;
    if !blocks {
        refuse_promisor(repo)?;
    }
    let mut git = bare(repo, blocks);
    for name in configured_hooks(repo, blocks)? {
        git.arg("-c").arg(format!("hook.{name}.enabled=false"));
    }
    if let Some(writer) = commit_writer(args) {
        for key in identity_keys(repo, writer) {
            git.arg("-c").arg(key);
        }
    }
    git.args(args).stdin(Stdio::null());
    Ok(git)
}

/// The names of the hooks the configuration defines, `hook.<name>.command`, each of which a git
/// from 2.54.0 on runs on its events whatever `core.hooksPath` says; every call turns each off
/// with `hook.<name>.enabled=false` (Q-7). Asked once a run for each repository: no step of `nuc`
/// writes the configuration, so the names stay those of the first call. A name that holds a `=`,
/// which `-c` would split there, is not decided, and so is a `git config` that fails otherwise
/// than by finding no key.
fn configured_hooks(repo: &Path, blocks: bool) -> Result<Vec<String>, String> {
    static ASKED: Mutex<Vec<(PathBuf, Vec<String>)>> = Mutex::new(Vec::new());
    let mut asked = ASKED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, names)) = asked.iter().find(|(known, _)| known == repo) {
        return Ok(names.clone());
    }
    let output = bare(repo, blocks)
        .args([
            "config",
            "-z",
            "--name-only",
            "--get-regexp",
            r"^hook\..*\.command$",
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(format!(
            "git config could not list the hooks the configuration defines: {} — not decided",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut names = Vec::new();
    for entry in config_entries(&output.stdout, false) {
        let Some(name) = entry
            .key
            .strip_prefix(b"hook.")
            .and_then(|rest| rest.strip_suffix(b".command"))
        else {
            continue;
        };
        let name = String::from_utf8_lossy(name).into_owned();
        if name.contains('=') {
            return Err(format!(
                "hook.{name}.command: a hook whose name nuc cannot turn off — not decided"
            ));
        }
        if !names.contains(&name) {
            names.push(name);
        }
    }
    asked.push((repo.to_path_buf(), names.clone()));
    Ok(names)
}

/// git with the cleared environment, the repository, and the neutralized keys, its arguments to
/// come; `--no-lazy-fetch` first where `blocks` says git knows it.
fn bare(repo: &Path, blocks: bool) -> Command {
    let mut git = cleared();
    if blocks {
        git.arg("--no-lazy-fetch");
    }
    git.arg("-C").arg(repo);
    for key in NEUTRALIZED {
        git.arg("-c").arg(key);
    }
    git
}

/// git under the cleared environment: the allowlist passed, the variables `nuc` sets set, and
/// nothing else, for every call and for the probe of its version.
fn cleared() -> Command {
    let mut git = Command::new("git");
    git.env_clear();
    for key in PASSED {
        if let Some(value) = env::var_os(key) {
            git.env(key, value);
        }
    }
    git.envs(SET.iter().copied());
    git
}

/// The identity the commits of a step of `nuc branch` take, as [`take_identity`] read it for a
/// repository: the keys of the committer and of the author, each set with `-c` on the calls after
/// the read that write commits, none before (SEC-branch-driver-and-identity).
#[derive(Default)]
struct Identity {
    repo: PathBuf,
    committer: Vec<String>,
    author: Vec<String>,
}

static IDENTITY: Mutex<Option<Identity>> = Mutex::new(None);

/// A call of git that writes commits of `nuc branch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Writer {
    /// `commit-tree`, a new commit: the author and the committer.
    CommitTree,
    /// `rebase`, commits rewritten: the committer alone, so that each keeps its author.
    Rebase,
}

/// The writer the git command of `args` is, past its options; none for any other command. The
/// callers pass global options as `-c <key>` or `--<option>=<value>`, never with a separate value
/// but for `-c`.
fn commit_writer(args: &[&str]) -> Option<Writer> {
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "-c" => {
                rest.next();
            }
            option if option.starts_with('-') => {}
            "commit-tree" => return Some(Writer::CommitTree),
            "rebase" => return Some(Writer::Rebase),
            _ => return None,
        }
    }
    None
}

/// The keys of the identity read for `repo` that `writer` takes: the committer's, and for a new
/// commit the author's too. None where no identity was read for `repo`.
fn identity_keys(repo: &Path, writer: Writer) -> Vec<String> {
    let identity = IDENTITY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(identity) = identity.as_ref().filter(|identity| identity.repo == repo) else {
        return Vec::new();
    };
    let mut keys = identity.committer.clone();
    if writer == Writer::CommitTree {
        keys.extend(identity.author.iter().cloned());
    }
    keys
}

/// Reads the committer, and the author where `author` asks it, as git tells them under the
/// cleared environment and the caller's variables of [`CONFIGURING`]. Sets their names and
/// addresses with `-c` on every call on `repo` after it that writes commits: `committer.name` and
/// `committer.email`, and `author.name` and `author.email` on `commit-tree` alone, so that each
/// commit a rebase rewrites keeps its own author. The caller's `GIT_AUTHOR_*` and
/// `GIT_COMMITTER_*` count for nothing. Why the step is not decided where git tells none, or one
/// that is not UTF-8, with the variables of the caller git read under
/// (SEC-branch-driver-and-identity).
pub fn take_identity(repo: &Path, author: bool) -> Result<Option<String>, String> {
    let carried = carried();
    let mut asked = vec![("GIT_COMMITTER_IDENT", "committer")];
    if author {
        asked.push(("GIT_AUTHOR_IDENT", "author"));
    }
    let mut identity = Identity {
        repo: repo.to_path_buf(),
        ..Identity::default()
    };
    for (ident, role) in asked {
        let mut git = command(repo, &["var", ident])?;
        git.envs(carried.iter().map(|(name, value)| (name, value)));
        let output = git.output().map_err(|e| {
            format!("git could not be run ({e}) — install git and put it on the PATH")
        })?;
        if !output.status.success() {
            return Ok(Some(unidentified(&carried)));
        }
        // A name git tells in other bytes than UTF-8 would reach the commit altered.
        let Ok(told) = std::str::from_utf8(&output.stdout) else {
            return Ok(Some(format!(
                "git tells a {role} that is not UTF-8, which nuc does not pass on; set user.name \
                 and user.email in UTF-8"
            )));
        };
        let Some((who, address)) = split_ident(told) else {
            return Ok(Some(unidentified(&carried)));
        };
        let keys = vec![
            format!("{role}.name={who}"),
            format!("{role}.email={address}"),
        ];
        if role == "author" {
            identity.author = keys;
        } else {
            identity.committer = keys;
        }
    }
    *IDENTITY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(identity);
    Ok(None)
}

/// The name and the address of an identity as `git var` tells it, `<name> <<address>> <date>`.
fn split_ident(told: &str) -> Option<(&str, &str)> {
    let (who, rest) = told.split_once(" <")?;
    let (address, _) = rest.split_once('>')?;
    Some((who, address))
}

/// Why git tells no identity: the variables of the caller git read under, where it read under
/// any, and the ones `nuc` does not take.
fn unidentified(carried: &[(std::ffi::OsString, std::ffi::OsString)]) -> String {
    let under = if carried.is_empty() {
        String::new()
    } else {
        let names = carried
            .iter()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(", ");
        format!("git read the configuration under {names} of the environment too and told none; ")
    };
    format!(
        "{under}nuc takes no GIT_AUTHOR_* or GIT_COMMITTER_* of the environment, so set user.name \
         and user.email in the configuration"
    )
}

/// Whether the git on the `PATH` knows `--no-lazy-fetch`.
fn blocks_lazy_fetch() -> Result<bool, String> {
    Ok(version()? >= NO_LAZY_FETCH)
}

/// The first release of git whose `--attr-source` a rebase runs under: 2.41.0 brought the option,
/// and 2.43.0 the fix of merge-ort under it.
const ATTR_SOURCE: (u64, u64, u64) = (2, 43, 0);

/// Why the git on the `PATH` cannot have a step of `nuc branch` read its attributes from one
/// commit: a git before [`ATTR_SOURCE`]. None where it can
/// (SEC-branch-driver-and-identity).
pub fn attr_source_lacking() -> Result<Option<String>, String> {
    let found = version()?;
    if found >= ATTR_SOURCE {
        return Ok(None);
    }
    let (major, minor, patch) = found;
    let (at_major, at_minor, at_patch) = ATTR_SOURCE;
    Ok(Some(format!(
        "git {major}.{minor}.{patch} reads attributes from the working tree and the index, which \
         nuc does not check; git {at_major}.{at_minor}.{at_patch} and later read them from one \
         commit"
    )))
}

/// The option that has the step of `nuc branch` read its attributes from the commit `rev` names,
/// never from the index or the working tree; not decided for a git before [`ATTR_SOURCE`], which
/// lacks it (SEC-branch-driver-and-identity).
pub fn attr_source(root: &Path, rev: &str) -> Result<String, String> {
    if let Some(why) = attr_source_lacking()? {
        return Err(format!("{why} — not decided"));
    }
    let oid = run(
        root,
        &["rev-parse", "--verify", "-q", &format!("{rev}^{{commit}}")],
    )?;
    Ok(format!(
        "--attr-source={}",
        oid.trim_end_matches(['\n', '\r'])
    ))
}

/// The keys a step of `nuc branch` sets so that no filter driver runs, each emptied and not
/// required: a path the checks before it found under none may still be one only the step names,
/// such as the path merge-ort moves a side of a conflict to (Q-7). A driver whose name holds a
/// `=`, which `-c` would split there, or is no UTF-8, is not decided.
pub fn quiet_filters(root: &Path) -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    for name in active_filters(root, WRITES)? {
        let Some(name) = String::from_utf8(name.clone())
            .ok()
            .filter(|name| !name.contains('='))
        else {
            return Err(format!(
                "'{}': a filter driver whose name nuc cannot neutralize — not decided",
                String::from_utf8_lossy(&name)
            ));
        };
        for key in ["clean=", "smudge=", "process=", "required=false"] {
            keys.push(format!("filter.{name}.{key}"));
        }
    }
    Ok(keys)
}

/// The paths of the tree `rev` names, each ended by a NUL.
pub fn tree_paths(root: &Path, rev: &str) -> Result<Vec<u8>, String> {
    run_bytes(
        root,
        &["ls-tree", "-r", "-z", "--full-tree", "--name-only", rev],
    )
}

/// The version of the git on the `PATH`, asked once a run: `git --version`, read as its first
/// three numbers, as git for Windows and Apple's git print them too.
fn version() -> Result<(u64, u64, u64), String> {
    static VERSION: OnceLock<Result<(u64, u64, u64), String>> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            let mut git = cleared();
            git.arg("--version").stdin(Stdio::null());
            let output = git.output().map_err(|e| {
                format!("git could not be run ({e}) — install git and put it on the PATH")
            })?;
            let text = String::from_utf8_lossy(&output.stdout);
            parse_version(&text)
                .ok_or_else(|| format!("git --version wrote '{}' — not decided", text.trim()))
        })
        .clone()
}

/// The first three numbers of `git version X.Y.Z…`.
fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let rest = text.trim().strip_prefix("git version ")?;
    let mut parts = rest.split(|c: char| !c.is_ascii_digit());
    let mut next = || parts.next()?.parse().ok();
    Some((next()?, next()?, next()?))
}

/// Not decided where the repository names a promisor remote, for a git that cannot be kept from
/// fetching what such a clone lacks.
fn refuse_promisor(repo: &Path) -> Result<(), String> {
    // Each repository is asked once a run.
    static ASKED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
    let mut asked = ASKED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if asked.iter().any(|known| known == repo) {
        return Ok(());
    }
    let output = bare(repo, false)
        .args([
            "config",
            "-z",
            "--get-regexp",
            r"^(extensions\.partialclone|remote\..*\.promisor)$",
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    if names_promisor(&config_entries(&output.stdout, false)) {
        let (x, y, z) = NO_LAZY_FETCH;
        return Err(format!(
            "{}: a partial clone, whose objects this git would fetch through a transport the \
             repository configures — nuc needs git {x}.{y}.{z} or later for it, which knows \
             --no-lazy-fetch — not decided",
            repo.display()
        ));
    }
    asked.push(repo.to_path_buf());
    Ok(())
}

/// Whether `entries` of `extensions.partialclone` and `remote.<name>.promisor` make the repository
/// a partial clone: the first set at all, or the second set to anything but `false`, a key without
/// a value among them.
fn names_promisor(entries: &[Entry]) -> bool {
    entries.iter().any(|entry| {
        entry.key == b"extensions.partialclone"
            || String::from_utf8_lossy(entry.text()).trim() != "false"
    })
}

/// The variables that hand git configuration on, or move where git reads it: what `git -c` sets,
/// and the global and system files (SEC-repository-commands-neutralized-in-submodules).
const CONFIGURING: &[&str] = &[
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "XDG_CONFIG_HOME",
    "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_SYSTEM",
    "GIT_CONFIG_NOSYSTEM",
];

/// Why the caller's environment names a command git would run on a diff, a filtered file, or a
/// hash of the working tree that `nuc`'s git, under the cleared environment, does not see; none
/// where it names none (SEC-repository-commands-neutralized-in-submodules). Asked once a run.
///
/// `GIT_EXTERNAL_DIFF` names one wherever it is set. `GIT_ATTR_SOURCE` does as well: it moves the
/// attributes to a tree, which `nuc` does not read, a wider refusal the ADR allows. For the rest,
/// git itself reads its configuration twice, under the variables of [`CONFIGURING`] the caller set
/// and without them, its includes followed: an entry of a filter or diff driver, `diff.external`,
/// or `diff.submodule` that only one of the two lists names one. So does a tracked path whose
/// `filter` or `diff` attribute git tells otherwise under them, naming a driver with a command on
/// either side; a file the index lacks is held where a command reads it, by
/// [`attributes_under_caller`] and [`refuse_attributes_under_caller`]. A configuration git cannot
/// read under the caller's variables names one too, the side that never passes. The answer is kept
/// for the run, which reads one repository.
pub fn environment_driver(repo: &Path) -> Result<Option<String>, String> {
    static ASKED: OnceLock<Result<Option<String>, String>> = OnceLock::new();
    ASKED.get_or_init(|| ask_environment(repo)).clone()
}

/// Not decided, with `why`, where the caller's environment names a driver nuc's git does not see.
pub fn refuse_environment(repo: &Path) -> Result<(), String> {
    match environment_driver(repo)? {
        Some(why) => Err(format!("{why} — not decided")),
        None => Ok(()),
    }
}

fn ask_environment(repo: &Path) -> Result<Option<String>, String> {
    for name in ["GIT_EXTERNAL_DIFF", "GIT_ATTR_SOURCE"] {
        if env::var_os(name).is_some() {
            return Ok(Some(format!(
                "{name} is set in the environment, which the bash's git reads and nuc's does not"
            )));
        }
    }
    let carried = carried();
    if carried.is_empty() {
        return Ok(None);
    }
    let names = carried
        .iter()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(", ");
    let ours = configured(repo, &[])?
        .ok_or_else(|| "git config could not read nuc's own configuration".to_owned())?;
    let Some(theirs) = configured(repo, &carried)? else {
        return Ok(Some(format!(
            "{names}: a git configuration of the environment that git cannot read"
        )));
    };
    if let Some((key, added)) = changed_driver(&ours, &theirs) {
        let how = if added { "configured" } else { "taken away" };
        return Ok(Some(format!(
            "{}: {how} by {names} in the environment, which the bash's git reads and nuc's does \
             not",
            String::from_utf8_lossy(&key)
        )));
    }
    let tracked = run_bytes(repo, &["ls-files", "-z"])?;
    if let Some(path) = attributed_driver(repo, &carried, &ours, &theirs, &tracked)? {
        return Ok(Some(format!(
            "{}: {names} in the environment give it an attribute that names a filter or a diff \
             driver, which the bash's git runs and nuc's does not see",
            String::from_utf8_lossy(&path)
        )));
    }
    Ok(None)
}

/// The first key of a driver that the caller's configuration, `theirs`, changes against nuc's,
/// `ours`, with whether `theirs` adds it: an entry, by its key and value, that only `theirs` lists
/// and that names a driver; else a filter's entry that only `ours` lists. The bash's git hashes raw
/// where nuc's runs a filter taken away; a diff driver taken away changes no answer, since nuc's
/// diffs run none.
fn changed_driver(ours: &[Entry], theirs: &[Entry]) -> Option<(Vec<u8>, bool)> {
    let mut seen = ours.to_vec();
    for entry in theirs {
        if let Some(at) = seen
            .iter()
            .position(|known| known.key == entry.key && known.text() == entry.text())
        {
            seen.remove(at);
            continue;
        }
        if names_driver(&entry.key) {
            return Some((entry.key.clone(), true));
        }
    }
    seen.iter()
        .find(|entry| entry.key.starts_with(b"filter.") && names_driver(&entry.key))
        .map(|entry| (entry.key.clone(), false))
}

/// The variables of [`CONFIGURING`] and the entries of `GIT_CONFIG_COUNT` the caller set.
fn carried() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    env::vars_os()
        .filter(|(name, _)| {
            let name = name.to_string_lossy();
            CONFIGURING.contains(&name.as_ref())
                || name.starts_with("GIT_CONFIG_KEY_")
                || name.starts_with("GIT_CONFIG_VALUE_")
        })
        .collect()
}

/// The output of `git check-attr -z --stdin <attributes>` for the paths of `input`, NUL-ended, as
/// git tells them under the caller's variables of [`CONFIGURING`]; none where the caller set none.
/// A path a range of commits reads that the index lacks is told here, where
/// [`environment_driver`], which reads the tracked paths, does not reach it.
pub fn attributes_under_caller(
    repo: &Path,
    attributes: &[&str],
    input: &[u8],
) -> Result<Option<Vec<u8>>, String> {
    let carried = carried();
    if carried.is_empty() {
        return Ok(None);
    }
    let mut git = bare(repo, blocks_lazy_fetch()?);
    git.envs(carried.iter().map(|(name, value)| (name, value)));
    let mut args = vec!["check-attr", "-z", "--stdin"];
    args.extend(attributes);
    git.args(&args);
    with_input(git, &args, input).map(Some)
}

/// Whether a configuration key names a command git runs on a diff, a filtered file, or a hash of
/// the working tree, as git writes the key, its section and variable in lower case.
fn names_driver(key: &[u8]) -> bool {
    if key.starts_with(b"filter.") || key == b"diff.external" || key == b"diff.submodule" {
        return true;
    }
    key.starts_with(b"diff.") && (key.ends_with(b".textconv") || key.ends_with(b".command"))
}

/// The entries of git's configuration that name a filter or a diff driver, in the order git lists
/// them, read under the cleared environment and the variables of `carried`;
/// none where git cannot read it.
fn configured(
    repo: &Path,
    carried: &[(std::ffi::OsString, std::ffi::OsString)],
) -> Result<Option<Vec<Entry>>, String> {
    let mut git = bare(repo, blocks_lazy_fetch()?);
    git.envs(carried.iter().map(|(name, value)| (name, value)));
    git.args(["config", "-z", "--get-regexp", r"^(filter\.|diff\.)"])
        .stdin(Stdio::null());
    let output = git
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    match output.status.code() {
        Some(0 | 1) => {}
        _ if carried.is_empty() => return Err(failure(&["config"], &output.stderr)),
        _ => return Ok(None),
    }
    Ok(Some(config_entries(&output.stdout, false)))
}

/// Not decided where git tells a `filter` or `diff` attribute of one of `paths` otherwise under the
/// caller's variables than without them, naming a driver with a command on either side, as for
/// the files `nuc check` hashes, which the index may lack (SEC-repository-commands-neutralized-or-
/// refused).
pub fn refuse_attributes_under_caller(repo: &Path, paths: &[&str]) -> Result<(), String> {
    match attributed_under_caller(repo, paths)? {
        Some((_, refusal)) => Err(refusal),
        None => Ok(()),
    }
}

/// The first of `paths` that [`refuse_attributes_under_caller`] refuses, with its refusal; none
/// where it refuses none.
pub fn attributed_under_caller(
    repo: &Path,
    paths: &[&str],
) -> Result<Option<(Vec<u8>, String)>, String> {
    let carried = carried();
    if carried.is_empty() || paths.is_empty() {
        return Ok(None);
    }
    let ours = configured(repo, &[])?
        .ok_or_else(|| "git config could not read nuc's own configuration".to_owned())?;
    let Some(theirs) = configured(repo, &carried)? else {
        return Err(
            "a git configuration of the environment that git cannot read — not decided".to_owned(),
        );
    };
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    Ok(
        attributed_driver(repo, &carried, &ours, &theirs, &input)?.map(|path| {
            let refusal = format!(
                "{}: the caller's environment gives it another attribute for a filter or a diff \
                 driver, so the bash's git hashes it otherwise — not decided",
                String::from_utf8_lossy(&path)
            );
            (path, refusal)
        }),
    )
}

/// The first of the NUL-ended `paths` whose `filter` or `diff` attribute git tells otherwise under
/// the caller's variables of `carried` than without them, where either value names a driver its
/// side's configuration, `ours` or `theirs`, gives a command: an attributes file they have git
/// read or take away, its macros resolved by git as git resolves them. A value that names no
/// driver with a command, as `binary` does, runs no command; what it changes in a diff is
/// configuration that names none, which the ADR leaves out of scope.
fn attributed_driver(
    repo: &Path,
    carried: &[(std::ffi::OsString, std::ffi::OsString)],
    ours_config: &[Entry],
    theirs: &[Entry],
    tracked: &[u8],
) -> Result<Option<Vec<u8>>, String> {
    if tracked.is_empty() {
        return Ok(None);
    }
    let told = |carried: &[(std::ffi::OsString, std::ffi::OsString)]| {
        let mut git = bare(repo, blocks_lazy_fetch()?);
        git.envs(carried.iter().map(|(name, value)| (name, value)));
        let args = ["check-attr", "-z", "--stdin", "filter", "diff"];
        git.args(args);
        with_input(git, &args, tracked)
    };
    let ours = told(&[])?;
    let theirs_told = told(carried)?;
    Ok(differently_attributed(
        ours_config,
        &attributes(&ours),
        theirs,
        &attributes(&theirs_told),
    ))
}

/// The first path whose `filter` or `diff` attribute `theirs_told` tells otherwise than
/// `ours_told`, where either value names a driver that its side's configuration gives a command:
/// `clean` or `process` for a filter, `textconv` or `command` for a diff, an empty one included.
fn differently_attributed(
    ours: &[Entry],
    ours_told: &[Attribute<'_>],
    theirs: &[Entry],
    theirs_told: &[Attribute<'_>],
) -> Option<Vec<u8>> {
    for (our, their) in ours_told.iter().zip(theirs_told) {
        if our.value == their.value {
            continue;
        }
        let (kind, commands) = match their.name {
            b"filter" => ("filter", READS),
            b"diff" => ("diff", &["textconv", "command"][..]),
            _ => continue,
        };
        let names = |config: &[Entry], value: &[u8]| {
            drivers(config, kind, commands)
                .iter()
                .any(|driver| driver.name == value)
        };
        if names(theirs, their.value) || names(ours, our.value) {
            return Some(their.path.to_vec());
        }
    }
    None
}

/// The active filters of the repository: the keys that keep git from running one, and the tracked
/// paths under one that git would run (SEC-repository-commands-neutralized-in-submodules).
#[derive(Debug, Default)]
pub struct Filters {
    pub keys: Vec<String>,
    pub paths: std::collections::BTreeSet<Vec<u8>>,
}

/// The keys that keep git from running a filter, and the tracked paths under an active one. git
/// runs a filter only for a driver that any entry of the configuration gives a `clean` or `process`
/// command, not empty, and the attribute's value names the driver. It runs the filter of a
/// stat-dirty file anywhere in the tree, whatever the pathspec, so every active driver gets an
/// empty `process` command, which keeps git from running both it and the `clean` command, and
/// `required` off, so that git does not fail for want of either (Q-7). A driver no entry makes
/// active runs no command and is left as the bash's git reads it. An active driver whose name holds
/// a `=`, which `-c` would split there and so neutralize another key, or is no UTF-8, is not
/// decided: the inner error names it. A value of the attribute counts as [`attributes`] reads it.
pub fn filters(root: &Path) -> Result<Result<Filters, String>, String> {
    let mut filters = Filters::default();
    let active = active_filters(root, READS)?;
    for name in &active {
        let Some(name) = String::from_utf8(name.clone())
            .ok()
            .filter(|name| !name.contains('='))
        else {
            return Ok(Err(format!(
                "'{}': a filter driver whose name nuc cannot neutralize",
                String::from_utf8_lossy(name)
            )));
        };
        for key in ["process=", "required=false"] {
            filters.keys.push(format!("filter.{name}.{key}"));
        }
    }
    if active.is_empty() {
        return Ok(Ok(filters));
    }
    let tracked = run_bytes(root, &["ls-files", "-z"])?;
    if tracked.is_empty() {
        return Ok(Ok(filters));
    }
    let attrs = run_bytes_with_input(root, &["check-attr", "-z", "--stdin", "filter"], &tracked)?;
    for attribute in attributes(&attrs) {
        if active.contains(attribute.value) {
            filters.paths.insert(attribute.path.to_vec());
        }
    }
    Ok(Ok(filters))
}

/// Not decided where one of `paths`, tracked or not, is under an active filter, whose driver git
/// would run to hash it: a check that hashes a file of the working tree to compare its blob is not
/// decided there (SEC-repository-commands-neutralized-in-submodules). Asked before any hash: a
/// driver counts that has one of the commands of [`READS`].
pub fn refuse_filtered_hash(root: &Path, paths: &[&str]) -> Result<(), String> {
    let active = active_filters(root, READS)?;
    if active.is_empty() || paths.is_empty() {
        return Ok(());
    }
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    let attrs = run_bytes_with_input(root, &["check-attr", "-z", "--stdin", "filter"], &input)?;
    if let Some(attribute) = attributes(&attrs)
        .into_iter()
        .find(|attribute| active.contains(attribute.value))
    {
        return Err(format!(
            "{}: its attributes name a filter, whose driver git would run to hash it — not \
             decided",
            String::from_utf8_lossy(attribute.path)
        ));
    }
    Ok(())
}

/// The first of `paths`, each ended by a NUL, under a filter git may run on it; none where no path
/// is. A driver counts that has one of `commands`: [`WRITES`] for a step that writes, [`READS`]
/// for a status or a hash. Where `source` names a tree-ish, by its attributes, as `git check-attr
/// --source` reads them; without one, by the attributes of the working tree.
pub fn first_filtered(
    root: &Path,
    paths: &[u8],
    source: Option<&str>,
    commands: &[&str],
) -> Result<Option<Vec<u8>>, String> {
    let active = active_filters(root, commands)?;
    if active.is_empty() || paths.is_empty() {
        return Ok(None);
    }
    let mut args = vec!["check-attr", "-z", "--stdin"];
    if let Some(source) = source {
        args.extend(["--source", source]);
    }
    args.push("filter");
    let attrs = run_bytes_with_input(root, &args, paths)?;
    Ok(attributes(&attrs)
        .into_iter()
        .find(|attribute| active.contains(attribute.value))
        .map(|attribute| attribute.path.to_vec()))
}

/// The command the template's contributing guide sets for the ADR-index merge driver where the
/// tree ships the shim (SEC-branch-driver-and-identity).
pub const TEMPLATE_MERGE_DRIVER: &str = ".githooks/merge-adr-index %O %A %B %S %X %Y";

/// The command a tree without the shim sets for the ADR-index merge driver, the command of `nuc`
/// itself (API-index-driver-is-nuc §1).
pub const NUC_MERGE_DRIVER: &str = "nuc hook merge-adr-index %O %A %B %S %X %Y";

/// Whether `command` is one of the two commands of the ADR-index merge driver that `nuc branch`
/// replaces by its own (SEC-branch-driver-and-identity).
fn index_driver(command: &[u8]) -> bool {
    command == TEMPLATE_MERGE_DRIVER.as_bytes() || command == NUC_MERGE_DRIVER.as_bytes()
}

/// The merge drivers the configuration gives a command, by name, with the command.
fn merge_drivers(root: &Path) -> Result<std::collections::BTreeMap<Vec<u8>, Vec<u8>>, String> {
    Ok(merge_commands(&config_regexp(
        root,
        r"^merge\..*\.driver$",
        false,
    )?))
}

/// The merge drivers `entries` give a command, by name, with the command: the last entry of a name
/// decides, an empty one included; a key without a value, which git does not take for a command,
/// leaves it as it was.
fn merge_commands(entries: &[Entry]) -> std::collections::BTreeMap<Vec<u8>, Vec<u8>> {
    let mut configured = std::collections::BTreeMap::new();
    for driver in drivers(entries, "merge", &["driver"]) {
        match driver.value {
            Some(command) if !command.is_empty() => {
                configured.insert(driver.name.to_vec(), command.to_vec());
            }
            Some(_) => {
                configured.remove(driver.name);
            }
            None => {}
        }
    }
    configured
}

/// Why one of `paths`, each ended by a NUL, would run a merge driver of the configuration that is
/// not the template's ADR-index driver, by the attributes of the working tree or of each tree-ish
/// of `sources`; none where none would (SEC-branch-driver-and-identity). A path whose
/// attributes name no driver gets the one `merge.default` names, as git gives it.
pub fn foreign_driver(
    root: &Path,
    paths: &[u8],
    sources: &[Option<&str>],
) -> Result<Option<String>, String> {
    let drivers = merge_drivers(root)?;
    if drivers.is_empty() || paths.is_empty() {
        return Ok(None);
    }
    let default = probe(root, &["config", "--get", "merge.default"])?
        .map(|name| name.trim_end_matches(['\n', '\r']).as_bytes().to_vec());
    for source in sources {
        let mut args = vec!["check-attr", "-z", "--stdin"];
        if let Some(source) = source {
            args.extend(["--source", source]);
        }
        args.push("merge");
        let attrs = run_bytes_with_input(root, &args, paths)?;
        for Attribute { path, value, .. } in attributes(&attrs) {
            let value = match (value, &default) {
                (b"unspecified", Some(default)) => default.as_slice(),
                (value, _) => value,
            };
            let Some(command) = drivers.get(value) else {
                continue;
            };
            if value == b"adr-index" && index_driver(command) {
                continue;
            }
            return Ok(Some(format!(
                "{}: its attributes name the merge driver '{}', whose command '{}' git would run",
                String::from_utf8_lossy(path),
                String::from_utf8_lossy(value),
                String::from_utf8_lossy(command)
            )));
        }
    }
    Ok(None)
}

/// The keys a step that merges sets so that the template's ADR-index driver runs as this `nuc`,
/// `nuc hook merge-adr-index`, where the configuration sets the shim's command or the command of
/// `nuc` for it; none where it sets neither (SEC-branch-driver-and-identity). The path
/// is quoted for the shell git runs the driver in.
pub fn own_merge_driver(root: &Path) -> Result<Vec<String>, String> {
    let drivers = merge_drivers(root)?;
    if !drivers
        .get(b"adr-index".as_slice())
        .is_some_and(|command| index_driver(command))
    {
        return Ok(Vec::new());
    }
    let exe = env::current_exe().map_err(|e| format!("the path of nuc is unknown: {e}"))?;
    let exe = exe.to_string_lossy().replace('\'', r"'\''");
    Ok(vec![format!(
        "merge.adr-index.driver='{exe}' hook merge-adr-index %O %A %B %S %X %Y"
    )])
}

/// How a tracked path under an active filter may differ from the index to a git that runs the
/// filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dirty {
    /// Its stat differs from the index, whatever its raw bytes.
    Changed,
    /// Its stat matches, but its modification time is no older than the index's, so git compares
    /// its content.
    Racy,
}

/// The first tracked path under an active filter that a git running the filter may read otherwise
/// than the index, and how. `diff-files` names the stat-dirty ones by their stat alone, under the
/// keys that keep it from running a filter on a racily clean entry it hashes; a racily clean one
/// it names only where the raw bytes differ, so each path's modification time is compared with the
/// index's in whole seconds, as git compares them where it does not compare finer, which errs
/// toward counting (SEC-repository-commands-neutralized-in-submodules).
pub fn dirty_filtered(root: &Path, filters: &Filters) -> Result<Option<(Vec<u8>, Dirty)>, String> {
    if filters.paths.is_empty() {
        return Ok(None);
    }
    let mut args: Vec<&str> = filters
        .keys
        .iter()
        .flat_map(|key| ["-c", key.as_str()])
        .collect();
    args.extend(["diff-files", "-z", "--name-only"]);
    let dirty = run_bytes(root, &args)?;
    let dirty: std::collections::BTreeSet<&[u8]> = dirty.split(|&b| b == 0).collect();
    let index = run(root, &["rev-parse", "--git-path", "index"])?;
    let index = mtime_secs(&root.join(index.trim_end_matches(['\n', '\r'])));
    for path in &filters.paths {
        if dirty.contains(path.as_slice()) {
            return Ok(Some((path.clone(), Dirty::Changed)));
        }
        let racy = match (
            relative_path(root, path).and_then(|p| mtime_secs(&p)),
            index,
        ) {
            (Some(file), Some(index)) => file >= index,
            (Some(_), None) => true,
            (None, _) => false,
        };
        if racy {
            return Ok(Some((path.clone(), Dirty::Racy)));
        }
    }
    Ok(None)
}

/// The first submodule the index records that is checked out, its directory holding a `.git`,
/// asked before any git looks into it: a status would ask the submodule's own, which runs its
/// filters (Q-7). One whose path the platform cannot spell counts as checked out, the side that
/// never passes.
pub fn checked_out_submodule(root: &Path) -> Result<Option<Vec<u8>>, String> {
    Ok(checked_out_submodules(root)?
        .into_iter()
        .next()
        .map(|(path, _)| path))
}

/// A submodule checked out: its path as the index records it, and its directory, none where the
/// platform cannot spell it.
pub type CheckedOut = (Vec<u8>, Option<PathBuf>);

/// Each submodule the index records that is checked out, its directory holding a `.git`, in the
/// index's order, with its directory; none where the platform cannot spell its path, which counts
/// as checked out, the side that never passes. Asked before any git looks into one.
pub fn checked_out_submodules(root: &Path) -> Result<Vec<CheckedOut>, String> {
    let staged = run_bytes(root, &["ls-files", "-z", "--stage"])?;
    let mut checked_out = Vec::new();
    // '<mode> <object> <stage>\t<path>\0' for each entry.
    for entry in staged.split(|&b| b == 0) {
        let Some(tab) = entry.iter().position(|&b| b == b'\t') else {
            continue;
        };
        if !entry.starts_with(b"160000 ") {
            continue;
        }
        let path = &entry[tab + 1..];
        let mut dot_git = path.to_vec();
        dot_git.extend(b"/.git");
        match relative_path(root, &dot_git) {
            None => checked_out.push((path.to_vec(), None)),
            Some(dot_git) if dot_git.exists() => {
                checked_out.push((path.to_vec(), relative_path(root, path)));
            }
            Some(_) => {}
        }
    }
    Ok(checked_out)
}

/// The modification time of the file at `path` in whole seconds since the epoch, of the link where
/// it is one, as git's `lstat` reads it; none where it has none.
fn mtime_secs(path: &Path) -> Option<u64> {
    let modified = std::fs::symlink_metadata(path).ok()?.modified().ok()?;
    modified
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|since| since.as_secs())
}

/// The path of the repository's file at `relative`, as git names it; none where the platform cannot
/// spell it.
pub fn relative_path(root: &Path, relative: &[u8]) -> Option<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Some(root.join(std::ffi::OsStr::from_bytes(relative)))
    }
    #[cfg(not(unix))]
    {
        std::str::from_utf8(relative)
            .ok()
            .map(|relative| root.join(relative))
    }
}

/// The standard output of git for `args` on `repo`, or why it could not be had.
pub fn run(repo: &Path, args: &[&str]) -> Result<String, String> {
    String::from_utf8(run_bytes(repo, args)?)
        .map_err(|_| format!("git {} wrote no UTF-8", args.join(" ")))
}

/// The standard output of git for `args` on `repo` as bytes, or why it could not be had.
pub fn run_bytes(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = command(repo, args)?
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    if !output.status.success() {
        return Err(failure(args, &output.stderr));
    }
    Ok(output.stdout)
}

/// The commits `git log <revisions>` lists on `repo`, the newest first, each as `<hash> <subject>`
/// with its short hash. The subjects come as UTF-8 whatever encoding the repository's
/// configuration asks for, so that a fixup's prefix reads as the template's check reads it.
pub fn subjects(repo: &Path, revisions: &[&str]) -> Result<Vec<String>, String> {
    let mut args = vec![
        "-c",
        "i18n.logOutputEncoding=UTF-8",
        "log",
        "-z",
        "--format=%h %s",
    ];
    args.extend(revisions);
    args.push("--");
    Ok(run_bytes(repo, &args)?
        .split(|&b| b == 0)
        .filter(|commit| !commit.is_empty())
        .map(|commit| String::from_utf8_lossy(commit).into_owned())
        .collect())
}

/// The git commands that show a diff, which the repository's own commands could otherwise produce
/// (SEC-repository-commands-neutralized-in-submodules).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diff {
    /// `git diff`.
    Diff,
    /// `git diff-tree`.
    DiffTree,
    /// `git log`, run with `-p` or `-G`.
    Log,
}

/// The flags every diff of nuc carries: without them, git would run the external diff and the
/// textconv drivers the repository's configuration names (Q-7).
const DIFF_GUARDS: &[&str] = &["--no-ext-diff", "--no-textconv"];

/// The arguments of a diff call: `-c` and each key of `config` before the command, so that one
/// that would run a filter driver is neutralized, the command, the guards, then `args`.
fn diff_args<'a>(config: &[&'a str], command: Diff, args: &[&'a str]) -> Vec<&'a str> {
    let mut all: Vec<&str> = config.iter().flat_map(|key| ["-c", key]).collect();
    all.push(match command {
        Diff::Diff => "diff",
        Diff::DiffTree => "diff-tree",
        Diff::Log => "log",
    });
    all.extend(DIFF_GUARDS);
    all.extend(args);
    all
}

/// The standard output of the diff `command` with `args` on `repo` as bytes, under the
/// configuration keys of `config`, or why it could not be had. Every diff, `diff-tree`, `log -p`,
/// and `log -G` of nuc starts here or at [`diff_status`], so that each carries the guards
/// (SEC-repository-commands-neutralized-in-submodules).
pub fn diff(repo: &Path, config: &[&str], command: Diff, args: &[&str]) -> Result<Vec<u8>, String> {
    run_bytes(repo, &diff_args(config, command, args))
}

/// The exit code of the diff `command` with `args` on `repo`, as `--quiet` answers whether there is
/// a difference, with the guards of [`diff`]; or why git could not be run or was ended by a signal.
pub fn diff_status(repo: &Path, command: Diff, args: &[&str]) -> Result<i32, String> {
    status_and_output(repo, &diff_args(&[], command, args)).map(|(code, _)| code)
}

/// The standard output of git for `args` on `repo` as bytes, the input written to its standard
/// input, as `--stdin` reads it; or why it could not be had.
pub fn run_bytes_with_input(repo: &Path, args: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
    with_input(command(repo, args)?, args, input)
}

/// The standard output of the git command `git`, its arguments `args`, the input written to its
/// standard input; or why it could not be had.
fn with_input(mut git: Command, args: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let unrun = |e: std::io::Error| {
        format!("git could not be run ({e}) — install git and put it on the PATH")
    };
    let mut child = git
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(unrun)?;
    let mut stdin = child.stdin.take().expect("the standard input is piped");
    let input = input.to_vec();
    // Written beside the read, so that neither side waits on a full pipe.
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let output = child.wait_with_output().map_err(unrun)?;
    let written = writer.join().expect("the writer of the input ends");
    if !output.status.success() {
        return Err(failure(args, &output.stderr));
    }
    written.map_err(|e| format!("git {} could not read its input: {e}", args.join(" ")))?;
    Ok(output.stdout)
}

/// The root of the working tree that contains `dir`.
pub fn toplevel(dir: &Path) -> Result<PathBuf, String> {
    // A refusal of the repository itself, as of a partial clone on an older git, says so alone.
    let out = run(dir, &["rev-parse", "--show-toplevel"]).map_err(|e| {
        if e.ends_with("not decided") {
            e
        } else {
            format!("{} is not inside a git working tree: {e}", dir.display())
        }
    })?;
    Ok(PathBuf::from(out.trim_end_matches(['\n', '\r'])))
}

/// The standard output of git for `args` on `repo` where it exits 0, none where it exits 1, as
/// `symbolic-ref -q` on a detached `HEAD` and `rev-parse -q --verify` on a missing ref do, or why
/// it could not be had.
pub fn probe(repo: &Path, args: &[&str]) -> Result<Option<String>, String> {
    let output = command(repo, args)?
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    match output.status.code() {
        Some(0) => String::from_utf8(output.stdout)
            .map(Some)
            .map_err(|_| format!("git {} wrote no UTF-8", args.join(" "))),
        Some(1) => Ok(None),
        _ => Err(failure(args, &output.stderr)),
    }
}

/// The exit code of git for `args` on `repo` and its standard output as bytes, whatever the code,
/// as for `git merge-file`, which exits with the count of its conflicts; or why git could not be
/// run or was ended by a signal.
pub fn status_and_output(repo: &Path, args: &[&str]) -> Result<(i32, Vec<u8>), String> {
    let output = command(repo, args)?
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    let code = output
        .status
        .code()
        .ok_or_else(|| format!("git {} was ended by a signal", args.join(" ")))?;
    Ok((code, output.stdout))
}

/// The candidates for main, in the order `main_merge_base` tries them: the remote's main first,
/// since a pull request merges into it and a local main may lag.
const MAINS: [&str; 2] = ["origin/main", "main"];

/// The merge base of the head with the first of the mains that exists and has one, as
/// `main_merge_base` of the template's `scripts/lib/git.sh` finds it.
pub fn main_merge_base(root: &Path, head: &str) -> Result<Option<String>, String> {
    for main in MAINS {
        let commit = format!("{main}^{{commit}}");
        if probe(root, &["rev-parse", "-q", "--verify", &commit])?.is_none() {
            continue;
        }
        // merge-base exits 1 where there is none, and 128 on a head that does not resolve: the
        // bash tries the next main either way.
        let (code, out) = status_and_output(root, &["merge-base", main, head])?;
        if code == 0 {
            let base = String::from_utf8_lossy(&out).trim_end().to_owned();
            return Ok(Some(base));
        }
    }
    Ok(None)
}

/// Why a git call failed, from what git wrote on its standard error.
fn failure(args: &[&str], stderr: &[u8]) -> String {
    let stderr = String::from_utf8_lossy(stderr);
    format!("git {} failed: {}", args.join(" "), stderr.trim())
}

/// The blob at the path in the revision, as `git show <rev>:<path>` shows it: none where the
/// revision's tree has no such path or the path names no blob, such as a directory or a submodule;
/// not decided where it names a blob the repository lacks, as a partial clone does, since nuc
/// fetches none (SEC-git-transport-on-users-route).
pub fn blob_at(repo: &Path, rev: &str, path: &str) -> Result<Option<Vec<u8>>, String> {
    blob_of_mode(repo, rev, path, |_| true)
}

/// The blob at the path in the revision as [`blob_at`] reads it, where it is a regular file there,
/// of mode 100644 or 100755; none where it is not, a symbolic link among them.
pub fn file_at(repo: &Path, rev: &str, path: &str) -> Result<Option<Vec<u8>>, String> {
    blob_of_mode(repo, rev, path, |mode| {
        mode == b"100644" || mode == b"100755"
    })
}

/// The blob at the path in the revision as [`blob_at`] reads it, where its mode is one `mode`
/// takes.
fn blob_of_mode(
    repo: &Path,
    rev: &str,
    path: &str,
    mode: impl Fn(&[u8]) -> bool,
) -> Result<Option<Vec<u8>>, String> {
    let entry = run_bytes(repo, &["ls-tree", "-z", "--full-tree", rev, "--", path])?;
    // '<mode> <type> <object>\t<path>\0', the one entry the path names.
    let entry = entry.split(|&b| b == 0).next().unwrap_or_default();
    let head = entry.split(|&b| b == b'\t').next().unwrap_or_default();
    let fields: Vec<&[u8]> = head.split(|&b| b == b' ').collect();
    let [entry_mode, kind, object] = fields.as_slice() else {
        return Ok(None);
    };
    if *kind != b"blob" || !mode(entry_mode) {
        return Ok(None);
    }
    let object = String::from_utf8_lossy(object).into_owned();
    let (code, _) = status_and_output(repo, &["cat-file", "-e", &object])?;
    if code != 0 {
        return Err(format!(
            "{rev}:{path}: the object {object} is not in the repository, as in a partial clone, and \
             nuc fetches none — fetch it first — not decided"
        ));
    }
    run_bytes(repo, &["cat-file", "blob", &object]).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The name and the address of an identity `git var` tells, its date past them; none for a
    /// line without the address.
    /// Verifies: SEC-branch-driver-and-identity
    #[test]
    fn an_identity_splits_into_its_name_and_address() {
        assert_eq!(
            split_ident("System Person <system@example.invalid> 1767000000 +0100\n"),
            Some(("System Person", "system@example.invalid"))
        );
        assert_eq!(split_ident("no address 1767000000 +0100"), None);
    }

    /// Only `commit-tree` and `rebase`, past the options of git, take the identity.
    /// Verifies: SEC-branch-driver-and-identity
    #[test]
    fn only_the_calls_that_write_commits_take_the_identity() {
        assert_eq!(
            commit_writer(&["commit-tree", "HEAD^{tree}"]),
            Some(Writer::CommitTree)
        );
        assert_eq!(
            commit_writer(&[
                "-c",
                "submodule.recurse=false",
                "--attr-source=abc",
                "rebase",
                "-q",
                "origin/main"
            ]),
            Some(Writer::Rebase)
        );
        for args in [
            &["-c", "rebase", "log"][..],
            &["var", "GIT_COMMITTER_IDENT"],
            &["update-ref", "HEAD", "abc"],
            &["-c", "rebase.backend=merge", "--no-lazy-fetch"],
        ] {
            assert_eq!(commit_writer(args), None, "{args:?}");
        }
    }

    /// A rebase takes the committer alone, `commit-tree` the author too, and a call on another
    /// repository than the one read takes none.
    /// Verifies: SEC-branch-driver-and-identity
    #[test]
    fn a_rebase_never_takes_the_author() {
        let repo = Path::new("/nonexistent/identity-repo");
        *IDENTITY
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Identity {
            repo: repo.to_path_buf(),
            committer: vec!["committer.name=C".to_owned()],
            author: vec!["author.name=A".to_owned()],
        });
        assert_eq!(identity_keys(repo, Writer::Rebase), ["committer.name=C"]);
        assert_eq!(
            identity_keys(repo, Writer::CommitTree),
            ["committer.name=C", "author.name=A"]
        );
        assert!(identity_keys(Path::new("/elsewhere"), Writer::CommitTree).is_empty());
    }

    /// The diff drivers of the output of `git config -z --get-regexp '^diff\.'`.
    fn diff_drivers_of(config: &[u8]) -> DiffDrivers {
        diff_drivers(&config_entries(config, false))
    }

    #[test]
    fn the_drivers_read_as_git_writes_them() {
        let config = config_entries(b"filter.lfs.clean\ngit-lfs clean\0filter.a.b.process\nx\0filter.off.clean\n\0filter.req.required\ntrue\0", false);
        let drivers = filter_drivers(&config, READS);
        let names = |set: &BTreeSet<Vec<u8>>| {
            set.iter()
                .map(|n| String::from_utf8_lossy(n).into_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&drivers), ["a.b", "lfs"]);
    }

    #[test]
    fn a_driver_that_only_smudges_counts_for_a_step_that_writes_alone() {
        let config = config_entries(b"filter.s.smudge\ncat\0filter.c.clean\ncat\0", false);
        let names = |commands| {
            filter_drivers(&config, commands)
                .into_iter()
                .collect::<Vec<_>>()
        };
        assert_eq!(names(READS), [b"c".to_vec()]);
        assert_eq!(names(WRITES), [b"c".to_vec(), b"s".to_vec()]);
    }

    #[test]
    fn the_diff_drivers_are_the_repository_s() {
        let config = b"diff.bait.textconv\nconv\0diff.empty.textconv\n\0diff.cmd.command\nx\0diff.submodule\nshort\0diff.x.xfuncname\n^f\0";
        let drivers = diff_drivers_of(config);
        assert_eq!(
            drivers.textconv,
            BTreeSet::from([b"bait".to_vec(), b"empty".to_vec()])
        );
        assert_eq!(drivers.command, BTreeSet::from([b"cmd".to_vec()]));
        assert!(!drivers.external && !drivers.submodule);
        let drivers =
            diff_drivers_of(b"diff.submodule\nlog\0diff.external\n\0diff.submodule\nshort\0");
        assert!(drivers.external && drivers.submodule && drivers.any());
        assert!(!diff_drivers_of(b"diff.submodule\nshort\0").any());
    }

    #[test]
    fn an_entry_is_read_whole_by_its_nuls() {
        let entries = config_entries(
            b"local\0url.a b.insteadof\nx y\0global\0remote.o.promisor\0command\0k\nmulti\nline\0",
            true,
        );
        let entry = |scope: &str, key: &[u8], value: Option<&[u8]>| Entry {
            scope: scope.to_owned(),
            key: key.to_vec(),
            value: value.map(<[u8]>::to_vec),
        };
        assert_eq!(
            entries,
            [
                entry("local", b"url.a b.insteadof", Some(b"x y")),
                entry("global", b"remote.o.promisor", None),
                entry("command", b"k", Some(b"multi\nline")),
            ]
        );
        let names = config_entries(b"hook.a b.command\0hook.c.command\0", false);
        assert_eq!(names[0].key, b"hook.a b.command");
        assert_eq!(names[1].text(), b"");
        assert!(config_entries(b"", true).is_empty());
    }

    #[test]
    fn the_attributes_are_read_by_threes() {
        let told = attributes(b"a b\0filter\0set\0c\nd\0diff\0x\0");
        assert_eq!(
            told,
            [
                Attribute {
                    path: b"a b",
                    name: b"filter",
                    value: b"set"
                },
                Attribute {
                    path: b"c\nd",
                    name: b"diff",
                    value: b"x"
                },
            ]
        );
        assert!(attributes(b"").is_empty());
    }

    /// The entries `config_entries` reads from the output given, unscoped.
    fn read(config: &[u8]) -> Vec<Entry> {
        config_entries(config, false)
    }

    #[test]
    fn a_merge_driver_is_decided_by_its_last_entry_with_a_value() {
        let commands = merge_commands(&read(
            b"merge.a.driver\nrun-a\0merge.a.driver\0merge.b.driver\nrun-b\0merge.b.driver\n\0",
        ));
        assert_eq!(
            commands.into_iter().collect::<Vec<_>>(),
            [(b"a".to_vec(), b"run-a".to_vec())]
        );
    }

    #[test]
    fn an_attribute_the_environment_changes_counts_where_a_driver_with_a_command_is_named() {
        let ours_told = attributes(b"f\0filter\0unspecified\0d\0diff\0unspecified\0");
        let theirs_told = attributes(b"f\0filter\0x\0d\0diff\0y\0");
        let differs = |theirs: &[u8]| {
            differently_attributed(&[], &ours_told, &read(theirs), &theirs_told)
                .map(|path| String::from_utf8_lossy(&path).into_owned())
        };
        assert_eq!(differs(b"filter.x.smudge\ncat\0"), None);
        assert_eq!(differs(b"filter.x.clean\ncat\0").as_deref(), Some("f"));
        assert_eq!(differs(b"filter.x.process\n\0").as_deref(), Some("f"));
        assert_eq!(differs(b"diff.y.command\ncat\0").as_deref(), Some("d"));
        assert_eq!(differs(b"diff.y.textconv\ncat\0").as_deref(), Some("d"));
        assert_eq!(differs(b"diff.y.xfuncname\nx\0"), None);
        // Our side's driver counts too, by our side's value.
        let ours = read(b"filter.unspecified.clean\ncat\0");
        assert!(differently_attributed(&ours, &ours_told, &[], &theirs_told).is_some());
    }

    #[test]
    fn the_environment_changes_a_driver_by_its_key_and_its_value() {
        let ours = read(b"filter.lfs.clean\ncat\0user.name\nx\0");
        let key = |pair: Option<(Vec<u8>, bool)>| {
            pair.map(|(key, added)| (String::from_utf8_lossy(&key).into_owned(), added))
        };
        assert_eq!(key(changed_driver(&ours, &ours)), None);
        assert_eq!(
            key(changed_driver(
                &ours,
                &read(b"filter.lfs.clean\nrun\0user.name\nx\0")
            )),
            Some(("filter.lfs.clean".to_owned(), true))
        );
        assert_eq!(
            key(changed_driver(&ours, &read(b"user.name\nx\0"))),
            Some(("filter.lfs.clean".to_owned(), false))
        );
        assert_eq!(
            key(changed_driver(
                &ours,
                &read(b"filter.lfs.clean\ncat\0user.name\ny\0")
            )),
            None
        );
        // A diff driver taken away changes no answer: nuc's diffs run none.
        assert_eq!(
            key(changed_driver(&read(b"diff.x.textconv\ncat\0"), &[])),
            None
        );
    }

    #[test]
    fn a_promisor_remote_is_read_by_its_whole_key_and_value() {
        assert!(!names_promisor(&read(b"remote.a b.promisor\nfalse\0")));
        assert!(names_promisor(&read(b"remote.a b.promisor\ntrue\0")));
        assert!(names_promisor(&read(b"remote.o.promisor\0")));
        assert!(names_promisor(&read(b"extensions.partialclone\nfalse\0")));
        assert!(!names_promisor(&[]));
    }

    #[test]
    fn the_vcs_of_a_remote_whose_name_holds_a_space_is_refused_from_any_scope() {
        let keys = |config: &[u8]| -> Vec<(String, String)> {
            config_entries(config, true)
                .into_iter()
                .map(|entry| {
                    (
                        entry.scope,
                        String::from_utf8_lossy(&entry.key).into_owned(),
                    )
                })
                .collect()
        };
        let global = keys(b"global\0remote.a b.vcs\ncanary\0");
        let why = directed(&global, "a b").expect("refused");
        assert!(
            why.starts_with("remote.a b.vcs: the global configuration"),
            "{why}"
        );
        assert_eq!(directed(&global, "a"), None);
        let local = keys(b"local\0url.a b.insteadof\nx\0");
        assert!(
            directed(&local, "origin").is_some_and(|why| why.starts_with("url.a b.insteadof:"))
        );
    }
}
