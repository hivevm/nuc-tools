//! The counting of `nuc measure`: the tokens a harness's sessions read and wrote, as the Measures
//! line of a hand-off counts them, and where they went (API-reads-outside-without-repo-links).
//! Pure: the shell reads the transcripts and hands their bytes over, an adapter per harness turns
//! them into requests and tool outputs, and the counting knows no harness.

pub mod claude_code;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The tokens of one request as the harness reports them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    /// The input tokens not read from the cache.
    pub input: u64,
    /// The input tokens read from the cache.
    pub cache_read: u64,
    /// The input tokens written to the cache.
    pub cache_written: u64,
    /// The output tokens.
    pub output: u64,
}

impl Usage {
    /// What the request read and wrote: the four counts summed.
    #[must_use]
    pub fn total(self) -> u64 {
        // `add` refuses a usage whose four counts sum past u64, so this sum does not saturate on a
        // usage `measure` returns.
        self.input
            .saturating_add(self.cache_read)
            .saturating_add(self.cache_written)
            .saturating_add(self.output)
    }

    /// What the request read: its context, from the cache or not.
    #[must_use]
    pub fn read(self) -> u64 {
        self.input
            .saturating_add(self.cache_read)
            .saturating_add(self.cache_written)
    }

    /// Each count the larger of the two: the lines of one request may report it as it streams,
    /// so the largest count of each is the request's.
    #[must_use]
    fn largest(self, other: Self) -> Self {
        Self {
            input: self.input.max(other.input),
            cache_read: self.cache_read.max(other.cache_read),
            cache_written: self.cache_written.max(other.cache_written),
            output: self.output.max(other.output),
        }
    }

    /// The counts of both summed, none where a sum, or the total of the four, overflows.
    fn add(self, other: Self) -> Option<Self> {
        let sum = Self {
            input: self.input.checked_add(other.input)?,
            cache_read: self.cache_read.checked_add(other.cache_read)?,
            cache_written: self.cache_written.checked_add(other.cache_written)?,
            output: self.output.checked_add(other.output)?,
        };
        sum.input
            .checked_add(sum.cache_read)?
            .checked_add(sum.cache_written)?
            .checked_add(sum.output)?;
        Some(sum)
    }
}

/// Where a line was written: the session, and the subagent of that session, none for the
/// session's own lines.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Source {
    pub session: String,
    pub subagent: Option<String>,
}

/// One line that reports a request of the model: its identifier, the branch the session was on,
/// its time, where it was written, and the usage it reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: String,
    /// The transcript and line it stands at, `<name>:<line>`, for a refusal.
    pub at: String,
    pub branch: String,
    pub time: Option<String>,
    pub source: Source,
    /// The number of its line in the transcript, which orders what one source wrote.
    pub line: u64,
    pub usage: Usage,
}

/// The output of one tool call, by the tool's name and its size in bytes, never its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolOutput {
    pub tool: String,
    /// The transcript and line it stands at, `<name>:<line>`, for a refusal.
    pub at: String,
    pub size: u64,
    pub branch: String,
    pub time: Option<String>,
    pub source: Source,
    /// The number of its line in the transcript.
    pub line: u64,
}

/// What a line says of a skill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillStep {
    /// The skill was invoked: the requests from here on are its.
    Invoked,
    /// Bytes of its files came into the context.
    Loaded(u64),
}

/// A line that invokes a skill or loads a file of it, by the skill's name, never by its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillUse {
    /// The name as `skill_name` gives it.
    pub skill: String,
    /// The harness's identifier of what it stands in, which a copy of the line in another
    /// transcript shares; none where it has none.
    pub id: Option<String>,
    pub step: SkillStep,
    /// The transcript and line it stands at, `<name>:<line>`, for a refusal.
    pub at: String,
    pub branch: String,
    pub time: Option<String>,
    pub source: Source,
    /// The number of its line in the transcript.
    pub line: u64,
}

/// What an adapter reads out of a transcript.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub requests: Vec<Request>,
    pub tool_outputs: Vec<ToolOutput>,
    pub skills: Vec<SkillUse>,
    /// Where a context was compacted: what stood in it before is read no more as it stood.
    pub compactions: Vec<(Source, u64)>,
}

impl Lines {
    /// What another transcript reports, added.
    pub fn extend(&mut self, other: Self) {
        self.requests.extend(other.requests);
        self.tool_outputs.extend(other.tool_outputs);
        self.skills.extend(other.skills);
        self.compactions.extend(other.compactions);
    }
}

/// The name of a skill that has none of the form `skill_name` takes.
pub const UNNAMED: &str = "unknown";

/// The name of a skill as a measure may print it: 1 to 64 lower-case ASCII letters, digits, `-`,
/// `_`, and `:`, which parts a plugin from its skill. Any other text is `unknown`, since it comes
/// from a tool's input and might be anything.
#[must_use]
pub fn skill_name(text: &str) -> &str {
    let fits = (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_:".contains(&b));
    if fits { text } else { UNNAMED }
}

/// A subagent as its harness names it: its type and the description it was started with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subagent {
    pub kind: String,
    pub description: String,
}

/// The harnesses whose transcripts `nuc measure` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harness {
    ClaudeCode,
}

impl Harness {
    /// The harness an option names, none for a name `nuc` knows no adapter for.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        (name == "claude-code").then_some(Self::ClaudeCode)
    }

    /// The requests and tool outputs the lines of one transcript report, written at `source`.
    /// `name` names the transcript in a refusal.
    ///
    /// # Errors
    ///
    /// The refusal, which names the file and the line and nothing of the transcript's text.
    pub fn lines(self, name: &str, bytes: &[u8], source: &Source) -> Result<Lines, String> {
        match self {
            Self::ClaudeCode => claude_code::lines(name, bytes, source),
        }
    }

    /// The subagent its harness describes in `bytes`, none where they do not describe one.
    #[must_use]
    pub fn subagent(self, bytes: &[u8]) -> Option<Subagent> {
        match self {
            Self::ClaudeCode => claude_code::subagent(bytes),
        }
    }
}

/// An instant in UTC, `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS[.f…]]Z`, in the one form
/// `YYYY-MM-DDTHH:MM:SS.fff` that orders as its text does; none for another form.
#[must_use]
pub fn instant(text: &str) -> Option<String> {
    let form = b"dddd-dd-ddTdd:dd:dd.";
    let bytes = text.as_bytes();
    let fits = |n: usize| {
        n <= bytes.len()
            && bytes[..n].iter().zip(form).all(|(&b, &f)| {
                if f == b'd' {
                    b.is_ascii_digit()
                } else {
                    b == f
                }
            })
    };
    let two = |at: usize| (bytes[at] - b'0') * 10 + (bytes[at + 1] - b'0');
    let real = |n: usize| {
        (1..=12).contains(&two(5))
            && (1..=days_in(two(5), &bytes[..4])).contains(&two(8))
            && (n < 16 || (two(11) < 24 && two(14) < 60))
            && (n < 19 || two(17) < 60)
    };
    if bytes.len() == 10 && fits(10) {
        return real(10).then(|| format!("{text}T00:00:00.000"));
    }
    let time = text.strip_suffix('Z')?;
    let canonical = match time.len() {
        16 if fits(16) => Some(format!("{time}:00.000")),
        19 if fits(19) => Some(format!("{time}.000")),
        n if n > 20 && fits(20) && time[20..].bytes().all(|b| b.is_ascii_digit()) => {
            let fraction: String = time[20..].chars().chain("000".chars()).take(3).collect();
            Some(format!("{}{fraction}", &time[..20]))
        }
        _ => None,
    }?;
    real(time.len()).then_some(canonical)
}

/// The days of the month in the year, its four digits given.
fn days_in(month: u8, year: &[u8]) -> u8 {
    let year = year.iter().fold(0u32, |n, &b| n * 10 + u32::from(b - b'0'));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The requests and tool outputs that count: on one of the branches, and inside the time range,
/// from `since` on and before `until`, where one is given, each in the form `instant` gives.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    pub branches: Vec<String>,
    pub since: Option<String>,
    pub until: Option<String>,
}

impl Selection {
    /// Whether a line on `branch` at `time` counts.
    ///
    /// # Errors
    ///
    /// A time range is given and the line has no time of the form `instant` reads.
    fn takes(&self, branch: &str, time: Option<&str>, at: &str) -> Result<bool, String> {
        if !self.branches.iter().any(|b| b == branch) {
            return Ok(false);
        }
        if self.since.is_none() && self.until.is_none() {
            return Ok(true);
        }
        let time = time.and_then(instant).ok_or_else(|| {
            format!(
                "{at}: a line without a time of the form 2026-01-31T12:00:00.000Z, so the time range cannot be applied — not decided"
            )
        })?;
        let after = self
            .since
            .as_deref()
            .is_none_or(|since| time.as_str() >= since);
        let before = self
            .until
            .as_deref()
            .is_none_or(|until| time.as_str() < until);
        Ok(after && before)
    }
}

/// What the calls of one tool returned, and what their outputs cost while they stayed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolCost {
    pub calls: u64,
    pub bytes: u64,
    /// The bytes of each output times the requests that carried it.
    pub carried: u64,
}

/// A tool output with the selected requests of its source that follow it up to the next
/// compaction: each read it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    pub output: ToolOutput,
    pub requests: u64,
}

impl Carried {
    /// The bytes read again: an estimate, since a harness may drop an output without a trace.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.output.size.saturating_mul(self.requests)
    }
}

/// What a skill cost: its invocations, the bytes of its files loaded, and the tokens of the
/// requests from an invocation to the next one in the same transcript, or to its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkillCost {
    pub invocations: u64,
    pub bytes: u64,
    pub usage: Usage,
}

/// What the selected requests and tool outputs read, wrote, and returned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Measures {
    /// The tokens of every request, each counted once.
    pub total: Usage,
    /// The tokens by where they were written: a session's own, and each of its subagents'.
    pub by_source: BTreeMap<Source, Usage>,
    /// The tokens the first request of each source read: its context before any work.
    pub first_context: BTreeMap<Source, u64>,
    /// By tool name, its calls, the bytes of their outputs, and what carrying them cost.
    pub by_tool: BTreeMap<String, ToolCost>,
    /// By skill, what it cost; under none, the requests before any skill.
    pub by_skill: BTreeMap<Option<String>, SkillCost>,
    /// Each tool output, the largest first.
    pub outputs: Vec<Carried>,
    /// The branches of the selection that selected a request.
    pub branches: BTreeSet<String>,
}

/// The measures of the selection, each request counted once with the largest usage its lines
/// report; its first line decides whether it is selected, on its branch and in the time range, and
/// where it was written. None where no request counts.
///
/// # Errors
///
/// A line the selection cannot place in its time range.
pub fn measure(lines: &Lines, selection: &Selection) -> Result<Option<Measures>, String> {
    let mut requests: BTreeMap<&str, (&Request, Usage)> = BTreeMap::new();
    let mut firsts: BTreeMap<&Source, &Request> = BTreeMap::new();
    for request in &lines.requests {
        let entry = requests
            .entry(&request.id)
            .or_insert((request, Usage::default()));
        entry.1 = entry.1.largest(request.usage);
        let first = firsts.entry(&request.source).or_insert(request);
        if request.line < first.line {
            *first = request;
        }
    }
    let contexts: BTreeMap<&Source, u64> = firsts
        .into_iter()
        .map(|(source, first)| (source, requests[first.id.as_str()].1.read()))
        .collect();
    let invoked = by_line(lines.skills.iter().filter_map(|used| {
        (used.step == SkillStep::Invoked).then_some((&used.source, used.line, &used.skill))
    }));
    let mut selected = Vec::new();
    for (first, usage) in requests.into_values() {
        if selection.takes(&first.branch, first.time.as_deref(), &first.at)? {
            selected.push((first, usage));
        }
    }
    if selected.is_empty() {
        return Ok(None);
    }
    let overflow =
        || "the counts of the selection sum past what nuc can count — not decided".to_owned();
    let mut measures = Measures::default();
    for &(first, usage) in &selected {
        let source = &first.source;
        measures.branches.insert(first.branch.clone());
        measures.total = measures.total.add(usage).ok_or_else(overflow)?;
        let entry = measures.by_source.entry(source.clone()).or_default();
        *entry = entry.add(usage).ok_or_else(overflow)?;
        measures
            .first_context
            .insert(source.clone(), contexts[source]);
        let skill = invoked.get(source).and_then(|steps| {
            let before = steps.partition_point(|&(line, _)| line < first.line);
            before.checked_sub(1).map(|at| steps[at].1.clone())
        });
        let cost = measures.by_skill.entry(skill).or_default();
        cost.usage = cost.usage.add(usage).ok_or_else(overflow)?;
    }
    let mut counted = BTreeSet::new();
    for used in &lines.skills {
        if selection.takes(&used.branch, used.time.as_deref(), &used.at)? {
            let invokes = used.step == SkillStep::Invoked;
            if used.id.is_some() && !counted.insert((&used.id, invokes)) {
                continue;
            }
            let cost = measures
                .by_skill
                .entry(Some(used.skill.clone()))
                .or_default();
            match used.step {
                SkillStep::Invoked => cost.invocations += 1,
                SkillStep::Loaded(bytes) => cost.bytes = cost.bytes.saturating_add(bytes),
            }
        }
    }
    let turns = by_line(
        selected
            .iter()
            .map(|(first, _)| (&first.source, first.line, ())),
    );
    let compacted = by_line(
        lines
            .compactions
            .iter()
            .map(|(source, line)| (source, *line, ())),
    );
    for output in &lines.tool_outputs {
        if selection.takes(&output.branch, output.time.as_deref(), &output.at)? {
            let end = compacted
                .get(&output.source)
                .and_then(|at| at.get(at.partition_point(|&(line, ())| line <= output.line)))
                .map_or(u64::MAX, |&(line, ())| line);
            let requests = turns.get(&output.source).map_or(0, |at| {
                at.partition_point(|&(line, ())| line < end)
                    .saturating_sub(at.partition_point(|&(line, ())| line <= output.line))
            });
            let carried = Carried {
                output: output.clone(),
                requests: u64::try_from(requests).unwrap_or(u64::MAX),
            };
            let cost = measures.by_tool.entry(output.tool.clone()).or_default();
            cost.calls += 1;
            cost.bytes = cost.bytes.saturating_add(output.size);
            cost.carried = cost.carried.saturating_add(carried.bytes());
            measures.outputs.push(carried);
        }
    }
    measures.outputs.sort_by(|a, b| {
        (b.output.size.cmp(&a.output.size)).then(a.output.source.cmp(&b.output.source))
    });
    Ok(Some(measures))
}

/// The values by their source, each with its line, in the order of the lines.
fn by_line<'a, T>(
    items: impl Iterator<Item = (&'a Source, u64, T)>,
) -> BTreeMap<&'a Source, Vec<(u64, T)>> {
    let mut sorted: BTreeMap<&Source, Vec<(u64, T)>> = BTreeMap::new();
    for (source, line, value) in items {
        sorted.entry(source).or_default().push((line, value));
    }
    for values in sorted.values_mut() {
        values.sort_by_key(|&(line, _)| line);
    }
    sorted
}

/// How many of the costliest subagents and of the tool outputs the breakdown names.
const NAMED: usize = 3;

/// The breakdown of the measures: each session's own tokens and each subagent's, in the four parts
/// the harness reports; the context each began with; each tool's calls, output bytes, and bytes
/// carried; each skill's invocations, file bytes, and tokens, and the tokens before any skill; the
/// costliest subagents; and the largest tool outputs and those that cost most to carry.
/// Subagents are named by type and description, as `subagents` gives them by source, skills by
/// `skill_name`, and nothing else of a transcript is named.
#[must_use]
pub fn breakdown(measures: &Measures, subagents: &BTreeMap<Source, Subagent>) -> String {
    let mut text = String::new();
    let name = |source: &Source| {
        let session = printable(&source.session);
        match (&source.subagent, subagents.get(source)) {
            (None, _) => format!("session {session}"),
            (Some(id), None) => format!("  subagent {} in session {session}", printable(id)),
            (Some(_), Some(agent)) => format!(
                "  subagent {} \"{}\" in session {session}",
                printable(&agent.kind),
                printable(&agent.description)
            ),
        }
    };
    for (source, usage) in &measures.by_source {
        let _ = writeln!(
            text,
            "{}: input {} cache read {} cache written {} output {}",
            name(source),
            usage.input,
            usage.cache_read,
            usage.cache_written,
            usage.output
        );
    }
    let _ = writeln!(text, "context at the first request:");
    for (source, tokens) in &measures.first_context {
        let _ = writeln!(text, "  {}: {tokens} tokens", name(source).trim_start());
    }
    for (tool, cost) in &measures.by_tool {
        let _ = writeln!(
            text,
            "tool {}: calls {} output {} bytes carried {} bytes",
            printable(tool),
            cost.calls,
            cost.bytes,
            cost.carried
        );
    }
    for (skill, cost) in &measures.by_skill {
        let tokens = cost.usage.total();
        let _ = match skill {
            Some(skill) => writeln!(
                text,
                "skill {}: invoked {} files {} bytes tokens {tokens}",
                printable(skill),
                cost.invocations,
                cost.bytes
            ),
            None => writeln!(text, "before any skill: tokens {tokens}"),
        };
    }
    let mut costliest: Vec<(&Source, &Usage)> = measures
        .by_source
        .iter()
        .filter(|(source, _)| source.subagent.is_some())
        .collect();
    costliest.sort_by(|a, b| b.1.total().cmp(&a.1.total()).then(a.0.cmp(b.0)));
    let _ = writeln!(text, "costliest subagents:");
    for (source, usage) in costliest.into_iter().take(NAMED) {
        let _ = writeln!(text, "{}: {}", name(source), usage.total());
    }
    let _ = writeln!(text, "largest tool outputs:");
    for Carried { output, .. } in measures.outputs.iter().take(NAMED) {
        let _ = writeln!(
            text,
            "  {} in session {}: {} bytes",
            printable(&output.tool),
            printable(&output.source.session),
            output.size
        );
    }
    let mut carried: Vec<&Carried> = measures.outputs.iter().collect();
    carried.sort_by_key(|carried| std::cmp::Reverse(carried.bytes()));
    let _ = writeln!(text, "costliest tool outputs to carry:");
    for carried in carried.into_iter().take(NAMED) {
        let _ = writeln!(
            text,
            "  {} in session {}: {} bytes over {} requests, {} bytes",
            printable(&carried.output.tool),
            printable(&carried.output.source.session),
            carried.output.size,
            carried.requests,
            carried.bytes()
        );
    }
    text
}

/// A draft of a template finding in the five fields of the template's issue form for findings,
/// for the human to complete and send. `release` is the Template release the README names, none
/// where it names none. Measures carries the tokens, their four parts, and the tools and sizes of
/// the largest outputs, an MCP tool as `mcp`, and nothing else: no session, subagent, branch, path,
/// or MCP server leaves with it (NUC-template-learns-from-projects).
#[must_use]
pub fn finding(measures: &Measures, release: Option<&str>) -> String {
    let total = measures.total;
    let largest: Vec<String> = measures
        .outputs
        .iter()
        .take(NAMED)
        .map(|Carried { output, .. }| {
            format!("{} {} bytes", public_tool(&output.tool), output.size)
        })
        .collect();
    let largest = if largest.is_empty() {
        "none".to_owned()
    } else {
        largest.join(", ")
    };
    let release = release.map_or_else(
        || "none: the README names no Template release".to_owned(),
        printable,
    );
    format!(
        "## Template release\n\n{release}\n\n\
         ## Concerns\n\n<!-- The rule, file, or skill of the template. -->\n\n\
         ## Finding\n\n<!-- What the work met. -->\n\n\
         ## Measures\n\n\
         {} (input {}, cache read {}, cache written {}, output {})\n\
         largest tool outputs: {largest}\n\n\
         ## Proposal\n\n<!-- What the template changes. -->\n\n",
        line(total.total()),
        total.input,
        total.cache_read,
        total.cache_written,
        total.output,
    )
}

/// A tool's name as a finding may carry it: an MCP tool, `mcp__<server>__<tool>`, as `mcp`, since
/// its server is the project's own; a harness's built-in tool by its name.
fn public_tool(tool: &str) -> String {
    if tool.starts_with("mcp__") {
        "mcp".to_owned()
    } else {
        printable(tool)
    }
}

/// The text with every control character a space, so that a description stays on its line.
fn printable(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// The tokens split as a hand-off writes them: the fresh ones, the input, the cache written, and
/// the output, and the cache reads, which sum to the tokens of `line`.
#[must_use]
pub fn split(usage: Usage) -> String {
    let fresh = usage
        .input
        .saturating_add(usage.cache_written)
        .saturating_add(usage.output);
    format!("tokens {fresh} + {} cached", usage.cache_read)
}

/// The part of the Measures line `nuc measure` prints, ready to paste.
#[must_use]
pub fn line(tokens: u64) -> String {
    format!("tokens {tokens}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(session: &str, subagent: Option<&str>) -> Source {
        Source {
            session: session.to_owned(),
            subagent: subagent.map(str::to_owned),
        }
    }

    fn request(id: &str, branch: &str, time: &str, at: Source, output: u64) -> Request {
        Request {
            id: id.to_owned(),
            at: format!("t.jsonl:{id}"),
            branch: branch.to_owned(),
            time: Some(time.to_owned()),
            source: at,
            line: 1,
            usage: Usage {
                input: 1,
                cache_read: 10,
                cache_written: 100,
                output,
            },
        }
    }

    fn on(branches: &[&str]) -> Selection {
        Selection {
            branches: branches.iter().map(|b| (*b).to_owned()).collect(),
            ..Selection::default()
        }
    }

    const T: &str = "2026-11-16T10:00:00.000Z";

    fn total(lines: &Lines, selection: &Selection) -> Option<u64> {
        measure(lines, selection)
            .expect("placed")
            .map(|m| m.total.total())
    }

    #[test]
    fn a_request_over_several_lines_counts_once_at_its_largest_usage() {
        let s = source("s", None);
        let requests = vec![
            request("r", "b", T, s.clone(), 8),
            request("r", "b", T, s.clone(), 935),
            request("r", "b", T, s, 900),
        ];
        let lines = Lines {
            requests,
            ..Lines::default()
        };
        assert_eq!(total(&lines, &on(&["b"])), Some(1 + 10 + 100 + 935));
    }

    #[test]
    fn the_branches_and_the_time_range_select() {
        let s = source("s", None);
        let requests = vec![
            request("r1", "a", "2026-11-15T23:59:59.999Z", s.clone(), 1),
            request("r2", "b", "2026-11-16T00:00:00.000Z", s.clone(), 2),
            request("r3", "c", "2026-11-17T00:00:00.000Z", s, 3),
        ];
        let lines = Lines {
            requests,
            ..Lines::default()
        };
        assert_eq!(total(&lines, &on(&["a", "c"])), Some(111 * 2 + 1 + 3));
        assert_eq!(total(&lines, &on(&["d"])), None);
        let some = measure(&lines, &on(&["a", "d"]))
            .expect("placed")
            .expect("counted");
        assert_eq!(some.branches, BTreeSet::from(["a".to_owned()]));
        let day = Selection {
            since: instant("2026-11-16"),
            until: instant("2026-11-17"),
            ..on(&["a", "b", "c"])
        };
        assert_eq!(total(&lines, &day), Some(111 + 2));
    }

    #[test]
    fn a_request_whose_lines_straddle_the_range_is_decided_by_its_first() {
        let s = source("s", None);
        let requests = vec![
            request("r", "b", "2026-11-16T23:59:59.000Z", s.clone(), 1),
            request("r", "b", "2026-11-17T00:00:01.000Z", s, 50),
        ];
        let lines = Lines {
            requests,
            ..Lines::default()
        };
        let day = Selection {
            until: instant("2026-11-17"),
            ..on(&["b"])
        };
        assert_eq!(total(&lines, &day), Some(111 + 50));
        let next = Selection {
            since: instant("2026-11-17"),
            ..on(&["b"])
        };
        assert_eq!(total(&lines, &next), None);
    }

    #[test]
    fn a_request_whose_lines_carry_two_branches_counts_on_the_branch_of_its_first_line() {
        let s = source("s", None);
        let requests = vec![
            request("r", "main", T, s.clone(), 1),
            request("r", "feat/x", T, s, 50),
        ];
        let lines = Lines {
            requests,
            ..Lines::default()
        };
        let measures = measure(&lines, &on(&["main", "feat/x"]))
            .expect("placed")
            .expect("counted");
        assert_eq!(measures.total.total(), 111 + 50);
        assert_eq!(measures.branches, BTreeSet::from(["main".to_owned()]));
        assert_eq!(total(&lines, &on(&["feat/x"])), None);
    }

    #[test]
    fn a_time_range_refuses_a_line_without_its_time() {
        let mut r = request("r", "b", T, source("s", None), 1);
        r.time = None;
        let lines = Lines {
            requests: vec![r],
            ..Lines::default()
        };
        let range = Selection {
            since: instant("2026-01-01"),
            ..on(&["b"])
        };
        let refusal = measure(&lines, &range).expect_err("refused");
        assert!(
            refusal.starts_with("t.jsonl:r: a line without a time"),
            "{refusal}"
        );
        assert_eq!(total(&lines, &on(&["b"])), Some(112));
    }

    #[test]
    fn an_instant_is_a_date_or_a_utc_time() {
        for (text, form) in [
            ("2026-11-16", "2026-11-16T00:00:00.000"),
            ("2026-11-16T10:00Z", "2026-11-16T10:00:00.000"),
            ("2026-11-16T10:00:05Z", "2026-11-16T10:00:05.000"),
            ("2026-11-16T10:00:05.5Z", "2026-11-16T10:00:05.500"),
            (T, "2026-11-16T10:00:00.000"),
        ] {
            assert_eq!(instant(text).as_deref(), Some(form), "{text}");
        }
        assert!(instant("2026-11-16T10:00Z") > instant("2026-11-16T09:59:59.999Z"));
        for bad in [
            "2026-02-29",
            "2026-04-31",
            "2026-13-01",
            "2026-11-32",
            "2026-11-16T24:00Z",
            "2026-11-16T10:60Z",
            "2026-11-6",
            "2026-11-16T10:00",
            "2026-11-16T10:00:00+01:00",
            "yesterday",
            "",
        ] {
            assert_eq!(instant(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_breakdown_sums_to_the_total_and_names_the_costliest() {
        let (own, agent) = (source("s", None), source("s", Some("agent-x")));
        let requests = vec![
            request("r1", "b", T, own.clone(), 1),
            request("r2", "b", T, agent.clone(), 1000),
        ];
        let tool_outputs = vec![ToolOutput {
            tool: "Bash".to_owned(),
            at: "t.jsonl:3".to_owned(),
            size: 42,
            branch: "b".to_owned(),
            time: Some(T.to_owned()),
            source: own,
            line: 3,
        }];
        let lines = Lines {
            requests,
            tool_outputs,
            ..Lines::default()
        };
        let measures = measure(&lines, &on(&["b"]))
            .expect("placed")
            .expect("counted");
        let sum: u64 = measures.by_source.values().map(|u| u.total()).sum();
        assert_eq!(sum, measures.total.total());
        let names = BTreeMap::from([(
            agent,
            Subagent {
                kind: "review".to_owned(),
                description: "line\none".to_owned(),
            },
        )]);
        let text = breakdown(&measures, &names);
        assert!(
            text.contains("session s: input 1 cache read 10 cache written 100 output 1\n"),
            "{text}"
        );
        assert!(text.contains(
            "  subagent review \"line one\" in session s: input 1 cache read 10 cache written 100 output 1000\n"
        ));
        assert!(
            text.contains("tool Bash: calls 1 output 42 bytes carried 0 bytes\n"),
            "{text}"
        );
        assert!(
            text.contains(
                "costliest subagents:\n  subagent review \"line one\" in session s: 1111\n"
            )
        );
        assert!(
            text.contains("largest tool outputs:\n  Bash in session s: 42 bytes\n"),
            "{text}"
        );
    }

    /// A session that invokes `a` on line 3 and `b` on line 8, is compacted on line 6, and moves to
    /// another branch for its last request.
    fn worked() -> Lines {
        let s = source("s", None);
        let at = |line: u64, branch: &str| Request {
            line,
            ..request(&format!("r{line}"), branch, T, s.clone(), 1)
        };
        let output = |line: u64, size: u64| ToolOutput {
            tool: "Bash".to_owned(),
            at: format!("t.jsonl:{line}"),
            size,
            branch: "b".to_owned(),
            time: Some(T.to_owned()),
            source: s.clone(),
            line,
        };
        let skill = |line: u64, name: &str, step: SkillStep| SkillUse {
            skill: name.to_owned(),
            id: Some(format!("t{line}")),
            step,
            at: format!("t.jsonl:{line}"),
            branch: "b".to_owned(),
            time: Some(T.to_owned()),
            source: s.clone(),
            line,
        };
        Lines {
            // Out of order, as the transcripts of a directory may be read.
            requests: vec![
                at(9, "b"),
                at(1, "b"),
                at(3, "b"),
                at(5, "b"),
                at(7, "b"),
                at(10, "c"),
            ],
            tool_outputs: vec![output(2, 10), output(4, 7), output(8, 100)],
            skills: vec![
                skill(8, "b", SkillStep::Invoked),
                skill(3, "a", SkillStep::Invoked),
                skill(4, "a", SkillStep::Loaded(7)),
            ],
            compactions: vec![(s.clone(), 6), (source("other", None), 4)],
        }
    }

    #[test]
    fn a_request_belongs_to_the_last_skill_invoked_before_it() {
        let measures = measure(&worked(), &on(&["b"]))
            .expect("placed")
            .expect("counted");
        let by_skill: Vec<(Option<&str>, u64, u64, u64)> = measures
            .by_skill
            .iter()
            .map(|(skill, cost)| {
                let tokens = cost.usage.total();
                (skill.as_deref(), cost.invocations, cost.bytes, tokens)
            })
            .collect();
        // The request on line 3 makes the call that invokes `a`, so it is none of `a`'s.
        assert_eq!(
            by_skill,
            [
                (None, 0, 0, 2 * 112),
                (Some("a"), 1, 7, 2 * 112),
                (Some("b"), 1, 0, 112)
            ]
        );
        let sum: u64 = by_skill.iter().map(|row| row.3).sum();
        assert_eq!(sum, measures.total.total());
    }

    #[test]
    fn a_skill_invoked_on_another_branch_is_not_counted_but_its_requests_are_its() {
        let mut lines = worked();
        for used in &mut lines.skills {
            used.branch = "c".to_owned();
        }
        let measures = measure(&lines, &on(&["b"]))
            .expect("placed")
            .expect("counted");
        let a = measures.by_skill[&Some("a".to_owned())];
        assert_eq!((a.invocations, a.bytes, a.usage.total()), (0, 0, 224));
    }

    #[test]
    fn a_skill_whose_lines_stand_in_two_transcripts_counts_once() {
        let mut lines = worked();
        // One call invokes a skill and loads it.
        lines.skills[2].id = Some("t3".to_owned());
        for mut copy in lines.skills.clone() {
            copy.source = source("copy", None);
            lines.skills.push(copy);
        }
        let cost = |lines: &Lines| {
            let measures = measure(lines, &on(&["b"]))
                .expect("placed")
                .expect("counted");
            let a = measures.by_skill[&Some("a".to_owned())];
            (a.invocations, a.bytes)
        };
        assert_eq!(cost(&lines), (1, 7));
        // Without an identifier no line is known to be a copy.
        for used in &mut lines.skills {
            used.id = None;
        }
        assert_eq!(cost(&lines), (2, 14));
    }

    #[test]
    fn an_output_is_carried_by_each_selected_request_up_to_the_next_compaction() {
        let measures = measure(&worked(), &on(&["b"]))
            .expect("placed")
            .expect("counted");
        let carried: Vec<(u64, u64, u64)> = measures
            .outputs
            .iter()
            .map(|c| (c.output.line, c.requests, c.bytes()))
            .collect();
        // Line 2: the requests on 3 and 5; line 4: on 5; line 8: on 9, not on 10, another branch.
        assert_eq!(carried, [(8, 1, 100), (2, 2, 20), (4, 1, 7)]);
        assert_eq!(
            measures.by_tool["Bash"],
            ToolCost {
                calls: 3,
                bytes: 117,
                carried: 127
            }
        );
        let text = breakdown(&measures, &BTreeMap::new());
        assert!(
            text.contains(
                "costliest tool outputs to carry:\n  \
                 Bash in session s: 100 bytes over 1 requests, 100 bytes\n  \
                 Bash in session s: 10 bytes over 2 requests, 20 bytes\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn the_context_of_a_source_is_what_its_first_request_read() {
        let mut lines = worked();
        // The first line of the source is on a branch not selected, and grows as it streams.
        lines.requests[1].branch = "c".to_owned();
        lines.requests[1].usage.cache_read = 5000;
        let mut later = lines.requests[1].clone();
        (later.line, later.usage.cache_read) = (2, 6000);
        lines.requests.push(later);
        let measures = measure(&lines, &on(&["b"]))
            .expect("placed")
            .expect("counted");
        assert_eq!(
            measures.first_context,
            BTreeMap::from([(source("s", None), 1 + 6000 + 100)])
        );
        let text = breakdown(&measures, &BTreeMap::new());
        assert!(
            text.contains("context at the first request:\n  session s: 6101 tokens\n"),
            "{text}"
        );
        assert!(
            text.contains(
                "before any skill: tokens 112\nskill a: invoked 1 files 7 bytes tokens 224\n"
            ),
            "{text}"
        );
    }

    #[test]
    fn a_skill_is_named_only_by_a_name() {
        let long = "a".repeat(65);
        for (text, name) in [
            ("review", "review"),
            ("plugin:skill_2-b", "plugin:skill_2-b"),
            (&long[1..], &long[1..]),
            (&long, "unknown"),
            ("", "unknown"),
            ("Review", "unknown"),
            ("/etc/passwd", "unknown"),
            ("two words", "unknown"),
        ] {
            assert_eq!(skill_name(text), name);
        }
    }

    #[test]
    fn the_finding_fills_the_five_fields_and_carries_no_source() {
        let agent = source("session-x", Some("agent-y"));
        let lines = Lines {
            requests: vec![request("r1", "b", T, agent.clone(), 4)],
            tool_outputs: vec![ToolOutput {
                tool: "Read".to_owned(),
                at: "t.jsonl:2".to_owned(),
                size: 9,
                branch: "b".to_owned(),
                time: None,
                source: agent,
                line: 2,
            }],
            ..Lines::default()
        };
        let measures = measure(&lines, &on(&["b"]))
            .expect("placed")
            .expect("counted");
        let text = finding(&measures, Some("v0.11.1"));
        let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
        assert_eq!(
            headings,
            [
                "## Template release",
                "## Concerns",
                "## Finding",
                "## Measures",
                "## Proposal"
            ]
        );
        assert!(text.contains("## Template release\n\nv0.11.1\n"), "{text}");
        let measures_field = "## Measures\n\n\
                              tokens 115 (input 1, cache read 10, cache written 100, output 4)\n\
                              largest tool outputs: Read 9 bytes\n\n## Proposal";
        assert!(text.contains(measures_field), "{text}");
        assert_eq!(public_tool("mcp__acme__query"), "mcp");
        assert!(
            !text.contains("session-x") && !text.contains("agent-y") && !text.contains("t.jsonl")
        );
        assert!(finding(&measures, None).contains("none: the README names no Template release"));
    }

    #[test]
    fn counts_that_sum_past_u64_are_refused() {
        let s = source("s", None);
        let mut big = request("r1", "b", T, s.clone(), u64::MAX - 200);
        big.usage.input = 0;
        let lines = Lines {
            requests: vec![big, request("r2", "b", T, s, 1)],
            ..Lines::default()
        };
        assert!(measure(&lines, &on(&["b"])).is_err());
        assert_eq!(
            instant("2024-02-29").as_deref(),
            Some("2024-02-29T00:00:00.000")
        );
    }

    #[test]
    fn the_line_is_the_measures_part_to_paste() {
        assert_eq!(line(1234), "tokens 1234");
    }

    #[test]
    fn the_split_parts_fresh_tokens_from_cache_reads() {
        let usage = Usage {
            input: 1,
            cache_read: 10,
            cache_written: 100,
            output: 1000,
        };
        assert_eq!(split(usage), "tokens 1101 + 10 cached");
    }

    #[test]
    fn only_claude_code_is_a_harness() {
        assert_eq!(Harness::parse("claude-code"), Some(Harness::ClaudeCode));
        assert_eq!(Harness::parse("Claude Code"), None);
    }
}
