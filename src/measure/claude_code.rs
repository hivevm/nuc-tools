//! The adapter of Claude Code: its transcripts are JSON Lines, one object a line
//! (API-reads-outside-without-repo-links).
//!
//! - A line of type `assistant` reports a request of the model with its `requestId`, its
//!   `gitBranch`, its `timestamp`, and the usage in `message.usage`. One request spans several
//!   lines, each reporting its usage. Its `message.content` names the tool calls it makes, each
//!   `tool_use` with its `id` and `name`.
//! - A line of type `user` returns a call's output, a `tool_result` of `message.content` that names
//!   the call by `tool_use_id`. Only its size is read.
//! - A call of the tool `Skill` names the skill in its input's `skill`. The skill's text follows in
//!   a line of type `user` with `isMeta`, whose `sourceToolUseID` names the call. Without that
//!   field the human invoked the skill, and the line's `uuid` identifies it. The text opens with
//!   the skill's directory, which lies under one whose name ends in `skills`.
//! - A call of the tool `Read` whose `file_path` lies under `.agents/skills/<skill>/` or
//!   `.claude/skills/<skill>/` loads a file of that skill.
//! - A line of type `system` and subtype `compact_boundary` ends a context.
//! - A subagent's `agent-*.meta.json` names its `agentType` and `description`.
//!
//! Every other line and field is ignored. A refusal names the file and the line, never their text.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{Lines, Request, SkillStep, SkillUse, Source, Subagent, ToolOutput, Usage, skill_name};

/// The requests and tool outputs the transcript's lines report, written at `source`.
///
/// A line of the harness's own, with no request identifier and no token, is no request: Claude
/// Code writes such a line for a message it made up itself, as an interrupted turn.
///
/// # Errors
///
/// A line that is no JSON object, an `assistant` line without the usage, the four counts, or the
/// branch, and a line with tokens but no request identifier.
pub fn lines(name: &str, bytes: &[u8], source: &Source) -> Result<Lines, String> {
    let mut found = Lines::default();
    let mut tools: BTreeMap<String, Call> = BTreeMap::new();
    for (index, line) in bytes.split(|&b| b == b'\n').enumerate() {
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let at = format!("{name}:{}", index + 1);
        let object: Value = serde_json::from_slice(line)
            .map_err(|_| format!("{at}: a line that is no JSON — not decided"))?;
        if !object.is_object() {
            return Err(format!("{at}: a line that is no JSON object — not decided"));
        }
        let line = u64::try_from(index + 1).unwrap_or(u64::MAX);
        let text = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_owned);
        let used = |skill: String, id: Option<String>, step: SkillStep, branch: &str| SkillUse {
            skill,
            id,
            step,
            at: at.clone(),
            branch: branch.to_owned(),
            time: text("timestamp"),
            source: source.clone(),
            line,
        };
        match object.get("type").and_then(Value::as_str) {
            Some("assistant") => {
                let request = request(&object, &at, line, source)?;
                for (id, call) in calls(&object) {
                    if let (Use::Invokes(skill), Some(request)) = (&call.skill, &request) {
                        let (id, step) = (Some(id.clone()), SkillStep::Invoked);
                        found
                            .skills
                            .push(used(skill.clone(), id, step, &request.branch));
                    }
                    tools.insert(id, call);
                }
                found.requests.extend(request);
            }
            Some("system") if text("subtype").as_deref() == Some("compact_boundary") => {
                found.compactions.push((source.clone(), line));
            }
            Some("user") => {
                let results = results(&object);
                let skill = skill_text(&object);
                if results.is_empty() && skill.is_none() {
                    continue;
                }
                let branch = text("gitBranch").ok_or_else(|| {
                    let what = if skill.is_some() {
                        "the text of a skill"
                    } else {
                        "a tool's output"
                    };
                    format!("{at}: {what} without its gitBranch — not decided")
                })?;
                if let Some((skill, size)) = skill {
                    let call = text("sourceToolUseID");
                    let called = call.as_ref().and_then(|id| tools.get(id)).and_then(|call| {
                        match &call.skill {
                            Use::Invokes(skill) => Some(skill.clone()),
                            _ => None,
                        }
                    });
                    let id = call.or_else(|| text("uuid"));
                    if called.is_none() {
                        let (id, step) = (id.clone(), SkillStep::Invoked);
                        found.skills.push(used(skill.clone(), id, step, &branch));
                    }
                    let skill = called.unwrap_or(skill);
                    found
                        .skills
                        .push(used(skill, id, SkillStep::Loaded(size), &branch));
                }
                for (id, size) in results {
                    let call = tools.get(&id);
                    if let Some(Use::Reads(skill)) = call.map(|call| &call.skill) {
                        let (id, step) = (Some(id.clone()), SkillStep::Loaded(size));
                        found.skills.push(used(skill.clone(), id, step, &branch));
                    }
                    found.tool_outputs.push(ToolOutput {
                        tool: call.map_or_else(|| "unknown".to_owned(), |call| call.tool.clone()),
                        at: at.clone(),
                        size,
                        branch: branch.clone(),
                        time: text("timestamp"),
                        source: source.clone(),
                        line,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(found)
}

/// The request an `assistant` line reports, none for a line of the harness's own.
fn request(
    object: &Value,
    at: &str,
    line: u64,
    source: &Source,
) -> Result<Option<Request>, String> {
    let usage = usage(object).ok_or_else(|| {
        format!("{at}: a request without the four counts of its usage — not decided")
    })?;
    let text = |key: &str| object.get(key).and_then(Value::as_str);
    let Some(id) = text("requestId") else {
        if usage.total() == 0 {
            return Ok(None);
        }
        return Err(format!(
            "{at}: a request with tokens but no requestId — not decided"
        ));
    };
    let branch = text("gitBranch")
        .ok_or_else(|| format!("{at}: a request without its gitBranch — not decided"))?;
    Ok(Some(Request {
        id: id.to_owned(),
        at: at.to_owned(),
        branch: branch.to_owned(),
        time: text("timestamp").map(str::to_owned),
        source: source.clone(),
        line,
        usage,
    }))
}

/// The four counts of the line's `message.usage`, each a whole number; none where one is missing.
fn usage(object: &Value) -> Option<Usage> {
    let usage = object.get("message")?.get("usage")?;
    let count = |key: &str| usage.get(key)?.as_u64();
    Some(Usage {
        input: count("input_tokens")?,
        cache_read: count("cache_read_input_tokens")?,
        cache_written: count("cache_creation_input_tokens")?,
        output: count("output_tokens")?,
    })
}

/// The items of the line's `message.content` of the type given.
fn content<'a>(object: &'a Value, kind: &'a str) -> impl Iterator<Item = &'a Value> {
    object
        .get("message")
        .and_then(|message| message.get("content"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(move |item| item.get("type").and_then(Value::as_str) == Some(kind))
}

/// A tool call: the tool's name, and what its input says of a skill.
struct Call {
    tool: String,
    skill: Use,
}

/// What a call does with a skill, by the name `skill_name` gives it.
enum Use {
    Nothing,
    Invokes(String),
    Reads(String),
}

/// The tool calls the line makes, by their identifier.
fn calls(object: &Value) -> Vec<(String, Call)> {
    content(object, "tool_use")
        .filter_map(|item| {
            let field = |key: &str| item.get(key).and_then(Value::as_str).map(str::to_owned);
            let input = |key: &str| item.get("input")?.get(key)?.as_str();
            let (id, tool) = (field("id")?, field("name")?);
            let skill = match tool.as_str() {
                "Skill" => {
                    // The model may write the name as a human types it, `/review`.
                    let name = input("skill").unwrap_or_default();
                    Use::Invokes(skill_name(name.strip_prefix('/').unwrap_or(name)).to_owned())
                }
                "Read" => input("file_path")
                    .and_then(skill_of)
                    .map_or(Use::Nothing, Use::Reads),
                _ => Use::Nothing,
            };
            Some((id, Call { tool, skill }))
        })
        .collect()
}

/// The skill whose directory under `.agents/skills/` or `.claude/skills/` holds the file, none for
/// a file elsewhere.
fn skill_of(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split(['/', '\\']).collect();
    parts.windows(4).find_map(|part| {
        let held = matches!(part[0], ".agents" | ".claude") && part[1] == "skills";
        held.then(|| skill_name(part[2]).to_owned())
    })
}

/// The words the text of a skill opens with, before its directory.
const SKILL_TEXT: &str = "Base directory for this skill: ";

/// The skill whose text the harness puts into the context on this line, and the text's bytes; none
/// for another line. A directory that lies under none whose name ends in `skills` might name
/// anything, so its skill is `unknown`.
fn skill_text(object: &Value) -> Option<(String, u64)> {
    if object.get("isMeta").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    content(object, "text").find_map(|item| {
        let text = item.get("text").and_then(Value::as_str)?;
        let directory = text.strip_prefix(SKILL_TEXT)?.lines().next()?;
        let mut parts = directory.trim_end().rsplit(['/', '\\']);
        let name = parts.next()?;
        let name = if parts.any(|part| part.ends_with("skills")) {
            name
        } else {
            ""
        };
        let size = u64::try_from(text.len()).unwrap_or(u64::MAX);
        Some((skill_name(name).to_owned(), size))
    })
}

/// The tool outputs the line returns, by the call's identifier and the bytes of their text.
fn results(object: &Value) -> Vec<(String, u64)> {
    content(object, "tool_result")
        .filter_map(|item| {
            let id = item.get("tool_use_id").and_then(Value::as_str)?.to_owned();
            let size = match item.get("content") {
                Some(Value::String(text)) => text.len(),
                Some(Value::Array(parts)) => parts
                    .iter()
                    .filter_map(|part| part.get("text").and_then(Value::as_str))
                    .map(str::len)
                    .sum(),
                _ => 0,
            };
            Some((id, u64::try_from(size).unwrap_or(u64::MAX)))
        })
        .collect()
}

/// The longest directory name Claude Code keeps whole; a longer one is cut there and given a hash.
const KEY_LENGTH: usize = 200;

/// The name Claude Code gives the directory of a working tree's transcripts under `projects/`, as
/// its release 2.1.325 does: each UTF-16 unit of the path but an ASCII letter or digit replaced by
/// `-`; a name longer than 200 units cut there and followed by `-` and the hash of the path, the
/// 32-bit `h * 31 + unit` over its UTF-16 units, without its sign, in base 36. `path` is the
/// working tree's path as the system writes it, with `\` on Windows.
#[must_use]
pub fn directory_key(path: &str) -> String {
    let units: Vec<u16> = path.encode_utf16().collect();
    let key: String = units
        .iter()
        .map(|&unit| match u8::try_from(unit) {
            Ok(byte) if byte.is_ascii_alphanumeric() => char::from(byte),
            _ => '-',
        })
        .collect();
    if key.len() <= KEY_LENGTH {
        return key;
    }
    let hash = units.iter().fold(0i32, |h, &unit| {
        h.wrapping_shl(5)
            .wrapping_sub(h)
            .wrapping_add(i32::from(unit))
    });
    format!(
        "{}-{}",
        &key[..KEY_LENGTH],
        base36(i64::from(hash).unsigned_abs())
    )
}

/// The number in base 36, in lower-case letters, as JavaScript's `toString(36)` writes it.
fn base36(mut n: u64) -> String {
    let mut digits = Vec::new();
    loop {
        let digit = u32::try_from(n % 36).expect("below 36");
        digits.push(char::from_digit(digit, 36).expect("a digit of base 36"));
        n /= 36;
        if n == 0 {
            break;
        }
    }
    digits.iter().rev().collect()
}

/// The directory name `CLAUDE_CODE_PROJECT_DIR_NAME` gives in place of `directory_key`, as Claude
/// Code 2.1.325 takes it: only where `CLAUDE_CONFIG_DIR` is set, and only a name of 1 to 64 ASCII
/// letters, digits, `_`, or `-` that no Windows device takes; none otherwise.
#[must_use]
pub fn directory_override(config_dir_set: bool, name: Option<&str>) -> Option<&str> {
    let name = name.filter(|_| config_dir_set)?;
    let fits = (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    let lower = name.to_ascii_lowercase();
    let device = ["con", "prn", "aux", "nul"].contains(&lower.as_str())
        || (lower.len() == 4
            && (lower.starts_with("com") || lower.starts_with("lpt"))
            && lower.as_bytes()[3].is_ascii_digit());
    (fits && !device).then_some(name)
}

/// The subagent its `agent-*.meta.json` describes, none where it names no type.
#[must_use]
pub fn subagent(bytes: &[u8]) -> Option<Subagent> {
    let object: Value = serde_json::from_slice(bytes).ok()?;
    let field = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(Subagent {
        kind: field("agentType")?,
        description: field("description").unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = r#"{"type":"assistant","requestId":"req_1","gitBranch":"b","timestamp":"2026-11-16T10:00:00.000Z","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"CANARY"}}],"usage":{"input_tokens":2,"cache_read_input_tokens":30,"cache_creation_input_tokens":400,"output_tokens":5000}}}"#;

    fn read(text: &str) -> Result<Lines, String> {
        lines("s/t.jsonl", text.as_bytes(), &Source::default())
    }

    #[test]
    fn an_assistant_line_is_a_request_with_its_usage_branch_and_time() {
        let found = read(&format!("{LINE}\n")).expect("reads");
        assert_eq!(
            found.requests,
            [Request {
                id: "req_1".to_owned(),
                at: "s/t.jsonl:1".to_owned(),
                branch: "b".to_owned(),
                time: Some("2026-11-16T10:00:00.000Z".to_owned()),
                source: Source::default(),
                line: 1,
                usage: Usage {
                    input: 2,
                    cache_read: 30,
                    cache_written: 400,
                    output: 5000,
                },
            }]
        );
    }

    #[test]
    fn a_tool_result_is_measured_by_its_tool_and_size() {
        let result = r#"{"type":"user","gitBranch":"b","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"12345"},{"type":"tool_result","tool_use_id":"t9","content":[{"type":"text","text":"abc"}]}]}}"#;
        let found = read(&format!("{LINE}\n{result}\n")).expect("reads");
        let outputs: Vec<(&str, u64)> = found
            .tool_outputs
            .iter()
            .map(|o| (o.tool.as_str(), o.size))
            .collect();
        assert_eq!(outputs, [("Bash", 5), ("unknown", 3)]);
    }

    /// What the lines say of skills: the line, the name, and the bytes loaded, none for an
    /// invocation.
    fn skills(text: &str) -> Vec<(u64, String, Option<u64>)> {
        let found = read(text).expect("reads");
        found
            .skills
            .into_iter()
            .map(|used| {
                let size = match used.step {
                    SkillStep::Invoked => None,
                    SkillStep::Loaded(size) => Some(size),
                };
                (used.line, used.skill, size)
            })
            .collect()
    }

    /// `LINE` with its one call of the tool and the input given.
    fn calling(tool: &str, input: &str) -> String {
        LINE.replace(
            r#""name":"Bash","input":{"command":"CANARY"}"#,
            &format!(r#""name":"{tool}","input":{input}"#),
        )
    }

    #[test]
    fn a_skill_call_invokes_it_and_its_text_is_loaded() {
        let call = calling("Skill", r#"{"skill":"review","args":"CANARY"}"#);
        let text = r#"{"type":"user","isMeta":true,"sourceToolUseID":"t1","gitBranch":"b","message":{"content":[{"type":"text","text":"Base directory for this skill: /r/.claude/skills/review\n\n# R"}]}}"#;
        let size = "Base directory for this skill: /r/.claude/skills/review\n\n# R".len() as u64;
        assert_eq!(
            skills(&format!("{call}\n{text}\n")),
            [
                (1, "review".to_owned(), None),
                (2, "review".to_owned(), Some(size))
            ]
        );
        // Without a call the human invoked it; a text that is not the harness's own is none.
        let typed = text.replace(r#""sourceToolUseID":"t1","#, "");
        assert_eq!(
            skills(&typed),
            [
                (1, "review".to_owned(), None),
                (1, "review".to_owned(), Some(size))
            ]
        );
        assert_eq!(skills(&typed.replace(r#""isMeta":true,"#, "")), []);
        // A name that is none is not printed.
        assert_eq!(
            skills(&calling("Skill", r#"{"skill":"/CANARY text"}"#)),
            [(1, "unknown".to_owned(), None)]
        );
        assert_eq!(
            skills(&calling("Skill", r#"{"skill":"/review"}"#)),
            [(1, "review".to_owned(), None)]
        );
        let elsewhere = skills(&typed.replace(".claude/skills/review", "alice"));
        assert!(elsewhere.iter().all(|row| row.1 == "unknown"));
        let bundled = skills(&typed.replace(".claude/skills/review", "bundled-skills/1.2/run"));
        assert!(bundled.iter().all(|row| row.1 == "run"));
    }

    #[test]
    fn a_skill_is_identified_by_its_call_or_by_the_line_the_human_caused() {
        let call = calling("Skill", r#"{"skill":"review"}"#);
        let text = r#"{"type":"user","uuid":"u1","isMeta":true,"sourceToolUseID":"t1","gitBranch":"b","message":{"content":[{"type":"text","text":"Base directory for this skill: /r/.claude/skills/review"}]}}"#;
        let typed = text.replace(r#""sourceToolUseID":"t1","#, "");
        let found = read(&format!("{call}\n{text}\n{typed}\n")).expect("reads");
        let ids: Vec<Option<&str>> = found.skills.iter().map(|used| used.id.as_deref()).collect();
        assert_eq!(ids, [Some("t1"), Some("t1"), Some("u1"), Some("u1")]);
    }

    #[test]
    fn a_read_of_a_skills_file_loads_it() {
        let result = r#"{"type":"user","gitBranch":"b","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"12345"}]}}"#;
        for (path, skill) in [
            ("/r/.agents/skills/review/handoff.md", Some("review")),
            (".claude/skills/review/SKILL.md", Some("review")),
            (r"C:\\r\\.agents\\skills\\review\\a\\b.md", Some("review")),
            ("/r/.agents/skills/README.md", None),
            ("/r/skills/review/SKILL.md", None),
        ] {
            let call = calling("Read", &format!(r#"{{"file_path":"{path}"}}"#));
            let expected: Vec<(u64, String, Option<u64>)> = skill
                .map(|skill| (2, skill.to_owned(), Some(5)))
                .into_iter()
                .collect();
            assert_eq!(skills(&format!("{call}\n{result}\n")), expected, "{path}");
        }
        let bash = calling("Bash", r#"{"file_path":"/r/.agents/skills/review/a.md"}"#);
        assert_eq!(skills(&format!("{bash}\n{result}\n")), []);
    }

    #[test]
    fn a_compaction_ends_a_context() {
        let boundary = r#"{"type":"system","subtype":"compact_boundary"}"#;
        let other = r#"{"type":"system","subtype":"informational"}"#;
        let found = read(&format!("{other}\n{boundary}\n")).expect("reads");
        assert_eq!(found.compactions, [(Source::default(), 2)]);
    }

    #[test]
    fn a_tool_output_without_its_branch_is_refused() {
        let result = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"x"}]}}"#;
        assert!(
            read(result)
                .unwrap_err()
                .contains("a tool's output without its gitBranch")
        );
        let text = r#"{"type":"user","isMeta":true,"message":{"content":[{"type":"text","text":"Base directory for this skill: /CANARY/skills/review"}]}}"#;
        assert_eq!(
            read(text).unwrap_err(),
            "s/t.jsonl:1: the text of a skill without its gitBranch — not decided"
        );
    }

    #[test]
    fn other_lines_and_blank_lines_are_no_requests() {
        let text =
            "{\"type\":\"user\",\"message\":{\"content\":\"x\"}}\n\n  \n{\"type\":\"system\"}";
        assert_eq!(read(text), Ok(Lines::default()));
    }

    #[test]
    fn a_line_of_the_harness_without_request_and_tokens_is_none() {
        let text = r#"{"type":"assistant","message":{"model":"<synthetic>","usage":{"input_tokens":0,"cache_read_input_tokens":0,"cache_creation_input_tokens":0,"output_tokens":0}}}"#;
        assert_eq!(read(text), Ok(Lines::default()));
    }

    #[test]
    fn what_cannot_be_read_names_its_file_and_line() {
        let refused = |text: &str| read(text).expect_err("refused");
        assert!(refused(&format!("{LINE}\n{{\"type\":")).starts_with("s/t.jsonl:2: "));
        assert!(refused("[1]").starts_with("s/t.jsonl:1: a line that is no JSON object"));
        assert!(refused("\0\0\0").starts_with("s/t.jsonl:1: a line that is no JSON"));
        assert!(
            refused(r#"{"type":"assistant","requestId":"r","gitBranch":"b","message":{}}"#)
                .contains("without the four counts")
        );
        assert!(
            refused(&LINE.replace("\"gitBranch\":\"b\",", "")).contains("without its gitBranch")
        );
        assert!(refused(&LINE.replace("\"requestId\":\"req_1\",", "")).contains("no requestId"));
    }

    #[test]
    fn a_refusal_carries_nothing_of_the_line() {
        let refusal = read("{\"type\":\"assistant\",\"secret\":\"CANARY\"").unwrap_err();
        assert!(!refusal.contains("CANARY"), "{refusal}");
    }

    /// The names Claude Code 2.1.325 gives these paths, computed with the functions of its
    /// `extension.js` (`mS`, `_S`, `o3`) run verbatim under Node, not with the code under test.
    #[test]
    fn the_directory_key_is_the_one_claude_code_writes() {
        let long = format!(
            "/home/user/{}project",
            "a-very-long-directory-name/".repeat(9)
        );
        let cases = [
            ("/workspaces/nuc-tools", "-workspaces-nuc-tools".to_owned()),
            (
                "C:\\Users\\Ana\\nuc.tools",
                "C--Users-Ana-nuc-tools".to_owned(),
            ),
            (
                "/private/var/folders/x/T/nuc",
                "-private-var-folders-x-T-nuc".to_owned(),
            ),
            ("/home/jürgen/projekt", "-home-j-rgen-projekt".to_owned()),
            ("/home/u/proj😀", "-home-u-proj--".to_owned()),
            (
                long.as_str(),
                format!(
                    "-home-user-{}-yj6nb2",
                    "a-very-long-directory-name-".repeat(7)
                ),
            ),
        ];
        for (path, key) in &cases {
            assert_eq!(directory_key(path), *key, "{path}");
        }
        let negative = format!("/srv/{}10", "y".repeat(250));
        assert_eq!(
            directory_key(&negative),
            format!("-srv-{}-8pfoca", "y".repeat(195)),
            "a hash below zero, written without its sign"
        );
        assert_eq!(
            directory_key("/workspaces/nuc-tools/.claude/worktrees/ticket-03"),
            "-workspaces-nuc-tools--claude-worktrees-ticket-03",
            "a worktree, named for its own path"
        );
        let z = format!("/home/u/{}", "z".repeat(300));
        assert_eq!(
            directory_key(&z),
            format!("-home-u-{}-hbww3f", "z".repeat(192))
        );
    }

    #[test]
    fn a_project_directory_name_is_taken_only_under_a_config_directory() {
        assert_eq!(
            directory_override(true, Some("my_proj-1")),
            Some("my_proj-1")
        );
        assert_eq!(directory_override(false, Some("my_proj-1")), None);
        for bad in ["", "a/b", "a.b", "COM1", "nul", "lpt9", &"x".repeat(65)] {
            assert_eq!(directory_override(true, Some(bad)), None, "{bad}");
        }
        assert_eq!(directory_override(true, Some("com")), Some("com"));
        assert_eq!(directory_override(true, None), None);
    }

    #[test]
    fn a_subagent_is_named_by_its_type_and_description() {
        let meta = br#"{"agentType":"general-purpose","description":"Review","toolUseId":"x"}"#;
        assert_eq!(
            subagent(meta),
            Some(Subagent {
                kind: "general-purpose".to_owned(),
                description: "Review".to_owned()
            })
        );
        assert_eq!(subagent(b"{}"), None);
    }
}
