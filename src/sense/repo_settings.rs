//! `nuc sense repo-settings`: the settings of the host's repository that differ from *Repository
//! settings* of `CONTRIBUTING.md`, as the template's `.github/scripts/sensor-repo-settings.sh` of
//! v0.18.0 reports them (API-sensors-revision-due-departs, G-12). The shell asks `gh` the
//! script's calls, each with the script's expression for `--jq`, then the two calls of Dependabot
//! (API-repo-settings-reads-dependabot), and hands the core the lines `gh` printed and whether it
//! succeeded; the core reads no JSON and writes the script's report, the two points of Dependabot
//! after the script's.

use super::Sensor;
use crate::bash;

/// The sensor.
pub const SENSOR: Sensor = Sensor {
    name: "repo-settings",
    explain: "It reads the repository of the root, the rules in effect on main, push \
              protection, and private vulnerability reporting through gh, with the template \
              script's expressions for --jq, and the required checks between the \
              required-checks markers of CONTRIBUTING.md. It reports each setting that differs \
              from Repository settings of CONTRIBUTING.md, and exits 0 whatever differs. After \
              the script's points, it reports Dependabot alerts and Dependabot security updates, \
              each expected on, where they are off, paused, or could not be read. \
              Without gh on the PATH, or where gh resolves no repository, it is not decided. A \
              tree without .github/ reports nothing. It takes no --require.",
    // NUC-main-only-via-pr §7 is the clause the template's self-test of the script cited up to
    // v0.18.0, and the one v0.19.0 names `nuc sense repo-settings` for in its Enforcement.
    decides: &[
        "API-sensors-revision-due-departs",
        "API-repo-settings-reads-dependabot",
        "NUC-main-only-via-pr §7",
    ],
    since: crate::rules::EARLIEST,
    changes: &[],
    reasons: &[GH, REPO, "file", "git", super::RELEASE, super::FLOOR],
};

/// The reason where the `PATH` holds no `gh`.
pub const GH: &str = "gh";

/// The reason where `gh` resolves no repository.
pub const REPO: &str = "repo";

/// The name the script's report starts with.
pub const NAME: &str = "Repository settings sensor";

/// The call that resolves the repository of the root.
pub const REPO_VIEW: [&str; 6] = [
    "repo",
    "view",
    "--json",
    "nameWithOwner",
    "--jq",
    ".nameWithOwner",
];

/// The script's expression for the rules in effect on `main`: one line per rule of every ruleset,
/// fields split by a tab.
pub const RULES_JQ: &str = r#".[] |
  if .type == "pull_request" then
    "pull_request\t\((.parameters.allowed_merge_methods // ["merge", "rebase", "squash"]) | sort | join(","))\t\(.parameters.require_code_owner_review)"
  elif .type == "required_status_checks" then
    ("strict\t\(.parameters.strict_required_status_checks_policy)",
     (.parameters.required_status_checks[] | "check\t\(.context)"))
  elif .type == "merge_queue" then
    "merge_queue\t\(.parameters.merge_method)"
  else .type end"#;

/// The script's expression for push protection, null to anyone who is not an admin.
pub const PUSH_JQ: &str =
    r#".security_and_analysis.secret_scanning_push_protection.status // "unreadable""#;

/// The script's expression for private vulnerability reporting.
pub const PVR_JQ: &str = ".enabled";

/// The expression for Dependabot security updates: whether they are enabled, and whether paused
/// (API-repo-settings-reads-dependabot §1).
pub const UPDATES_JQ: &str = r#""\(.enabled) \(.paused)""#;

/// The calls after the repository is resolved: the script's, in its order, the rules of `main`,
/// the repository, and its private vulnerability reporting; then Dependabot alerts, whose exit
/// alone is read, and Dependabot security updates (API-repo-settings-reads-dependabot §1).
pub fn calls(repo: &str) -> [Vec<String>; 5] {
    let call = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect();
    [
        call(&[
            "api",
            "--paginate",
            &format!("repos/{repo}/rules/branches/main"),
            "--jq",
            RULES_JQ,
        ]),
        call(&["api", &format!("repos/{repo}"), "--jq", PUSH_JQ]),
        call(&[
            "api",
            &format!("repos/{repo}/private-vulnerability-reporting"),
            "--jq",
            PVR_JQ,
        ]),
        call(&[
            "api",
            &format!("repos/{repo}/vulnerability-alerts"),
            "--silent",
        ]),
        call(&[
            "api",
            &format!("repos/{repo}/automated-security-fixes"),
            "--jq",
            UPDATES_JQ,
        ]),
    ]
}

/// What a call of `gh` answered: its standard output, and whether it exited 0. A `gh` that could
/// not be started answers nothing and fails, as the script's command substitution reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    pub out: Vec<u8>,
    pub ok: bool,
}

/// The output as bash's command substitution keeps it: each NUL byte dropped, the trailing line
/// breaks stripped.
fn kept(out: &[u8]) -> Vec<u8> {
    let without: Vec<u8> = out.iter().copied().filter(|&b| b != 0).collect();
    bash::substituted(&without).to_vec()
}

/// The repository `gh repo view` printed, none where it printed nothing, as the script's
/// `[[ -n "$repo" ]]` reads it whatever `gh` exited with.
pub fn resolved(view: &Answer) -> Option<String> {
    let repo = kept(&view.out);
    (!repo.is_empty()).then(|| String::from_utf8_lossy(&repo).into_owned())
}

/// The note on the standard error where the tree has no `.github/`: the sensor asks nothing and
/// reports nothing.
pub fn without_adapter_note() -> String {
    "nuc sense repo-settings: the tree has no .github/, so no repository of GitHub is asked and \
     nothing is reported (API-sensors-revision-due-departs)\n"
        .to_owned()
}

/// The refusal message where the `PATH` holds no `gh`, the script's.
pub fn not_installed() -> String {
    format!("{NAME}: the GitHub CLI (gh) is not installed")
}

/// The refusal message where `gh` resolves no repository of the root, the script's.
pub fn unresolved(root: &str) -> String {
    format!(
        "{NAME}: gh cannot resolve the repository of {root} — authenticate with 'gh auth login', \
         or add the remote"
    )
}

/// The required checks `CONTRIBUTING.md` names between its `required-checks` markers, as the
/// script reads them: the lines `sed -n '/required-checks begin/,/required-checks end/p'` prints,
/// each name in backticks that `grep -oE` matches, the backticks dropped, sorted and unique by
/// their bytes. None where the tree has no `CONTRIBUTING.md`.
pub fn expected(contributing: Option<&[u8]>) -> Vec<Vec<u8>> {
    let Some(text) = contributing else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let mut inside = false;
    for line in bash::sed_lines(text) {
        let printed = if inside {
            inside = !bash::contains(line, b"required-checks end");
            true
        } else {
            inside = bash::contains(line, b"required-checks begin");
            inside
        };
        if printed {
            names.extend(backticked(line));
        }
    }
    names.sort();
    names.dedup();
    names
}

/// Each match of ``\`[A-Za-z_][A-Za-z0-9_-]*( \([^`()]+\))?\` `` in the line, as `grep -oE` finds
/// them from the left, without its backticks.
fn backticked(line: &[u8]) -> Vec<Vec<u8>> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < line.len() {
        match name_at(&line[at..]) {
            Some((name, len)) => {
                found.push(name.to_vec());
                at += len;
            }
            None => at += 1,
        }
    }
    found
}

/// The name in backticks that starts the bytes, and the length of the match.
fn name_at(rest: &[u8]) -> Option<(&[u8], usize)> {
    if rest.first() != Some(&b'`')
        || !rest
            .get(1)
            .is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_')
    {
        return None;
    }
    let word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-';
    let mut end = 2 + rest[2..].iter().take_while(|b| word(b)).count();
    if rest[end..].starts_with(b" (") {
        let values = rest[end + 2..]
            .iter()
            .take_while(|&&b| !matches!(b, b'`' | b'(' | b')'))
            .count();
        let close = end + 2 + values;
        if values > 0 && rest[close..].starts_with(b")`") {
            end = close + 1;
        }
    }
    (rest.get(end) == Some(&b'`')).then(|| (&rest[1..end], end + 1))
}

/// The lines of `names` as `grep -x` reads `$(printf '%s\n' "${names[@]}")`: one empty line where
/// there are none, since `printf` prints a line break for no argument.
fn listed(names: &[Vec<u8>]) -> Vec<&[u8]> {
    if names.is_empty() {
        vec![b""]
    } else {
        names.iter().map(Vec::as_slice).collect()
    }
}

/// The report, as the script writes it on the standard output: the line that the repository
/// matches, or the count of the points that differ and a line for each, in the script's order,
/// the two points of Dependabot after the script's (API-repo-settings-reads-dependabot §4).
pub fn report(
    repo: &str,
    expected: &[Vec<u8>],
    rules: &Answer,
    push: &Answer,
    pvr: &Answer,
    alerts: &Answer,
    updates: &Answer,
) -> Vec<u8> {
    let mut findings: Vec<Vec<u8>> = Vec::new();
    let all = kept(&rules.out);
    if !rules.ok {
        findings.push(b"main: the rules in effect could not be read".to_vec());
    } else if all.is_empty() {
        findings.push(
            "main: no ruleset is in effect — set up the ruleset under CONTRIBUTING.md → \
             Repository settings"
                .as_bytes()
                .to_vec(),
        );
    } else {
        let lines: Vec<&[u8]> = all.split(|&b| b == b'\n').collect();
        rule_points(&lines, expected, &mut findings);
    }
    match kept(&push.out).as_slice() {
        b"enabled" => {}
        b"unreadable" | b"" => findings.push(
            "secret scanning: push protection could not be read — GitHub shows it to an admin \
             of the repository only"
                .as_bytes()
                .to_vec(),
        ),
        other => findings.push([&b"secret scanning: push protection is "[..], other].concat()),
    }
    match kept(&pvr.out).as_slice() {
        b"true" => {}
        b"false" => findings.push(b"private vulnerability reporting is disabled".to_vec()),
        _ => findings.push(b"private vulnerability reporting could not be read".to_vec()),
    }
    findings.extend(dependabot_points(alerts, updates));
    if findings.is_empty() {
        return format!(
            "{NAME}: {repo} matches CONTRIBUTING.md → Repository settings — nothing to report.\n"
        )
        .into_bytes();
    }
    let mut out = format!(
        "{NAME}: {repo} differs from CONTRIBUTING.md → Repository settings in {} point(s):\n",
        findings.len()
    )
    .into_bytes();
    for finding in findings {
        out.extend_from_slice(b"  - ");
        out.extend_from_slice(&finding);
        out.push(b'\n');
    }
    out
}

/// The points of Dependabot alerts and Dependabot security updates, each expected on whatever
/// `CONTRIBUTING.md` says (API-repo-settings-reads-dependabot §2, §3, §5). GitHub answers a
/// setting that is off as it answers a token that may not read it, so a point names both.
fn dependabot_points(alerts: &Answer, updates: &Answer) -> Vec<Vec<u8>> {
    let mut findings = Vec::new();
    if !alerts.ok {
        findings.push(b"Dependabot alerts are off, or could not be read".to_vec());
    }
    let line = kept(&updates.out);
    match line.as_slice() {
        _ if !updates.ok => {
            findings.push(b"Dependabot security updates are off, or could not be read".to_vec());
        }
        b"true false" => {}
        b"true true" => findings.push(b"Dependabot security updates are paused".to_vec()),
        off if off.starts_with(b"false ") => {
            findings.push(b"Dependabot security updates are off".to_vec());
        }
        _ => findings.push(b"Dependabot security updates are off, or could not be read".to_vec()),
    }
    findings
}

/// The lines of the rules that start with `prefix`, as `grep "^<prefix>"` finds them.
fn starting<'a>(lines: &'a [&'a [u8]], prefix: &'a [u8]) -> impl Iterator<Item = &'a [u8]> {
    lines.iter().copied().filter(move |l| l.starts_with(prefix))
}

/// The points of the rules in effect on `main`, where there are any. GitHub applies the strictest
/// of several rules: the merge methods every one allows, the Code Owners review and an up-to-date
/// branch where any requires them, and every check any names.
fn rule_points(lines: &[&[u8]], expected: &[Vec<u8>], findings: &mut Vec<Vec<u8>>) {
    let exactly = |line: &[u8]| lines.contains(&line);
    pull_request_points(lines, findings);
    check_points(lines, expected, findings);
    // Two rules that make a merge commit impossible whatever the pull request rule allows.
    if exactly(b"required_linear_history") {
        findings.push(b"main: a linear history is required, which refuses merge commits".to_vec());
    }
    for line in starting(lines, b"merge_queue\t") {
        let (_, method) = bash::read_tab_pair(line);
        if method != b"MERGE" {
            findings.push(
                [
                    &b"main: the merge queue merges by '"[..],
                    &method,
                    b"', not by merge commit",
                ]
                .concat(),
            );
        }
    }
    if !exactly(b"non_fast_forward") {
        findings.push(b"main: force pushes are not blocked".to_vec());
    }
    if !exactly(b"deletion") {
        findings.push(b"main: the branch's deletion is not blocked".to_vec());
    }
}

/// The points of the pull request rules: none required, a merge method beside the merge commit,
/// and the Code Owners review off.
fn pull_request_points(lines: &[&[u8]], findings: &mut Vec<Vec<u8>>) {
    if starting(lines, b"pull_request\t").next().is_none() {
        findings.push(b"main: no pull request is required".to_vec());
        return;
    }
    let mut methods: Vec<&[u8]> = vec![b"merge", b"rebase", b"squash"];
    let mut codeowners = false;
    for line in starting(lines, b"pull_request\t") {
        let (_, allowed, owners) = bash::read_tab_fields(line);
        let allowed = [&b","[..], &allowed, b","].concat();
        methods.retain(|m| bash::contains(&allowed, &[b",", *m, b","].concat()));
        codeowners |= owners == b"true";
    }
    let methods = methods.join(&b","[..]);
    if methods != b"merge" {
        let shown: &[u8] = if methods.is_empty() {
            b"none"
        } else {
            &methods
        };
        findings.push(
            [
                &b"main: the merge methods are '"[..],
                shown,
                b"', not merge commit only",
            ]
            .concat(),
        );
    }
    if !codeowners {
        findings.push(
            b"main: the Code Owners review is not required (expected without a second \
              maintainer)"
                .to_vec(),
        );
    }
}

/// The points of the required status checks against the names of `CONTRIBUTING.md`.
fn check_points(lines: &[&[u8]], expected: &[Vec<u8>], findings: &mut Vec<Vec<u8>>) {
    let mut actual: Vec<Vec<u8>> = starting(lines, b"check\t")
        .map(|l| l[b"check\t".len()..].to_vec())
        .collect();
    actual.sort();
    actual.dedup();
    if starting(lines, b"strict\t").next().is_none() {
        findings.push(
            [
                "main: no status checks are required — CONTRIBUTING.md names: ".as_bytes(),
                &expected.join(&b" "[..]),
            ]
            .concat(),
        );
        return;
    }
    if !lines.contains(&&b"strict\ttrue"[..]) {
        findings.push(b"main: a branch need not be up to date with main before it merges".to_vec());
    }
    let required = listed(&actual);
    for name in expected {
        if !required.contains(&name.as_slice()) {
            findings.push(
                [
                    &b"main: the required checks lack '"[..],
                    name,
                    b"', which CONTRIBUTING.md names",
                ]
                .concat(),
            );
        }
    }
    let named = listed(expected);
    for name in &actual {
        if !named.contains(&name.as_slice()) {
            findings.push(
                [
                    &b"main: the required check '"[..],
                    name,
                    b"' is not among those CONTRIBUTING.md names",
                ]
                .concat(),
            );
        }
    }
}

#[cfg(test)]
mod tests;
