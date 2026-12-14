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

/// The scope and the key of each entry of the configuration whose key `pattern` matches, as
/// `git config --show-scope --get-regexp` lists them, the key lower-cased.
fn scoped_keys(repo: &Path, pattern: &str) -> Result<Vec<(String, String)>, String> {
    // `<scope> TAB <key> SP <value>` for each key; none, and exit 1, where none is set.
    let (code, out) =
        status_and_output(repo, &["config", "--show-scope", "--get-regexp", pattern])?;
    if code > 1 {
        return Err("git config --get-regexp failed".to_owned());
    }
    Ok(String::from_utf8_lossy(&out)
        .lines()
        .map(|line| {
            let (scope, rest) = line.split_once('\t').unwrap_or(("", line));
            let key = rest.split(' ').next().unwrap_or_default();
            (scope.to_owned(), key.to_owned())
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
    for (scope, key) in scoped_keys(repo, TRANSPORT_KEYS)? {
        if own_scope(&scope) || key == format!("remote.{remote}.vcs") {
            return Ok(Err(format!(
                "{key}: the {scope} configuration names a command, a rewrite, or a route of the \
                 transport, which nuc does not take; only the system and global configuration's \
                 stay in effect"
            )));
        }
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
    // `<key> LF <value> NUL` for each key, the key alone where it has no value; none, and exit 1,
    // where none is set. A base may hold a space, so the entries are read by their NULs.
    let (code, out) = status_and_output(
        repo,
        &["config", "-z", "--get-regexp", r"^url\..*\.pushinsteadof$"],
    )?;
    if code > 1 {
        return Err("git config --get-regexp failed".to_owned());
    }
    for entry in out.split(|&b| b == 0).filter(|entry| !entry.is_empty()) {
        let entry = String::from_utf8_lossy(entry);
        // An empty prefix, or none, is the start of every URL, as git matches it.
        let (key, prefix) = entry.split_once('\n').unwrap_or((&entry, ""));
        if remote.starts_with(prefix) {
            return Ok(Some(format!(
                "{key}: rewrites the push to '{remote}', which nuc does not follow"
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
    for key in output.stdout.split(|&b| b == 0) {
        let Some(name) = key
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

/// Whether the git on the `PATH` knows `--no-lazy-fetch`.
fn blocks_lazy_fetch() -> Result<bool, String> {
    Ok(version()? >= NO_LAZY_FETCH)
}

/// The first release of git whose `--attr-source` a rebase runs under: 2.41.0 brought the option,
/// and 2.43.0 the fix of merge-ort under it.
const ATTR_SOURCE: (u64, u64, u64) = (2, 43, 0);

/// Why the git on the `PATH` cannot have a step of `nuc branch` read its attributes from one
/// commit: a git before [`ATTR_SOURCE`]. None where it can (SEC-branch-merges-through-own-driver).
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
/// lacks it (SEC-branch-merges-through-own-driver).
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

/// The filter drivers a step of `nuc branch` may run as it writes or hashes a file: those any
/// entry of the configuration gives a `clean`, `smudge`, or `process` command that is not empty.
fn writing_filters(root: &Path) -> Result<std::collections::BTreeSet<Vec<u8>>, String> {
    // `<key> LF <value> NUL` for each key; none, and exit 1, where the configuration has none.
    let (code, config) = status_and_output(root, &["config", "-z", "--get-regexp", r"^filter\."])?;
    if code > 1 {
        return Err("git config --get-regexp failed".to_owned());
    }
    let mut active = std::collections::BTreeSet::new();
    for entry in config.split(|&b| b == 0).filter(|e| !e.is_empty()) {
        let Some(at) = entry.iter().position(|&b| b == b'\n') else {
            continue;
        };
        let (key, value) = (&entry[..at], &entry[at + 1..]);
        let Some(rest) = key.strip_prefix(b"filter.") else {
            continue;
        };
        let Some(dot) = rest.iter().rposition(|&b| b == b'.') else {
            continue;
        };
        let (name, variable) = (&rest[..dot], &rest[dot + 1..]);
        if matches!(variable, b"clean" | b"smudge" | b"process") && !value.is_empty() {
            active.insert(name.to_vec());
        }
    }
    Ok(active)
}

/// The keys a step of `nuc branch` sets so that no filter driver runs, each emptied and not
/// required: a path the checks before it found under none may still be one only the step names,
/// such as the path merge-ort moves a side of a conflict to (Q-7). A driver whose name holds a
/// `=`, which `-c` would split there, or is no UTF-8, is not decided.
pub fn quiet_filters(root: &Path) -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    for name in writing_filters(root)? {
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
            "--get-regexp",
            r"^(extensions\.partialclone|remote\..*\.promisor)$",
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("git could not be run ({e}) — install git and put it on the PATH"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let promisor = text.lines().any(|line| {
        let (key, value) = line.split_once(' ').unwrap_or((line, ""));
        key == "extensions.partialclone" || value.trim() != "false"
    });
    if promisor {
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
    let mut seen = ours.clone();
    for (key, value) in &theirs {
        if let Some(at) = seen
            .iter()
            .position(|entry| entry == &(key.clone(), value.clone()))
        {
            seen.remove(at);
            continue;
        }
        if names_driver(key) {
            return Ok(Some(format!(
                "{}: configured by {names} in the environment, which the bash's git reads and \
                 nuc's does not",
                String::from_utf8_lossy(key)
            )));
        }
    }
    // A filter nuc's git sees that the caller's variables take away: the bash's git hashes raw
    // where nuc's runs the filter. A diff driver taken away changes no answer, since nuc's diffs
    // run none.
    if let Some((key, _)) = seen
        .iter()
        .find(|(key, _)| key.starts_with(b"filter.") && names_driver(key))
    {
        return Ok(Some(format!(
            "{}: taken away by {names} in the environment, which the bash's git reads and nuc's \
             does not",
            String::from_utf8_lossy(key)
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

/// Entries of git's configuration, `(key, value)` in the order git lists them.
type Entries = Vec<(Vec<u8>, Vec<u8>)>;

/// Whether a configuration key names a command git runs on a diff, a filtered file, or a hash of
/// the working tree, as git writes the key, its section and variable in lower case.
fn names_driver(key: &[u8]) -> bool {
    if key.starts_with(b"filter.") || key == b"diff.external" || key == b"diff.submodule" {
        return true;
    }
    key.starts_with(b"diff.") && (key.ends_with(b".textconv") || key.ends_with(b".command"))
}

/// The entries of git's configuration that name a filter or a diff driver, `(key, value)` in
/// the order git lists them, read under the cleared environment and the variables of `carried`;
/// none where git cannot read it.
fn configured(
    repo: &Path,
    carried: &[(std::ffi::OsString, std::ffi::OsString)],
) -> Result<Option<Entries>, String> {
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
    // `<key> LF <value> NUL` an entry.
    let entries = output
        .stdout
        .split(|&b| b == 0)
        .filter(|entry| !entry.is_empty())
        .map(|entry| match entry.iter().position(|&b| b == b'\n') {
            Some(at) => (entry[..at].to_vec(), entry[at + 1..].to_vec()),
            None => (entry.to_vec(), Vec::new()),
        })
        .collect();
    Ok(Some(entries))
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
    ours_config: &Entries,
    theirs: &Entries,
    tracked: &[u8],
) -> Result<Option<Vec<u8>>, String> {
    if tracked.is_empty() {
        return Ok(None);
    }
    let attributes = |carried: &[(std::ffi::OsString, std::ffi::OsString)]| {
        let mut git = bare(repo, blocks_lazy_fetch()?);
        git.envs(carried.iter().map(|(name, value)| (name, value)));
        let args = ["check-attr", "-z", "--stdin", "filter", "diff"];
        git.args(args);
        with_input(git, &args, tracked)
    };
    let ours = attributes(&[])?;
    let theirs_attributes = attributes(carried)?;
    // `<path> NUL <attribute> NUL <value> NUL` for each path and attribute, in the order given.
    let ours: Vec<&[u8]> = ours.split(|&b| b == 0).collect();
    let mine: Vec<&[u8]> = theirs_attributes.split(|&b| b == 0).collect();
    for (our, their) in ours.chunks(3).zip(mine.chunks(3)) {
        let ([_, _, our_value], [path, attribute, value]) = (our, their) else {
            continue;
        };
        if our_value == value {
            continue;
        }
        let variables: &[&[u8]] = match *attribute {
            b"filter" => &[b"clean", b"process"],
            b"diff" => &[b"textconv", b"command"],
            _ => continue,
        };
        let names = |config: &Entries, value: &[u8]| {
            config.iter().any(|(key, _)| {
                variables
                    .iter()
                    .any(|variable| *key == [&attribute[..], b".", value, b".", variable].concat())
            })
        };
        if names(theirs, value) || names(ours_config, our_value) {
            return Ok(Some(path.to_vec()));
        }
    }
    Ok(None)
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
/// decided: the inner error names it. `check-attr` prints `set` both for a bare `filter`, which
/// names no driver, and for a driver named `set`, so such a path counts as under a filter only
/// where a driver of that name is active, the side that never passes.
pub fn filters(root: &Path) -> Result<Result<Filters, String>, String> {
    let mut filters = Filters::default();
    let active = active_filters(root)?;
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
    // `<path> NUL filter NUL <value> NUL` for each path.
    let fields: Vec<&[u8]> = attrs.split(|&b| b == 0).collect();
    for entry in fields.chunks(3) {
        let [path, _, value] = entry else {
            continue;
        };
        if active.contains(*value) {
            filters.paths.insert(path.to_vec());
        }
    }
    Ok(Ok(filters))
}

/// The filter drivers git may run: those any entry of the configuration gives a `clean` or
/// `process` command that is not empty.
fn active_filters(root: &Path) -> Result<std::collections::BTreeSet<Vec<u8>>, String> {
    // `<key> LF <value> NUL` for each key; none, and exit 1, where the configuration has none.
    let (code, config) = status_and_output(root, &["config", "-z", "--get-regexp", r"^filter\."])?;
    if code > 1 {
        return Err("git config --get-regexp failed".to_owned());
    }
    Ok(crate::sense::plain_rules::filter_drivers(&config))
}

/// Not decided where one of `paths`, tracked or not, is under an active filter, whose driver git
/// would run to hash it: a check that hashes a file of the working tree to compare its blob is not
/// decided there (SEC-repository-commands-neutralized-in-submodules). Asked before any hash. As for
/// [`filters`], a value `set` counts where a driver of that name is active.
pub fn refuse_filtered_hash(root: &Path, paths: &[&str]) -> Result<(), String> {
    let active = active_filters(root)?;
    if active.is_empty() || paths.is_empty() {
        return Ok(());
    }
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    let attrs = run_bytes_with_input(root, &["check-attr", "-z", "--stdin", "filter"], &input)?;
    // `<path> NUL filter NUL <value> NUL` for each path.
    let fields: Vec<&[u8]> = attrs.split(|&b| b == 0).collect();
    for entry in fields.chunks(3) {
        if let [path, _, value] = entry
            && active.contains(*value)
        {
            return Err(format!(
                "{}: its attributes name a filter, whose driver git would run to hash it — not \
                 decided",
                String::from_utf8_lossy(path)
            ));
        }
    }
    Ok(())
}

/// The first of `paths`, each ended by a NUL, under a filter git may run on it; none where no path
/// is. Where `source` names a tree-ish, by its attributes, as `git check-attr --source` reads them,
/// for a step that writes: a driver with a `clean`, `smudge`, or `process` command counts. Without
/// one, by the attributes of the working tree, for the status that hashes: a driver with a `clean`
/// or `process` command counts, as [`active_filters`] reads them. As for [`filters`], a value
/// `set` counts where a driver of that name is active.
pub fn first_filtered(
    root: &Path,
    paths: &[u8],
    source: Option<&str>,
) -> Result<Option<Vec<u8>>, String> {
    let active = if source.is_some() {
        writing_filters(root)?
    } else {
        active_filters(root)?
    };
    if active.is_empty() || paths.is_empty() {
        return Ok(None);
    }
    let mut args = vec!["check-attr", "-z", "--stdin"];
    if let Some(source) = source {
        args.extend(["--source", source]);
    }
    args.push("filter");
    let attrs = run_bytes_with_input(root, &args, paths)?;
    // `<path> NUL filter NUL <value> NUL` for each path.
    let fields: Vec<&[u8]> = attrs.split(|&b| b == 0).collect();
    Ok(fields.chunks(3).find_map(|entry| match entry {
        [path, _, value] if active.contains(*value) => Some(path.to_vec()),
        _ => None,
    }))
}

/// The command the template's contributing guide sets for the ADR-index merge driver
/// (SEC-branch-merges-through-own-driver).
pub const TEMPLATE_MERGE_DRIVER: &str = ".githooks/merge-adr-index %O %A %B %S %X %Y";

/// The merge drivers the configuration gives a command, by name, with the command.
fn merge_drivers(root: &Path) -> Result<std::collections::BTreeMap<Vec<u8>, Vec<u8>>, String> {
    // `<key> LF <value> NUL` for each key; none, and exit 1, where the configuration has none.
    let (code, config) = status_and_output(
        root,
        &["config", "-z", "--get-regexp", r"^merge\..*\.driver$"],
    )?;
    if code > 1 {
        return Err("git config --get-regexp failed".to_owned());
    }
    let mut drivers = std::collections::BTreeMap::new();
    for entry in config.split(|&b| b == 0) {
        let Some(newline) = entry.iter().position(|&b| b == b'\n') else {
            continue;
        };
        let (key, command) = (&entry[..newline], &entry[newline + 1..]);
        let name = key
            .strip_prefix(b"merge.")
            .and_then(|rest| rest.strip_suffix(b".driver"));
        match name {
            Some(name) if !command.is_empty() => {
                drivers.insert(name.to_vec(), command.to_vec());
            }
            // The last entry of a name decides, an empty one included.
            Some(name) => {
                drivers.remove(name);
            }
            None => {}
        }
    }
    Ok(drivers)
}

/// Why one of `paths`, each ended by a NUL, would run a merge driver of the configuration that is
/// not the template's ADR-index driver, by the attributes of the working tree or of each tree-ish
/// of `sources`; none where none would (SEC-branch-merges-through-own-driver). A path whose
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
        // `<path> NUL merge NUL <value> NUL` for each path.
        let fields: Vec<&[u8]> = attrs.split(|&b| b == 0).collect();
        for entry in fields.chunks(3) {
            let [path, _, value] = entry else {
                continue;
            };
            let value = match (*value, &default) {
                (b"unspecified", Some(default)) => default.as_slice(),
                (value, _) => value,
            };
            let Some(command) = drivers.get(value) else {
                continue;
            };
            if value == b"adr-index" && command.as_slice() == TEMPLATE_MERGE_DRIVER.as_bytes() {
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
/// `nuc hook merge-adr-index`, where the configuration sets the template's command for it; none
/// where it does not (SEC-branch-merges-through-own-driver). The path is quoted for the shell git
/// runs the driver in.
pub fn own_merge_driver(root: &Path) -> Result<Vec<String>, String> {
    let drivers = merge_drivers(root)?;
    if drivers.get(b"adr-index".as_slice()).map(Vec::as_slice)
        != Some(TEMPLATE_MERGE_DRIVER.as_bytes())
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
/// and `log -G` of nuc starts here, so that each carries the guards
/// (SEC-repository-commands-neutralized-in-submodules).
pub fn diff(repo: &Path, config: &[&str], command: Diff, args: &[&str]) -> Result<Vec<u8>, String> {
    run_bytes(repo, &diff_args(config, command, args))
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
    let entry = run_bytes(repo, &["ls-tree", "-z", "--full-tree", rev, "--", path])?;
    // '<mode> <type> <object>\t<path>\0', the one entry the path names.
    let entry = entry.split(|&b| b == 0).next().unwrap_or_default();
    let head = entry.split(|&b| b == b'\t').next().unwrap_or_default();
    let fields: Vec<&[u8]> = head.split(|&b| b == b' ').collect();
    let [_, kind, object] = fields.as_slice() else {
        return Ok(None);
    };
    if *kind != b"blob" {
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
