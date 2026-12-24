//! The unit tests of the runner's reading by `nuc gate`.

use super::*;
use crate::catalogue::HOST_BLOBS;
use crate::config::Version;

/// A runner with the template's lines of `--ci`, the range arrays, the host library, and the
/// host loop, and `list` between the arrays and the loop.
fn closed(list: &str) -> String {
    format!(
        "{HOST_SOURCE}\nci=()\n    --ci)\n{}\n{}\n{list}{}\n",
        TEMPLATE_LINES[2],
        ARRAYS.join("\n"),
        LOOP.join("\n")
    )
}

// The range words pass no argument, the loop's place is kept among the lines, and every
// template line that names a closed name is read.
#[test]
fn the_range_words_are_no_argument_and_the_loop_keeps_its_place() {
    let text = closed(
        "run \"Kept\" scripts/sensor-tests-kept.sh \"${range_base[@]}\"\n\
         run \"Plain\" scripts/sensor-plain-rules.sh --require \"${range_base[@]}\"\n",
    );
    let runner = read_runner(text.as_bytes(), None).expect("read");
    let args: Vec<&[String]> = runner.lines.iter().map(|l| l.args.as_slice()).collect();
    assert_eq!(args, [&[][..], &["--require".to_owned()][..]]);
    assert_eq!(runner.hosts.len(), 1);
    assert_eq!(runner.hosts[0].at, 2);
    let mut all = text.clone();
    for line in TEMPLATE_LINES {
        all.push_str(line);
        all.push('\n');
    }
    assert!(
        read_runner(all.as_bytes(), None).is_ok(),
        "a template line stands anywhere"
    );
    let list = with_hosts(
        runner,
        &[
            "scripts/host/a/check-x.sh".to_owned(),
            "scripts/host/b/test-y.sh".to_owned(),
        ],
    );
    let labels: Vec<&str> = list.iter().map(|l| l.label.as_str()).collect();
    assert_eq!(labels, ["Kept", "Plain", "a: check-x.sh", "b: test-y.sh"]);
    assert!(list[2].args.is_empty());
    assert_eq!(list[2].number, list[3].number);
}

// With a range, each word passes what its array holds, at its place among the arguments, an empty
// value included, and a host script takes none.
// Verifies: API-gate-runs-runner-lists
#[test]
fn a_range_fills_each_range_word_at_its_place() {
    let text = closed(
        "run \"A\" scripts/a.sh --x \"${range_base[@]}\" y\n\
         run \"B\" scripts/b.sh \"${range_review[@]}\"\n\
         run \"C\" scripts/c.sh \"${range_fixups[@]}\"\n",
    );
    let range = Range {
        target: "main",
        base: "",
        head: "h h",
    };
    let runner = read_runner(text.as_bytes(), Some(&range)).expect("read");
    let list = with_hosts(runner, &["scripts/host/a/check-x.sh".to_owned()]);
    let args: Vec<Vec<&str>> = list
        .iter()
        .map(|l| l.args.iter().map(String::as_str).collect())
        .collect();
    assert_eq!(
        args,
        [
            vec!["--x", "", "y"],
            vec!["", "h h"],
            vec!["main", "", "h h"],
            vec![]
        ]
    );
}

// A range word counts only as a whole word, written exactly so.
#[test]
fn a_range_word_counts_only_whole() {
    for word in [
        "\"${range_base[@]}\"x",
        "${range_base[@]}",
        "\"${range_base[*]}\"",
        "\"${range_other[@]}\"",
    ] {
        let text = closed(&format!("run \"K\" scripts/sensor-tests-kept.sh {word}\n"));
        let refusal = read_runner(text.as_bytes(), None).expect_err(word);
        assert!(refusal.contains("cannot read"), "{word}: {refusal}");
    }
}

// A name is named where no letter, digit, `_`, or `-` stands on either side.
#[test]
fn a_line_names_a_closed_name_standing_alone() {
    for (line, name, named) in [
        ("ci=()", "ci", true),
        ("x=\"${ci[0]}\"", "ci", true),
        ("    --ci)", "ci", false),
        ("cix=1", "ci", false),
        ("ci_x=1", "ci", false),
        ("2ci", "ci", false),
        ("source lib/host.sh.local", "host.sh", true),
        ("source lib/myhost.sh", "host.sh", false),
        ("source lib/other-host.sh", "host.sh", false),
        ("eval 'range_fixups=(x)'", "range_fixups", true),
        ("c", "ci", false),
    ] {
        assert_eq!(names(line.as_bytes(), name), named, "{line}");
    }
}

// The closed names hold only where a range word or the loop stands.
#[test]
fn the_names_are_closed_only_with_a_range_word_or_the_loop() {
    let open = "ci=(x)\nhost_scripts() { :; }\nrun \"C\" scripts/c.sh\n";
    assert!(read_runner(open.as_bytes(), None).is_ok());
    let ranged = format!(
        "ci=()\n{}\nhost_scripts() {{ :; }}\nrun \"K\" scripts/k.sh \"${{range_fixups[@]}}\"\n",
        ARRAYS.join("\n")
    );
    assert!(
        read_runner(ranged.as_bytes(), None).is_ok(),
        "host names stay open"
    );
    let refusal = read_runner(format!("{ranged}x=$ci\n").as_bytes(), None).expect_err("closed");
    assert!(refusal.contains(":8: 'x=$ci' names 'ci'"), "{refusal}");
}

// The library of the loop is the template's by its blob, at a release whose runner has it.
#[test]
fn the_host_library_is_the_template_s_by_its_blob() {
    let lines = HOST_BLOBS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .count();
    assert_eq!(
        host_blobs().count(),
        lines,
        "a line that is not '<release> <blob> lib/host.sh'"
    );
    let releases: Vec<Version> = host_blobs().map(|(release, _)| release).collect();
    let runners: Vec<Version> = crate::placement::KNOWN
        .iter()
        .copied()
        .filter(|known| {
            !crate::gate::lists::LISTS
                .iter()
                .any(|list| list.release == *known)
        })
        .collect();
    assert_eq!(
        releases, runners,
        "the releases nuc knows that ship a runner"
    );
    let (_, blob) = host_blobs().next().expect("a blob");
    assert!(host_library(Ok(blob)).is_ok());
    let other = host_library(Ok("0000000000000000000000000000000000000000"));
    assert!(other.expect_err("refused").contains("by its blob"));
    assert!(
        host_library(Err("it is no file"))
            .expect_err("refused")
            .contains("no file")
    );
}

// A variable through which bash sets the glob of the runner refuses the loop, by its name.
#[test]
fn a_glob_variable_of_the_environment_is_not_decided() {
    assert!(glob_environment(&[]).is_ok());
    for name in GLOB_ENVIRONMENT {
        let refusal = glob_environment(&[name]).expect_err(name);
        assert!(refusal.contains(&format!("takes {name} from")), "{refusal}");
        assert!(refusal.ends_with("not decided"), "{refusal}");
    }
}

/// A list of two lines, read as the rule reads them.
const LIST: &[u8] = b"#!/usr/bin/env bash\nrun() {\n  :\n}\n\
    run \"Documentation self-test\" scripts/test-check-docs.sh\n\
    \trun  \"Documentation consistency\"  scripts/check-docs.sh \n";

#[test]
fn the_list_is_read_as_the_rule_reads_it_with_its_line_numbers() {
    let list = read_list(LIST).expect("readable");
    let read: Vec<_> = list
        .iter()
        .map(|line| (line.number, line.label.as_str(), line.script.as_str()))
        .collect();
    assert_eq!(
        read,
        [
            (5, "Documentation self-test", "scripts/test-check-docs.sh"),
            (6, "Documentation consistency", "scripts/check-docs.sh"),
        ]
    );
    let args =
        read_list(b"run \"Ref\" scripts/sensor-action-refs.sh --require sha\n").expect("readable");
    assert_eq!(args[0].args, ["--require", "sha"]);
}

#[test]
fn a_line_a_shell_would_read_otherwise_is_not_decided() {
    for line in [
        &b"run \"A\" scripts/a.sh 'x'\n"[..],
        b"run \"A\" scripts/a.sh>out\n",
        b"run \"A\" scripts/a.sh-x\n",
        b"run \"A\" scripts/a.sh # note\n",
        b"run \"A`x`\" scripts/a.sh\n",
        b"run \"A\" scripts/a.sh\r\n",
        b"\x0brun \"A\" scripts/a.sh\n",
        b"run \"A\" lib/a.sh\n",
        b"run\n",
    ] {
        let refusal = read_list(line).expect_err("not decided");
        assert!(
            refusal.starts_with("scripts/check-all.sh:1: cannot read"),
            "{refusal}"
        );
    }
}

// A runner whose line passes a range array, without the template's lines of the arrays, is not
// decided: the arrays would be whatever the runner makes them.
#[test]
fn a_range_word_without_the_template_s_arrays_is_not_decided() {
    let refusal = read_runner(b"run \"K\" scripts/k.sh \"${range_base[@]}\"\n", None)
        .expect_err("not decided");
    assert!(
        refusal.starts_with(
            "scripts/check-all.sh:1: the line passes a range array, but the runner lacks the \
             template's lines of the arrays"
        ),
        "{refusal}"
    );
    assert!(refusal.ends_with("not decided"), "{refusal}");
}
