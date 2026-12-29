//! `nuc.toml`: the minimum version of `nuc` a project requires, the rule IDs it turns on
//! (API-toml-minimum-rules-workflows), and the checks it declares for `nuc gate`
//! (API-command-line-explains-clauses, SEC-gate-jobs-split-declared-checks).
//!
//! The file is a subset of TOML, read without a TOML crate: comments, blank lines, the keys
//! `minimum`, a string `"X.Y.Z"`, `rules`, an array of strings that may span lines, and
//! `not_gates`, an array of the same form (API-toml-minimum-rules-workflows), and after them the
//! `[[check]]` tables, each with a `label`, a string, and a `run`, an array of strings, and
//! optionally `files`, an array of git pathspecs, and `sensor` and `alone`, each `true` or
//! `false` (API-command-line-explains-clauses §9), and before or after them one table `[lanes]`,
//! with the keys `routine` and `risky`, each an array of git pathspecs (§10).
//! Anything else is unreadable, so that a file `nuc` does not understand never passes (Q-1).

use std::fmt;

use crate::hook::{self, HookRule};
use crate::rules::{self, Rule};

/// How to install or update `nuc`, named in every refusal that a newer `nuc` would resolve.
pub const INSTALL: &str = "install or update nuc from https://github.com/hivevm/nuc-tools/releases";

/// A version `X.Y.Z`, ordered by its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64, pub u64, pub u64);

impl Version {
    /// The version in `text`, three dot-separated numbers and nothing else.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|part| {
            (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse().ok())
                .flatten()
        });
        let version = Self(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// What `nuc.toml` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub minimum: Version,
    /// The minimum as the file writes it between its quotes, which a message quotes as written.
    pub minimum_text: String,
    pub rules: Vec<String>,
    /// The workflows that are no gate, by their paths, in the file's order; empty without the key
    /// (API-toml-minimum-rules-workflows §11).
    pub not_gates: Vec<String>,
    /// The checks the file declares, in its order.
    pub checks: Vec<Declared>,
    /// The paths of the lanes under `[lanes]`, none without the table.
    pub lanes: Lanes,
}

/// The pathspecs of the table `[lanes]`, each key as written and none where it is absent
/// (API-command-line-explains-clauses §12). Which lane they call for, `nuc branch ready` decides
/// (API-ready-judges-base-and-main §B4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lanes {
    pub routine: Vec<String>,
    pub risky: Vec<String>,
}

/// The first release of `nuc` that reads the `[[check]]` tables: a file with one names it in
/// `minimum` at least, so that an older `nuc` refuses it as too old before it meets a table
/// (API-command-line-explains-clauses).
pub const TABLES_SINCE: Version = Version(0, 3, 0);

/// The first release of `nuc` that reads the optional keys of a `[[check]]` table: a file whose
/// table holds one names it in `minimum` at least (API-command-line-explains-clauses §9).
pub const KEYS_SINCE: Version = Version(0, 14, 0);

/// The first release of `nuc` that reads the table `[lanes]`: a file with it names it in
/// `minimum` at least (API-command-line-explains-clauses §12).
pub const LANES_SINCE: Version = Version(0, 16, 0);

/// A check `nuc.toml` declares: its label, the program, and its arguments, as the table's `run`
/// names them, the pathspecs of its `files`, none without the key, whether it is a sensor or runs
/// alone, each false without its key, and the line of its
/// `[[check]]`. `nuc` refused every program and argument SEC-gate-jobs-split-declared-checks §3 and
/// §8 refuse before it returns one; a pathspec is no argument, and §9 leaves it as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub line: usize,
    pub label: String,
    pub program: String,
    pub args: Vec<String>,
    pub files: Vec<String>,
    /// Whether `nuc gate` shows the check as a sensor; its exit decides all the same.
    pub sensor: bool,
    /// Whether `nuc gate` runs the check alone, after every other check has ended.
    pub alone: bool,
}

impl Declared {
    /// The program and its arguments, the words a step's `run` holds to match the check.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.program.as_str()).chain(self.args.iter().map(String::as_str))
    }
}

/// Whether the character stands in a word no POSIX shell reads specially: an ASCII letter or
/// digit, or one of `._-/=:,+@%`. A declared argument holds these alone, and so does a word of a
/// `run` that matches it (SEC-gate-jobs-split-declared-checks §8).
pub fn is_plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || "._-/=:,+@%".contains(c)
}

/// The ID in the key every refusal of `nuc.toml` ends in, `[config/toml:<reason>]`; it names no
/// rule, so no `nuc.toml` turns it off (API-toml-minimum-rules-workflows).
pub const KEY: &str = "config/toml";

/// The refusal of a `nuc.toml` that cannot be read at all, such as one that is no UTF-8 text or no
/// file: `why` and the key of an unreadable file (API-toml-minimum-rules-workflows).
pub fn unreadable(why: String) -> String {
    format!("{why} [{KEY}:{}]", Refusal::REASONS[1])
}

/// Why `nuc` refuses to check with a `nuc.toml`; each is a run that could not decide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The file is not there.
    Missing,
    /// The file cannot be read as the subset this `nuc` knows, with the line and the reason.
    Unreadable(usize, &'static str),
    /// The project requires a newer `nuc` than the one running.
    TooOld { minimum: Version, running: Version },
    /// The file turns on a rule this `nuc` does not know.
    UnknownRule(String),
    /// A `[[check]]` table this `nuc` does not read, with its line, why, and whether a newer `nuc`
    /// may read it: a key it does not know may be a newer one's, while an empty `run` or a program
    /// that names a path makes the file wrong. Its reason is the unreadable file's
    /// (API-command-line-explains-clauses).
    Check(usize, String, bool),
}

impl Refusal {
    /// The reason of each refusal's key, in the order of the variants; each stays once released.
    pub const REASONS: [&'static str; 4] = ["missing", "unreadable", "old", "unknown"];

    /// The reason in this refusal's key.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Missing => Self::REASONS[0],
            Self::Unreadable(..) | Self::Check(..) => Self::REASONS[1],
            Self::TooOld { .. } => Self::REASONS[2],
            Self::UnknownRule(_) => Self::REASONS[3],
        }
    }

    /// The message before the key, for a refusal that ends in a key of its own.
    pub fn text(&self) -> String {
        struct Text<'a>(&'a Refusal);
        impl fmt::Display for Text<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.message(f)
            }
        }
        Text(self).to_string()
    }

    /// The message before the key.
    fn message(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => write!(
                f,
                "nuc.toml: not found at the root of the repository — the template release ships it; take \
                 it up, or {INSTALL} if this one predates it"
            ),
            Self::Unreadable(line, why) => write!(
                f,
                "nuc.toml:{line}: unreadable — {why}; a newer nuc may read it: {INSTALL}"
            ),
            Self::TooOld { minimum, running } => write!(
                f,
                "nuc.toml: requires nuc {minimum} or later, this is {running} — {INSTALL}"
            ),
            Self::UnknownRule(id) => write!(
                f,
                "nuc.toml: turns on the rule '{id}', which this nuc does not know — {INSTALL}"
            ),
            Self::Check(line, why, false) => write!(f, "nuc.toml:{line}: unreadable — {why}"),
            Self::Check(line, why, true) => write!(
                f,
                "nuc.toml:{line}: unreadable — {why}; a newer nuc may read it: {INSTALL}"
            ),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message(f)?;
        write!(f, " [{KEY}:{}]", self.reason())
    }
}

/// The rules of `all` that the configuration in `text` turns on, in the order of `all`, for a `nuc`
/// of version `running`; a rule not listed stays off. It refuses as [`load`] and then [`known`]
/// refuse, so no caller turns on less than the file names (API-toml-minimum-rules-workflows).
pub fn turned_on<'a, R: Named>(
    text: &str,
    running: Version,
    all: &'a [R],
) -> Result<Vec<&'a R>, Refusal> {
    Ok(select(&read(text, running)?, all))
}

/// The configuration in `text` for a `nuc` of version `running`, refused as [`load`] and then
/// [`known`] refuse.
pub fn read(text: &str, running: Version) -> Result<Config, Refusal> {
    let config = load(text, running)?;
    known(&config)?;
    Ok(config)
}

/// The rules of `all` the configuration turns on, in the order of `all`.
pub fn select<'a, R: Named>(config: &Config, all: &'a [R]) -> Vec<&'a R> {
    all.iter()
        .filter(|rule| config.rules.iter().any(|id| id == rule.id()))
        .collect()
}

/// A rule `nuc.toml` can turn on by its ID: a rule of `nuc check` or a hook rule.
pub trait Named {
    fn id(&self) -> &'static str;
}

impl Named for Rule {
    fn id(&self) -> &'static str {
        self.id
    }
}

impl Named for HookRule {
    fn id(&self) -> &'static str {
        self.id
    }
}

/// The configuration in `text` for a `nuc` of version `running`, its rule IDs not yet held to
/// those this `nuc` knows. The minimum is read before anything else, so that a newer file, with a
/// key this `nuc` does not know, refuses it as too old rather than as unreadable
/// (API-command-line-explains-clauses).
pub fn load(text: &str, running: Version) -> Result<Config, Refusal> {
    if let Some(minimum) = minimum_first(text).filter(|&minimum| minimum > running) {
        return Err(Refusal::TooOld { minimum, running });
    }
    parse(text, cfg!(windows))
}

/// The version of the first line before any table that sets `minimum` to a readable `"X.Y.Z"`,
/// if one does.
fn minimum_first(text: &str) -> Option<Version> {
    text.split('\n')
        .take_while(|line| !strip_comment(line).trim_start().starts_with('['))
        .find_map(|line| {
            let (key, value) = strip_comment(line).split_once('=')?;
            (key.trim() == "minimum")
                .then(|| string(value.trim()).and_then(Version::parse))
                .flatten()
        })
}

/// The configuration in `text`, or why it cannot be read, with the programs of the checks it
/// declares judged as on Windows where `windows` says so.
fn parse(text: &str, windows: bool) -> Result<Config, Refusal> {
    let mut minimum: Option<(Version, String)> = None;
    let mut rules = None;
    let mut not_gates = None;
    let mut tables: Vec<Table> = Vec::new();
    let mut lanes: Option<LanesTable> = None;
    // A line this `nuc` cannot read after the first table is a refusal of the tables. Only a key
    // or a header it does not know may be a newer `nuc`'s.
    let keys = Keys {
        minimum: &mut minimum,
        rules: &mut rules,
        not_gates: &mut not_gates,
        lanes: &mut lanes,
    };
    if let Err(refusal) = read_keys(text, keys, &mut tables) {
        return Err(match refusal {
            Refusal::Unreadable(n, why) if !tables.is_empty() => Refusal::Check(
                n,
                why.to_owned(),
                [UNKNOWN_KEY, UNKNOWN_HEADER].contains(&why),
            ),
            refusal => refusal,
        });
    }
    let end = text.split('\n').count();
    let (minimum, minimum_text) =
        minimum.ok_or(Refusal::Unreadable(end, "no 'minimum' version"))?;
    let rules = rules.ok_or(Refusal::Unreadable(end, "no 'rules' list"))?;
    let mut checks: Vec<Declared> = Vec::new();
    let mut keyed: Option<(usize, String, &str)> = None;
    for table in tables {
        let key = table.optional_key();
        let check = declared(table, windows)?;
        if let Some(key) = key
            && keyed.is_none()
        {
            keyed = Some((check.line, check.label.clone(), key));
        }
        if let Some(first) = checks.iter().find(|other| other.label == check.label) {
            return Err(Refusal::Check(
                check.line,
                format!(
                    "the check '{}' carries the label of the check on line {}, and a label names \
                     one check",
                    check.label, first.line
                ),
                false,
            ));
        }
        checks.push(check);
    }
    if let Some((line, label, key)) = keyed
        && minimum < KEYS_SINCE
    {
        return Err(Refusal::Check(
            line,
            format!(
                "the check '{label}' holds '{key}', which needs 'minimum' at {KEYS_SINCE} at \
                 least, the first nuc that reads it, and 'minimum' is {minimum_text}"
            ),
            false,
        ));
    }
    if let Some(table) = &lanes
        && minimum < LANES_SINCE
    {
        return Err(Refusal::Check(
            table.line,
            format!(
                "the table [lanes] needs 'minimum' at {LANES_SINCE} at least, the first nuc that \
                 reads it, and 'minimum' is {minimum_text}"
            ),
            false,
        ));
    }
    if let Some(first) = checks.first()
        && minimum < TABLES_SINCE
    {
        return Err(Refusal::Check(
            first.line,
            format!(
                "a [[check]] table needs 'minimum' at {TABLES_SINCE} at least, the first nuc that \
                 reads it, and 'minimum' is {minimum_text}"
            ),
            false,
        ));
    }
    Ok(Config {
        minimum,
        minimum_text,
        rules,
        not_gates: not_gates.unwrap_or_default(),
        checks,
        lanes: lanes.map_or_else(Lanes::default, |table| Lanes {
            routine: table.routine.unwrap_or_default(),
            risky: table.risky.unwrap_or_default(),
        }),
    })
}

/// The refusal of a line that is no comment, no `key = value`, and no header.
const NO_KEY: &str = "a line is neither a comment, 'key = value', '[[check]]', nor '[lanes]'";

/// The refusal of a header other than `[[check]]` and `[lanes]`, which a newer `nuc` may know.
const UNKNOWN_HEADER: &str = "a table other than [[check]] and [lanes]";

/// The refusal of a key a table does not know, which a newer `nuc` may.
const UNKNOWN_KEY: &str =
    "a key other than 'label', 'run', 'files', 'sensor', and 'alone' in a [[check]] table";

/// The refusal of a key of the top of the file after the first table.
const TOP_FIRST: &str =
    "'minimum', 'rules', and 'not_gates' stand before the first table, [[check]] or [lanes]";

/// The keys at the top of the file, each as read so far.
struct Keys<'k> {
    minimum: &'k mut Option<(Version, String)>,
    rules: &'k mut Option<Vec<String>>,
    not_gates: &'k mut Option<Vec<String>>,
    lanes: &'k mut Option<LanesTable>,
}

/// The table `[lanes]` as read: its line and the keys it set.
struct LanesTable {
    line: usize,
    routine: Option<Vec<String>>,
    risky: Option<Vec<String>>,
}

/// The refusal of a key the table `[lanes]` does not know, or sets twice, naming it. A key it
/// does not know may be a newer `nuc`'s.
fn lanes_key(n: usize, key: &str, twice: bool) -> Refusal {
    if twice {
        Refusal::Check(
            n,
            format!("the table [lanes] sets the key '{key}' twice"),
            false,
        )
    } else {
        Refusal::Check(
            n,
            format!(
                "the table [lanes] holds the key '{key}', and it holds 'routine' and 'risky' alone"
            ),
            true,
        )
    }
}

/// The pathspecs of the key `key` of `[lanes]` on line `n`, an array that may span lines; an
/// empty string is no pathspec and refuses the file (API-command-line-explains-clauses §12). The
/// refusal names the line of the key, since the array is read whole before its strings are, and a
/// line of the key is where the reader looks for the table's entry.
fn lanes_paths<'a>(
    n: usize,
    value: &'a str,
    key: &str,
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
) -> Result<Vec<String>, Refusal> {
    let paths = parse_array(n, value, key, lines)?;
    if paths.iter().any(String::is_empty) {
        return Err(Refusal::Unreadable(
            n,
            if key == "routine" {
                "an entry of 'routine' of [lanes] is the empty string, which is no pathspec"
            } else {
                "an entry of 'risky' of [lanes] is the empty string, which is no pathspec"
            },
        ));
    }
    Ok(paths)
}

/// The keys of `text` and its tables read into `keys` and `tables`, or the first line this `nuc`
/// cannot read.
fn read_keys(text: &str, keys: Keys<'_>, tables: &mut Vec<Table>) -> Result<(), Refusal> {
    let Keys {
        minimum,
        rules,
        not_gates,
        lanes,
    } = keys;
    // Whether the lines read belong to the table `[lanes]`, until the next table.
    let mut in_lanes = false;
    let mut lines = text.split('\n').enumerate().map(|(i, line)| (i + 1, line));
    while let Some((n, line)) = lines.next() {
        let line = strip_comment(line).trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[check]]" {
            tables.push(Table {
                line: n,
                ..Table::default()
            });
            in_lanes = false;
            continue;
        }
        if line == "[lanes]" {
            if let Some(first) = lanes {
                return Err(Refusal::Check(
                    n,
                    format!(
                        "a second [lanes] table, after the one on line {}; the file holds one",
                        first.line
                    ),
                    false,
                ));
            }
            *lanes = Some(LanesTable {
                line: n,
                routine: None,
                risky: None,
            });
            in_lanes = true;
            continue;
        }
        if line.starts_with('[') {
            return Err(Refusal::Unreadable(n, UNKNOWN_HEADER));
        }
        let (key, value) = line.split_once('=').ok_or(Refusal::Unreadable(n, NO_KEY))?;
        let (key, value) = (key.trim(), value.trim());
        if in_lanes && let Some(table) = lanes.as_mut() {
            let slot = match key {
                "routine" => &mut table.routine,
                "risky" => &mut table.risky,
                "minimum" | "rules" | "not_gates" => return Err(Refusal::Unreadable(n, TOP_FIRST)),
                _ => return Err(lanes_key(n, key, false)),
            };
            if slot.is_some() {
                return Err(lanes_key(n, key, true));
            }
            let paths = lanes_paths(n, value, key, &mut lines)?;
            *slot = Some(paths);
            continue;
        }
        if let Some(table) = tables.last_mut() {
            match key {
                "label" if table.label.is_none() => table.label = Some(parse_label(n, value)?),
                "run" if table.run.is_none() => {
                    table.run = Some(parse_array(n, value, "run", &mut lines)?);
                }
                "files" if table.files.is_none() => {
                    table.files = Some(parse_array(n, value, "files", &mut lines));
                }
                "sensor" if table.sensor.is_none() => table.sensor = Some((n, flag(value))),
                "alone" if table.alone.is_none() => table.alone = Some((n, flag(value))),
                "label" | "run" | "files" | "sensor" | "alone" => {
                    return Err(Refusal::Unreadable(n, "a key is set twice"));
                }
                "minimum" | "rules" | "not_gates" => {
                    return Err(Refusal::Unreadable(n, TOP_FIRST));
                }
                _ => return Err(Refusal::Unreadable(n, UNKNOWN_KEY)),
            }
            continue;
        }
        match key {
            "minimum" if minimum.is_none() => *minimum = Some(parse_minimum(n, value)?),
            "rules" if rules.is_none() => {
                *rules = Some(parse_array(n, value, "rules", &mut lines)?);
            }
            "not_gates" if not_gates.is_none() => {
                *not_gates = Some(parse_array(n, value, "not_gates", &mut lines)?);
            }
            "minimum" | "rules" | "not_gates" => {
                return Err(Refusal::Unreadable(n, "a key is set twice"));
            }
            _ => {
                return Err(Refusal::Unreadable(
                    n,
                    "a key other than 'minimum', 'rules', and 'not_gates'",
                ));
            }
        }
    }
    Ok(())
}

/// A `[[check]]` table as read: its line and the keys it set. A `files` that cannot be read is
/// kept with why, so that its refusal names the label, which may stand after it.
#[derive(Default)]
struct Table {
    line: usize,
    label: Option<String>,
    run: Option<Vec<String>>,
    files: Option<Result<Vec<String>, Refusal>>,
    sensor: Option<(usize, Option<bool>)>,
    alone: Option<(usize, Option<bool>)>,
}

impl Table {
    /// The first optional key the table holds, in the order of clause 9, none for a table of
    /// `label` and `run` alone.
    fn optional_key(&self) -> Option<&'static str> {
        [
            ("files", self.files.is_some()),
            ("sensor", self.sensor.is_some()),
            ("alone", self.alone.is_some()),
        ]
        .into_iter()
        .find_map(|(key, held)| held.then_some(key))
    }
}

/// The value `true` or `false`, none for any other.
fn flag(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// The check a table declares, or why no `nuc` runs it: a key missing, an empty `run`, or a
/// program or an argument SEC-gate-jobs-split-declared-checks refuses, the program judged as on
/// Windows where `windows` says so.
fn declared(table: Table, windows: bool) -> Result<Declared, Refusal> {
    let n = table.line;
    let missing =
        |key: &str| Refusal::Check(n, format!("a [[check]] table without '{key}'"), false);
    let label = table.label.ok_or_else(|| missing("label"))?;
    let run = table.run.ok_or_else(|| missing("run"))?;
    let refused = |why: String| Refusal::Check(n, format!("the check '{label}' {why}"), false);
    let Some((program, args)) = run.split_first() else {
        return Err(refused(
            "has an empty 'run', which names no program".to_owned(),
        ));
    };
    if let Some(why) = program_refusal(program, windows) {
        return Err(refused(why));
    }
    for arg in args {
        if let Some(why) = word_refusal(arg) {
            return Err(refused(format!("passes the argument '{arg}', {why}")));
        }
    }
    let files = match table.files {
        None => Vec::new(),
        Some(Ok(files)) if files.is_empty() => {
            return Err(refused(
                "has an empty 'files', which names no pathspec; leave the key out for none"
                    .to_owned(),
            ));
        }
        Some(Ok(files)) => files,
        Some(Err(Refusal::Unreadable(line, why))) => {
            return Err(Refusal::Check(
                line,
                format!("the check '{label}': {why}"),
                false,
            ));
        }
        Some(Err(refusal)) => return Err(refusal),
    };
    let mut flags = [false; 2];
    for (at, key, read) in [(0, "sensor", table.sensor), (1, "alone", table.alone)] {
        match read {
            None => {}
            Some((_, Some(value))) => flags[at] = value,
            Some((line, None)) => {
                return Err(Refusal::Check(
                    line,
                    format!("the check '{label}': '{key}' is not true or false"),
                    false,
                ));
            }
        }
    }
    let [sensor, alone] = flags;
    Ok(Declared {
        line: n,
        label,
        program: program.clone(),
        args: args.to_vec(),
        files,
        sensor,
        alone,
    })
}

/// Why `nuc` refuses the program of a declared check, judged as on Windows where `windows` says
/// so: one that names a path, by a slash, a backslash, or a drive's `:` as in `C:tool.exe`; one
/// with `=`, which a shell reads as an assignment in a step's `run`; one with a character outside
/// the plain set; or, on Windows, one with another ending than `.exe`
/// (SEC-gate-jobs-split-declared-checks §3, §8). The same file reads alike on every platform but
/// for the ending.
pub fn program_refusal(program: &str, windows: bool) -> Option<String> {
    if program.contains(['/', '\\', ':']) {
        return Some(format!(
            "names the program '{program}' by a path; a program is found on the PATH, and a \
             script of the repository runs only as its argument"
        ));
    }
    if program.contains('=') {
        return Some(format!(
            "names the program '{program}', which holds '=', and a shell reads a first word with \
             '=' in a step's run as an assignment, not as the program"
        ));
    }
    if let Some(why) = word_refusal(program) {
        return Some(format!("names the program '{program}', {why}"));
    }
    let ending = program.rsplit_once('.').map(|(_, ending)| ending);
    if windows && ending.is_some_and(|ending| !ending.eq_ignore_ascii_case("exe")) {
        return Some(format!(
            "names the program '{program}', whose ending is no '.exe', and on Windows nuc runs \
             only a program that ends in '.exe'"
        ));
    }
    None
}

/// Why a word of a declared check is refused: it is empty, or it holds a character outside the
/// plain set of [`is_plain`], named: among them each a POSIX shell reads specially, a space, a
/// tab, and one that is no ASCII (SEC-gate-jobs-split-declared-checks §8).
fn word_refusal(word: &str) -> Option<String> {
    if word.is_empty() {
        return Some("which is empty".to_owned());
    }
    let c = word.chars().find(|&c| !is_plain(c))?;
    let named = match c {
        ' ' => "a space".to_owned(),
        '\t' => "a tab".to_owned(),
        c => format!("'{c}'"),
    };
    Some(format!(
        "which holds {named}, a character outside the plain set of ASCII letters, digits, and \
         ._-/=:,+@%"
    ))
}

fn parse_label(n: usize, value: &str) -> Result<String, Refusal> {
    let label = string(value)
        .ok_or(Refusal::Unreadable(n, "'label' is not a string"))?
        .to_owned();
    if label.is_empty() {
        return Err(Refusal::Check(
            n,
            "a [[check]] table with an empty 'label'".to_owned(),
            false,
        ));
    }
    Ok(label)
}

/// The line without a comment that starts outside a string.
fn strip_comment(line: &str) -> &str {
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

/// The string literal that is all of `value`: plain, without escapes.
fn string(value: &str) -> Option<&str> {
    let inner = value.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains(['"', '\\'])).then_some(inner)
}

fn parse_minimum(n: usize, value: &str) -> Result<(Version, String), Refusal> {
    string(value)
        .and_then(|text| Some((Version::parse(text)?, text.to_owned())))
        .ok_or(Refusal::Unreadable(
            n,
            "'minimum' is not a string \"X.Y.Z\"",
        ))
}

/// The strings of the array `key` that opens on line `n` and may close on a later line of
/// `lines`.
fn parse_array<'a>(
    n: usize,
    value: &'a str,
    key: &str,
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
) -> Result<Vec<String>, Refusal> {
    let unreadable = |line: usize, why: &'static str| Refusal::Unreadable(line, why);
    let (not_array, not_closed, after, entry) = match key {
        "run" => (
            "'run' is not an array",
            "'run' is not closed by ']'",
            "text after the closing ']' of 'run'",
            "an entry of 'run' is not a string",
        ),
        "files" => (
            "'files' is not an array",
            "'files' is not closed by ']'",
            "text after the closing ']' of 'files'",
            "an entry of 'files' is not a string",
        ),
        "routine" => (
            "'routine' of [lanes] is not an array",
            "'routine' of [lanes] is not closed by ']'",
            "text after the closing ']' of 'routine' of [lanes]",
            "an entry of 'routine' of [lanes] is not a string",
        ),
        "risky" => (
            "'risky' of [lanes] is not an array",
            "'risky' of [lanes] is not closed by ']'",
            "text after the closing ']' of 'risky' of [lanes]",
            "an entry of 'risky' of [lanes] is not a string",
        ),
        "not_gates" => (
            "'not_gates' is not an array",
            "'not_gates' is not closed by ']'",
            "text after the closing ']' of 'not_gates'",
            "an entry of 'not_gates' is not a string",
        ),
        _ => (
            "'rules' is not an array",
            "'rules' is not closed by ']'",
            "text after the closing ']' of 'rules'",
            "an entry of 'rules' is not a string",
        ),
    };
    let mut text = value
        .strip_prefix('[')
        .ok_or(unreadable(n, not_array))?
        .to_owned();
    let mut last = n;
    while closing(&text).is_none() {
        let (m, line) = lines.next().ok_or(unreadable(last, not_closed))?;
        text.push(' ');
        text.push_str(strip_comment(line));
        last = m;
    }
    let close = closing(&text).unwrap_or(text.len());
    let (items, rest) = (&text[..close], &text[close + 1..]);
    if !rest.trim().is_empty() {
        return Err(unreadable(last, after));
    }
    let mut entries: Vec<&str> = outside_strings(items, ',').map(str::trim).collect();
    // An empty last entry is a trailing comma, or the whole of an empty array.
    if entries.last() == Some(&"") {
        entries.pop();
    }
    entries
        .into_iter()
        .map(|item| {
            string(item)
                .map(str::to_owned)
                .ok_or(unreadable(last, entry))
        })
        .collect()
}

/// The offset of the first `]` of the text outside a string, if one stands there.
fn closing(text: &str) -> Option<usize> {
    let mut in_string = false;
    text.char_indices().find_map(|(i, c)| {
        match c {
            '"' => in_string = !in_string,
            ']' if !in_string => return Some(i),
            _ => {}
        }
        None
    })
}

/// The parts of the text between the separators that stand outside a string.
fn outside_strings(text: &str, separator: char) -> impl Iterator<Item = &str> {
    let mut in_string = false;
    text.split(move |c| {
        if c == '"' {
            in_string = !in_string;
        }
        c == separator && !in_string
    })
}

/// The rule ID and the reason `nuc explain` gives for `id`, where this `nuc` knows it: a rule
/// `nuc check` runs, or a hook rule `nuc hook` decides. The one answer to which IDs `nuc.toml` may
/// name.
pub fn explanation(id: &str) -> Option<(&'static str, &'static str)> {
    rules::find(id)
        .map(|rule| (rule.id, rule.explain))
        .or_else(|| hook::find(id).map(|rule| (rule.id, rule.explain)))
}

/// The first rule ID the configuration names that this `nuc` does not know, which `nuc check`
/// and `nuc hook` refuse alike (API-toml-minimum-rules-workflows).
pub fn known(config: &Config) -> Result<(), Refusal> {
    match config.rules.iter().find(|id| explanation(id).is_none()) {
        Some(unknown) => Err(Refusal::UnknownRule(unknown.clone())),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: Version = Version(0, 1, 0);

    #[test]
    fn a_file_with_both_keys_reads() {
        let text = "# Shipped by the template.\nminimum = \"0.1.0\" # floor\nrules = [\n  \"docs/a\", # first\n  \"docs/b\",\n]\n";
        let config = parse(text, false).unwrap();
        assert_eq!(config.minimum, V);
        assert_eq!(config.minimum_text, "0.1.0");
        assert_eq!(config.rules, ["docs/a", "docs/b"]);
    }

    /// Verifies: API-toml-minimum-rules-workflows
    #[test]
    fn the_workflows_that_are_no_gate_read_as_rules_does_and_default_to_none() {
        let base = "minimum = \"0.13.0\"\nrules = []\n";
        assert_eq!(parse(base, false).unwrap().not_gates, Vec::<String>::new());
        let text = format!(
            "{base}not_gates = [\n  \".github/workflows/release.yml\", # publishes\n  \".github/workflows/bench.yaml\",\n]\n"
        );
        assert_eq!(
            parse(&text, false).unwrap().not_gates,
            [
                ".github/workflows/release.yml",
                ".github/workflows/bench.yaml"
            ]
        );
        for (tail, line, why) in [
            ("not_gates = \"x\"\n", 3, "'not_gates' is not an array"),
            (
                "not_gates = [x]\n",
                3,
                "an entry of 'not_gates' is not a string",
            ),
            (
                "not_gates = [\"x\"\n",
                4,
                "'not_gates' is not closed by ']'",
            ),
            (
                "not_gates = [] x\n",
                3,
                "text after the closing ']' of 'not_gates'",
            ),
            ("not_gates = []\nnot_gates = []\n", 4, "a key is set twice"),
        ] {
            assert_eq!(
                parse(&format!("{base}{tail}"), false),
                Err(Refusal::Unreadable(line, why)),
                "{tail}"
            );
        }
        let after = format!("{base}[[check]]\nlabel = \"L\"\nrun = [\"cargo\"]\nnot_gates = []\n");
        assert!(matches!(
            parse(&after, false),
            Err(Refusal::Check(6, _, false))
        ));
    }

    #[test]
    fn an_empty_list_and_a_list_on_one_line_read() {
        assert_eq!(
            parse("minimum = \"1.2.3\"\nrules = []\n", false)
                .unwrap()
                .rules,
            Vec::<String>::new()
        );
        assert_eq!(
            parse("rules = [\"x/y\"]\nminimum = \"1.2.3\"", false)
                .unwrap()
                .rules,
            ["x/y"]
        );
    }

    #[test]
    fn what_this_nuc_does_not_know_is_unreadable() {
        for (text, line) in [
            ("minimum = \"0.1.0\"\n", 2),
            ("rules = []\n", 2),
            ("minimum = \"0.1\"\nrules = []", 1),
            ("minimum = 1\nrules = []", 1),
            ("minimum = \"0.1.0\"\nrules = [\"a\", 1]", 2),
            ("minimum = \"0.1.0\"\nrules = [\"a\",,]", 2),
            ("minimum = \"0.1.0\"\nrules = [\n\"a\"", 3),
            ("minimum = \"0.1.0\"\nrules = [] x", 2),
            ("minimum = \"0.1.0\"\nminimum = \"0.1.0\"\nrules = []", 2),
            ("minimum = \"0.1.0\"\nrules = []\nextra = \"x\"", 3),
            ("minimum = \"0.1.0\"\n[table]\nrules = []", 2),
            ("minimum = \"0.1.0\"\nrules = [\"a\\\"b\"]", 2),
        ] {
            match parse(text, false) {
                Err(Refusal::Unreadable(n, _)) => assert_eq!(n, line, "in: {text:?}"),
                other => panic!("{text:?} read as {other:?}"),
            }
        }
    }

    /// A file with the tables of the declared checks, after `minimum` and `rules`.
    fn tables(minimum: &str, tables: &str) -> String {
        format!("minimum = \"{minimum}\"\nrules = []\n{tables}")
    }

    #[test]
    fn the_check_tables_read_in_their_order() {
        let text = tables(
            "0.3.0",
            "\n[[check]] # the formatting\nlabel = \"Rust formatting\"\nrun = [\"cargo\", \"fmt\", \
             \"--all\", \"--check\"]\n[[check]]\nrun = [\n  \"cargo\", # the program\n  \"test\",\n]\n\
             label = \"Tests\"\n",
        );
        let config = parse(&text, false).unwrap();
        assert_eq!(
            config.checks,
            [
                Declared {
                    line: 4,
                    label: "Rust formatting".to_owned(),
                    program: "cargo".to_owned(),
                    args: vec!["fmt".into(), "--all".into(), "--check".into()],
                    files: Vec::new(),
                    sensor: false,
                    alone: false,
                },
                Declared {
                    line: 7,
                    label: "Tests".to_owned(),
                    program: "cargo".to_owned(),
                    args: vec!["test".into()],
                    files: Vec::new(),
                    sensor: false,
                    alone: false,
                },
            ]
        );
        assert_eq!(
            config.checks[0].words().collect::<Vec<_>>(),
            ["cargo", "fmt", "--all", "--check"]
        );
    }

    #[test]
    fn a_table_no_nuc_reads_is_refused_with_its_line() {
        let check = "[[check]]\nlabel = \"L\"\nrun = [\"cargo\"]\n";
        // Syntax after the first table: a refusal of the tables, with the install hint only for a
        // key or a header a newer nuc may know; before it, a refusal of the file.
        for (tail, line, newer) in [
            (
                "[[check]]\nlabel = \"L\"\nrun = [\"cargo\"]\nshell = \"sh\"\n",
                6,
                true,
            ),
            (&format!("{check}[[checks]]\n"), 6, true),
            (&format!("{check}foo\n"), 6, false),
            (
                "[[check]]\nlabel = \"L\"\nlabel = \"M\"\nrun = [\"cargo\"]\n",
                5,
                false,
            ),
            ("[[check]]\nlabel = \"L\"\nrun = \"cargo\"\n", 5, false),
            ("[[check]]\nlabel = \"L\"\nrun = [\"cargo\", 1]\n", 5, false),
            (&format!("{check}minimum = \"0.3.0\"\n"), 6, false),
            (&format!("{check}rules = []\n"), 6, false),
            ("[check]\nlabel = \"L\"\n", 3, true),
            ("[[checks]]\n", 3, true),
        ] {
            match parse(&tables("0.3.0", tail), false) {
                Err(refusal @ Refusal::Check(n, _, hint)) if tail.starts_with("[[check]]") => {
                    assert_eq!((n, hint), (line, newer), "in: {tail:?}");
                    assert_eq!(refusal.to_string().contains(INSTALL), newer, "{refusal}");
                }
                Err(Refusal::Unreadable(n, _)) if !tail.starts_with("[[check]]") => {
                    assert_eq!(n, line, "in: {tail:?}");
                }
                other => panic!("{tail:?} read as {other:?}"),
            }
        }
    }

    #[test]
    fn a_wrong_table_is_refused_naming_the_check_and_the_cause_without_the_hint() {
        let check = "[[check]]\nlabel = \"L\"\nrun = [\"cargo\"]\n";
        // A file that is wrong: unreadable, naming the check and the cause, without the hint.
        for (minimum, tail, line, cause) in [
            (
                "0.3.0",
                "[[check]]\nlabel = \"L\"\nrun = []\n",
                3,
                "'L' has an empty 'run'",
            ),
            (
                "0.3.0",
                "[[check]]\nrun = [\"cargo\"]\n",
                3,
                "table without 'label'",
            ),
            (
                "0.3.0",
                "[[check]]\nlabel = \"L\"\n",
                3,
                "table without 'run'",
            ),
            (
                "0.3.0",
                "[[check]]\nlabel = \"\"\nrun = [\"x\"]\n",
                4,
                "an empty 'label'",
            ),
            (
                "0.3.0",
                &format!("{check}{check}"),
                6,
                "carries the label of the check on line 3",
            ),
            ("0.2.2", check, 3, "needs 'minimum' at 0.3.0 at least"),
            (
                "0.3.0",
                "[[check]]\nlabel = \"L\"\nrun = [\"scripts/x.sh\"]\n",
                3,
                "by a path",
            ),
            (
                "0.3.0",
                "[[check]]\nlabel = \"L\"\nrun = [\"./tool\"]\n",
                3,
                "by a path",
            ),
            (
                "0.3.0",
                "[[check]]\nlabel = \"L\"\nrun = [\"C:tool.exe\"]\n",
                3,
                "by a path",
            ),
            (
                "0.3.0",
                "[[check]]\nlabel = \"L\"\nrun = [\"A=b\", \"cargo\"]\n",
                3,
                "holds '=', and a shell reads",
            ),
            (
                "0.3.0",
                "[[check]]\nlabel = \"L\"\nrun = [\"cargo\", \"\"]\n",
                3,
                "which is empty",
            ),
        ] {
            match parse(&tables(minimum, tail), false) {
                Err(refusal @ Refusal::Check(n, _, false)) => {
                    assert_eq!(n, line, "in: {tail:?}");
                    let shown = refusal.to_string();
                    assert!(shown.contains(cause), "{shown}");
                    assert!(!shown.contains(INSTALL), "{shown}");
                    assert!(shown.ends_with("[config/toml:unreadable]"), "{shown}");
                }
                other => panic!("{tail:?} read as {other:?}"),
            }
        }
    }

    /// `files` is an array of pathspecs that may span lines, its magic and its globs left as
    /// written; absent, it reads as none. Another type, an entry that is no string, an empty array,
    /// the key twice, and a `minimum` before the first nuc that reads it are refused as unreadable,
    /// naming the label where the table has one, though it stands after the key.
    /// Verifies: API-command-line-explains-clauses
    #[test]
    fn files_reads_the_pathspecs_as_written_and_is_refused_naming_the_check() {
        let text = tables(
            "0.14.0",
            "[[check]]\nfiles = [\n  \"*.sh\", # every script\n  \":!tests/\",\n]\nlabel = \"Lint\"\n\
             run = [\"shellcheck\", \"--\"]\n[[check]]\nlabel = \"Plain\"\nrun = [\"tool\"]\n",
        );
        let config = parse(&text, false).expect("read");
        assert_eq!(config.checks[0].files, ["*.sh", ":!tests/"]);
        assert_eq!(config.checks[0].args, ["--"]);
        assert_eq!(config.checks[1].files, Vec::<String>::new());
        let check = |files: &str| format!("[[check]]\nlabel = \"L\"\nrun = [\"x\"]\n{files}\n");
        for (minimum, tail, line, cause) in [
            (
                "0.14.0",
                check("files = \"*.sh\""),
                6,
                "the check 'L': 'files' is not an array",
            ),
            (
                "0.14.0",
                check("files = []"),
                3,
                "the check 'L' has an empty 'files'",
            ),
            (
                "0.14.0",
                check("files = [\"a\", 1]"),
                6,
                "the check 'L': an entry of 'files' is not a string",
            ),
            (
                "0.14.0",
                "[[check]]\nfiles = \"*.sh\"\nlabel = \"Late\"\nrun = [\"x\"]\n".to_owned(),
                4,
                "the check 'Late': 'files' is not an array",
            ),
            (
                "0.14.0",
                check("files = [\"a\"]\nfiles = [\"b\"]"),
                7,
                "a key is set twice",
            ),
            (
                "0.13.0",
                check("files = [\"a\"]"),
                3,
                "the check 'L' holds 'files', which needs 'minimum' at 0.14.0 at least",
            ),
        ] {
            match parse(&tables(minimum, &tail), false) {
                Err(refusal @ Refusal::Check(n, _, false)) => {
                    let shown = refusal.to_string();
                    assert_eq!(n, line, "{shown}");
                    assert!(shown.contains(cause), "{shown}");
                    assert!(shown.ends_with("[config/toml:unreadable]"), "{shown}");
                }
                other => panic!("{tail:?} read as {other:?}"),
            }
        }
    }

    /// `sensor` and `alone` read `true` or `false`, each `false` without its key; any other
    /// value, the key twice, and a `minimum` before the first nuc that reads them are refused as
    /// unreadable, naming the check and the key.
    /// Verifies: API-command-line-explains-clauses
    #[test]
    fn sensor_and_alone_read_true_or_false_and_any_other_value_is_refused() {
        let check = |keys: &str| format!("[[check]]\nlabel = \"L\"\nrun = [\"x\"]\n{keys}\n");
        let read = |keys: &str| {
            let config = parse(&tables("0.14.0", &check(keys)), false).expect("read");
            (config.checks[0].sensor, config.checks[0].alone)
        };
        assert_eq!(read(""), (false, false));
        assert_eq!(read("sensor = true"), (true, false));
        assert_eq!(read("alone = true # last\nsensor = false"), (false, true));
        for (minimum, keys, line, cause) in [
            (
                "0.14.0",
                "alone = \"yes\"",
                6,
                "the check 'L': 'alone' is not true or false",
            ),
            (
                "0.14.0",
                "sensor = 1",
                6,
                "the check 'L': 'sensor' is not true or false",
            ),
            (
                "0.14.0",
                "sensor = True",
                6,
                "'sensor' is not true or false",
            ),
            (
                "0.14.0",
                "alone = true\nalone = false",
                7,
                "a key is set twice",
            ),
            (
                "0.13.0",
                "sensor = false",
                3,
                "the check 'L' holds 'sensor', which needs 'minimum' at 0.14.0 at least",
            ),
        ] {
            match parse(&tables(minimum, &check(keys)), false) {
                Err(refusal @ Refusal::Check(n, _, false)) => {
                    let shown = refusal.to_string();
                    assert_eq!(n, line, "{shown}");
                    assert!(shown.contains(cause), "{shown}");
                    assert!(shown.ends_with("[config/toml:unreadable]"), "{shown}");
                }
                other => panic!("{keys:?} read as {other:?}"),
            }
        }
    }

    /// The table `[lanes]` reads its keys `routine` and `risky` as the pathspecs written, before
    /// or after the tables of the checks, a key absent and the table absent as no paths.
    /// Verifies: API-command-line-explains-clauses
    #[test]
    fn lanes_reads_the_pathspecs_of_routine_and_risky_and_none_without_them() {
        let check = "[[check]]\nlabel = \"L\"\nrun = [\"x\"]\n";
        let lanes = "[lanes] # the paths of the lanes\nroutine = [\n  \"docs/**\", # prose\n  \
                     \":!docs/adr/**\",\n]\nrisky = [\".github/**\"]\n";
        for text in [
            tables("0.16.0", lanes),
            tables("0.16.0", &format!("{lanes}{check}")),
            tables("0.16.0", &format!("{check}{lanes}")),
        ] {
            let config = parse(&text, false).expect("read");
            assert_eq!(config.lanes.routine, ["docs/**", ":!docs/adr/**"], "{text}");
            assert_eq!(config.lanes.risky, [".github/**"], "{text}");
        }
        let config = parse(&tables("0.16.0", "[lanes]\nrisky = []\n"), false).expect("read");
        assert_eq!(config.lanes, Lanes::default());
        let config = parse(&tables("0.16.0", "[lanes]\n"), false).expect("read");
        assert_eq!(config.lanes, Lanes::default());
        let config = parse(&tables("0.3.0", check), false).expect("read");
        assert_eq!(config.lanes, Lanes::default());
    }

    /// A second table `[lanes]`, a key it does not know, a key set twice, a value of another
    /// type, an empty string among its paths, a top key after it, and a `minimum` before the
    /// first nuc that reads it are refused as unreadable, naming the table and the key.
    /// Verifies: API-command-line-explains-clauses
    #[test]
    fn a_malformed_lanes_is_refused_naming_the_table_and_the_key() {
        for (minimum, tail, line, cause) in [
            ("0.16.0", "[lanes]\nfast = []\n", 4, "[lanes]"),
            ("0.16.0", "[lanes]\nfast = []\n", 4, "'fast'"),
            ("0.16.0", "[lanes]\nrisky = []\nrisky = []\n", 5, "'risky'"),
            ("0.16.0", "[lanes]\nrisky = []\nrisky = []\n", 5, "[lanes]"),
            (
                "0.16.0",
                "[lanes]\nroutine = \"docs\"\n",
                4,
                "'routine' of [lanes]",
            ),
            ("0.16.0", "[lanes]\nrisky = [1]\n", 4, "'risky' of [lanes]"),
            ("0.16.0", "[lanes]\nrisky = [\"\"]\n", 4, "the empty string"),
            (
                "0.16.0",
                "[lanes]\nroutine = [\n  \"docs/\",\n  \"\",\n]\n",
                4,
                "'routine' of [lanes] is the empty string",
            ),
            (
                "0.16.0",
                "[lanes]\nrisky = [\"a\"\n",
                5,
                "'risky' of [lanes]",
            ),
            ("0.16.0", "[lanes]\n[lanes]\n", 4, "a second [lanes]"),
            ("0.16.0", "[lanes]\nrules = []\n", 4, "[lanes]"),
            (
                "0.15.0",
                "[lanes]\n",
                3,
                "[lanes] needs 'minimum' at 0.16.0",
            ),
        ] {
            let text = tables(minimum, tail);
            let refusal = parse(&text, false).expect_err(tail);
            let (Refusal::Check(n, ..) | Refusal::Unreadable(n, _)) = refusal else {
                panic!("{tail:?}: {refusal:?}");
            };
            assert_eq!(n, line, "{tail:?}: {refusal}");
            let shown = refusal.to_string();
            assert!(shown.contains(cause), "{tail:?}: {shown}");
            assert!(shown.ends_with("[config/toml:unreadable]"), "{shown}");
        }
    }

    #[test]
    fn an_argument_a_shell_reads_otherwise_is_refused_naming_the_check_and_the_character() {
        for (arg, named) in [
            ("a b", "a space"),
            ("a\tb", "a tab"),
            ("$HOME", "'$'"),
            (";", "';'"),
            ("*", "'*'"),
            ("a&b", "'&'"),
            ("~", "'~'"),
            ("é", "'é'"),
        ] {
            let text = tables(
                "0.3.0",
                &format!("[[check]]\nlabel = \"Odd\"\nrun = [\"tool\", \"{arg}\"]\n"),
            );
            match parse(&text, false) {
                Err(refusal @ Refusal::Check(3, _, false)) => {
                    let shown = refusal.to_string();
                    assert!(shown.contains("the check 'Odd'"), "{shown}");
                    assert!(shown.contains(&format!("which holds {named}")), "{shown}");
                }
                other => panic!("{arg:?} read as {other:?}"),
            }
        }
        let plain = tables(
            "0.3.0",
            "[[check]]\nlabel = \"Plain\"\nrun = [\"tool\", \"--a=b\", \"x:y,z\", \"p/q.r\", \"+@%\"]\n",
        );
        assert!(parse(&plain, false).is_ok(), "{:?}", parse(&plain, false));
    }

    #[test]
    fn on_windows_a_program_ends_in_exe_or_in_nothing() {
        for program in ["cargo", "cargo.exe", "CARGO.EXE"] {
            assert_eq!(program_refusal(program, true), None, "{program}");
        }
        for program in ["tool.cmd", "tool.bat", "tool.ps1", "python3.12"] {
            let why = program_refusal(program, true).expect("refused");
            assert!(why.contains("no '.exe'"), "{why}");
            assert_eq!(program_refusal(program, false), None, "{program}");
        }
        assert!(
            program_refusal("C:tool.exe", false)
                .unwrap()
                .contains("by a path")
        );
        assert!(program_refusal("A=b", false).unwrap().contains("holds '='"));
        assert!(
            program_refusal("a\\b.exe", true)
                .unwrap()
                .contains("by a path")
        );
        assert!(program_refusal("a;b", false).unwrap().contains("';'"));
    }

    #[test]
    fn a_minimum_after_a_table_is_not_read_as_the_minimum() {
        let text = "rules = []\n[[check]]\nminimum = \"9.0.0\"\n";
        assert!(matches!(
            load(text, Version(0, 3, 0)),
            Err(Refusal::Check(3, _, false))
        ));
        let newer = "minimum = \"9.0.0\"\nrules = []\n[[check]]\nlabel = \"L\"\nrun = []\n";
        assert!(matches!(
            load(newer, Version(0, 3, 0)),
            Err(Refusal::TooOld { .. })
        ));
    }

    #[test]
    fn versions_parse_and_order_by_their_numbers() {
        assert_eq!(Version::parse("10.0.2"), Some(Version(10, 0, 2)));
        assert!(Version(0, 10, 0) > Version(0, 9, 9));
        for text in ["1.2", "1.2.3.4", "v1.2.3", "1.-2.3", "1.2.x", "", "1..2"] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
    }

    #[test]
    fn a_newer_minimum_refuses_before_a_key_this_nuc_does_not_know() {
        let text = "level = \"strict\"\nminimum = \"0.2.0\" # floor\nrules = []\n";
        assert_eq!(
            load(text, V),
            Err(Refusal::TooOld {
                minimum: Version(0, 2, 0),
                running: V
            })
        );
        assert!(matches!(
            load(text, Version(0, 2, 0)),
            Err(Refusal::Unreadable(1, _))
        ));
        assert!(matches!(
            load("minimum = \"x\"\nrules = []", V),
            Err(Refusal::Unreadable(1, _))
        ));
    }

    #[test]
    fn one_call_turns_on_the_listed_rules_and_hook_rules_and_refuses_as_before() {
        let rule = |id| Rule {
            id,
            reasons: &[],
            explain: "",
            decides: &[],
            reads: &[],
            since: crate::rules::EARLIEST,
            check: |_| Vec::new().into(),
        };
        let all = [rule("docs/template-release"), rule("docs/adr-index")];
        let text = "minimum = \"0.1.0\"\nrules = [\"hook/commit-on-main\", \"docs/adr-index\"]\n";
        let rules = turned_on(text, V, &all).ok().unwrap();
        assert_eq!(
            rules.iter().map(|r| r.id).collect::<Vec<_>>(),
            ["docs/adr-index"]
        );
        let hooks = turned_on(text, V, hook::ALL).ok().unwrap();
        assert_eq!(
            hooks.iter().map(|r| r.id).collect::<Vec<_>>(),
            ["hook/commit-on-main"]
        );
        let unknown = "minimum = \"0.1.0\"\nrules = [\"hook/commit-on-main\", \"docs/c\"]\n";
        assert_eq!(
            turned_on(unknown, V, hook::ALL).err(),
            Some(Refusal::UnknownRule("docs/c".to_owned()))
        );
        let newer = "minimum = \"0.2.0\"\nrules = [\"docs/c\"]\n";
        assert!(matches!(
            turned_on(newer, V, &all).err(),
            Some(Refusal::TooOld { .. })
        ));
    }

    #[test]
    fn a_rule_and_a_hook_rule_are_known_and_any_other_id_is_refused() {
        let config = |rules: &[&str]| Config {
            minimum: V,
            minimum_text: V.to_string(),
            rules: rules.iter().map(|r| (*r).to_owned()).collect(),
            not_gates: Vec::new(),
            checks: Vec::new(),
            lanes: Lanes::default(),
        };
        assert_eq!(
            known(&config(&["docs/template-release", "hook/commit-on-main"])),
            Ok(())
        );
        assert_eq!(
            known(&config(&["hook/commit-on-main", "docs/c"])),
            Err(Refusal::UnknownRule("docs/c".to_owned()))
        );
    }
}
