use super::*;

/// An ADR file with the status and the *Applies to*, and the body after the header.
fn adr(path: &str, status: &str, applies: &str, body: &str) -> Adr {
    Adr {
        path: path.as_bytes().to_vec(),
        text: format!("# X: T\n\n- **Status:** {status}\n- **Applies to:** {applies}\n\n{body}")
            .into_bytes(),
        searched: true,
    }
}

fn record(adrs: Vec<Adr>) -> Record {
    Record {
        adrs,
        ..Record::default()
    }
}

fn changed(paths: &[&str]) -> Listing {
    Listing::Changed {
        range: "abc..def".to_owned(),
        paths: paths.iter().map(|p| p.as_bytes().to_vec()).collect(),
    }
}

/// The report where no path is named with checks of its own.
fn plain(sections: bool, listing: &Listing, record: &Record) -> String {
    let form = if sections {
        Form::Sections
    } else {
        Form::Default
    };
    formed(form, listing, record)
}

/// The report in the form, where no path is named with checks of its own.
fn formed(form: Form, listing: &Listing, record: &Record) -> String {
    assert!(
        checked_paths(listing, record).is_empty(),
        "no file is read for checks"
    );
    let report = report(form, listing, record, &Diffs::new()).expect("a report");
    String::from_utf8(report).expect("UTF-8")
}

#[test]
fn the_arguments_read_as_the_bash_reads_them() {
    assert_eq!(
        parse(&["main", "work"]),
        Some(Args {
            form: Form::Default,
            adrs: Vec::new(),
            named: Vec::new(),
            base: Some("main"),
            head: Some("work"),
        })
    );
    // `--path` without a path exits 2.
    assert_eq!(parse(&["--path"]), None);
    assert_eq!(parse(&["--path", ""]), None);
    assert_eq!(parse(&["--sections", "--path"]), None);
    let named = parse(&["--path", "./src/x.rs", "--sections", "--path", "--x"]).unwrap();
    assert_eq!(named.named, ["src/x.rs", "--x"]);
    assert_eq!(named.form, Form::Sections);
    // Beside `--path`, a base is refused; a third positional argument likewise.
    assert_eq!(parse(&["--path", "a", "HEAD"]), None);
    assert_eq!(parse(&["a", "b", "c"]), None);
    // An argument that reads as an option is refused, wherever it stands, and so is `--root`.
    assert_eq!(parse(&["-x"]), None);
    assert_eq!(parse(&["a", "b", "--x"]), None);
    assert_eq!(parse(&["--path", "a", "HEAD", "-x"]), None);
    assert_eq!(parse(&["--path", "a", "--root", "b"]), None);
    // `--root` as the value of `--path` names no path.
    assert_eq!(parse(&["--path", "--root"]), None);
    assert_eq!(
        parse(&["--sections", "--path", "a", "--path", "--root"]),
        None
    );
}

#[test]
fn a_rust_file_names_the_directory_of_its_module_but_a_root_or_another_kind() {
    assert_eq!(module_dir(b"crates/e/src/graph.rs"), b"crates/e/src/graph/");
    assert_eq!(module_dir(b"a.b/x.rs"), b"a.b/x/");
    for none in [
        &b"src/lib.rs"[..],
        b"main.rs",
        b"x/mod.rs",
        b"build.rs",
        b".rs",
        b"tools/a.sh",
    ] {
        assert_eq!(module_dir(none), b"", "{}", String::from_utf8_lossy(none));
    }
}

#[test]
fn the_paths_of_an_applies_to_read_as_the_bash_reads_them() {
    let read = |applies: &str| {
        bound_paths(applies.as_bytes())
            .into_iter()
            .map(|b| {
                let checks = b.checks.map(|c| {
                    c.iter()
                        .map(|w| String::from_utf8_lossy(w).into_owned())
                        .collect::<Vec<_>>()
                });
                (String::from_utf8_lossy(&b.path).into_owned(), checks)
            })
            .collect::<Vec<_>>()
    };
    let applies = "checks 1, 3, and 12 of `s.sh`, the rules `t/a` and `t/b` of `k.sh`, \
                   the `pull request` template, and `docs/`";
    assert_eq!(
        read(applies),
        [
            ("s.sh".to_owned(), None),
            ("k.sh".to_owned(), Some(vec!["t/a".into(), "t/b".into()])),
            ("docs".to_owned(), None),
        ]
    );
    // A path `/` printed empty: `read` takes the keys after the tab for the path.
    assert_eq!(
        read("the rule `k` of `/`, and `/`"),
        [("k".to_owned(), None), (String::new(), None)]
    );
    // A key of spaces alone is not empty to `-z`, and splits into no word.
    assert_eq!(
        read("the rule ` ` of `x`"),
        [("x".to_owned(), Some(Vec::new()))]
    );
}

#[test]
fn held_names_each_line_by_the_check_whose_function_holds_it() {
    let file = b"#   t/b (was: t/old, t/older)\nset -u\ncheck_a() {  # t/a\n  :\n}\nh() {\n}\n\
                 check_b() {  # t/b\n  :\n}\ncheck_one() {  # check 1\n  :\n}\n";
    let held_keys = held(file);
    let text = |lines: &[Vec<u8>]| {
        lines
            .iter()
            .map(|l| String::from_utf8_lossy(l).into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        text(&held_keys),
        [
            "",
            "",
            "t/a",
            "t/a",
            "t/a",
            "",
            "",
            "t/b t/old t/older",
            "t/b t/old t/older",
            "t/b t/old t/older",
            "",
            "",
            "",
            ""
        ]
    );
}

#[test]
fn a_hunk_head_awk_reads_inexactly_is_not_decided() {
    let diffed = Diffed {
        file: b"check_a() {  # t/a\n  :\n}\n".to_vec(),
        diff: b"@@ -1 +99999999999999999999 @@\n".to_vec(),
    };
    let refusal = held_in_hunks(&diffed).unwrap_err();
    assert!(
        refusal.to_string().ends_with("[sense/binding-adrs:hunk]"),
        "{refusal}"
    );
    // Where awk's `start + count + 1` runs past what it holds exactly as well.
    let with = |diff: &[u8]| Diffed {
        file: diffed.file.clone(),
        diff: diff.to_vec(),
    };
    assert!(held_in_hunks(&with(b"@@ -1 +9007199254740993 @@\n")).is_err());
    assert!(held_in_hunks(&with(b"@@ -1 +9007199254740991,1 @@\n")).is_err());
    let held = held_in_hunks(&with(b"@@ -1 +9007199254740990,1 @@\n")).unwrap();
    assert_eq!(held, b" all ");
}

#[test]
fn a_hunk_binds_the_checks_of_its_lines_and_the_lines_on_either_side() {
    let file = b"check_a() {  # t/a\n  :\n}\n\ncheck_b() {  # t/b\n  :\n}\n".to_vec();
    let touched = |diff: &str| {
        let diffed = Diffed {
            file: file.clone(),
            diff: diff.as_bytes().to_vec(),
        };
        String::from_utf8(held_in_hunks(&diffed).unwrap()).unwrap()
    };
    // Line 6 changed: lines 5 to 7, all in check b.
    assert_eq!(touched("@@ -6 +6 @@\n-  :\n+  x\n"), " t/b ");
    // Line 4 changed: lines 3 to 5, the brace of a, the blank line outside, and b's opening.
    assert_eq!(touched("@@ -4 +4 @@ x\n"), " all t/a t/b ");
    // A deletion after line 2 reads lines 2 and 3.
    assert_eq!(touched("@@ -3 +2,0 @@\n"), " t/a ");
    // A hunk at the first line reads line 0, which no file has.
    assert_eq!(touched("@@ -1 +1 @@\n"), " all t/a ");
    // No hunk, as for a mode change or a binary file.
    assert_eq!(touched("Binary files a and b differ\n"), " ");
    assert!(in_checks(b" ", &[]));
    assert!(in_checks(b" t/b t/old ", &[b"t/old".to_vec()]));
    assert!(!in_checks(b" t/b t/old ", &[b"t/o".to_vec()]));
    assert!(in_checks(b" all t/a ", &[b"t/c".to_vec()]));
}

#[test]
fn ads_head_listing_matches_the_pattern_and_no_quoted_name() {
    let ls_tree = b"100644 blob 1\tdocs/adr/0001-a.md\n100644 blob 2\tdocs/adr/draft-b.md\n\
                    100755 blob 3\tdocs/adr/Ab-c-d.md\n100644 blob 4\tdocs/adr/README.md\n\
                    100644 blob 5\tdocs/adr/sub/0002-x.md\n120000 blob 6\tdocs/adr/L-ink.md\n\
                    160000 commit 7\tdocs/adr/S-ub.md\n\
                    100644 blob 8\t\"docs/adr/0003-\\303\\274.md\"\n";
    let listed: Vec<(String, bool)> = listed_entries(ls_tree)
        .into_iter()
        .map(|(p, regular)| (String::from_utf8(p).unwrap(), regular))
        .collect();
    // A symbolic link and a submodule are listed, as `ls-tree --name-only` lists them, but no
    // regular file that `git grep` reads.
    assert_eq!(
        listed,
        [
            ("docs/adr/draft-b.md".to_owned(), true),
            ("docs/adr/Ab-c-d.md".to_owned(), true),
            ("docs/adr/L-ink.md".to_owned(), false),
            ("docs/adr/S-ub.md".to_owned(), false),
        ]
    );
    assert!(!adr::is_category_name("0001-a.md"));
    assert!(adr::is_category_name("a1-x.md"));
}

#[test]
fn nothing_to_compare_and_no_change_end_the_report() {
    let record = record(Vec::new());
    assert_eq!(
        plain(false, &Listing::Nothing, &record),
        "Binding ADRs sensor: nothing to compare — no base given and no main to compare with.\n"
    );
    assert_eq!(
        plain(false, &changed(&[]), &record),
        "Binding ADRs sensor (abc..def): nothing to compare — no path changed. Name the paths the \
         work will touch with --path.\n"
    );
    assert_eq!(
        plain(true, &changed(&[]), &record),
        "Binding ADRs sensor (abc..def): nothing to compare — no path changed. Name the paths the \
         work will touch with --path.\n\nNo ADR in force found in docs/adr/; read the index for \
         the ADRs whose Applies to is prose.\n"
    );
    assert_eq!(
        plain(true, &Listing::Nothing, &record).lines().last(),
        Some(
            "No ADR in force found in docs/adr/; read the index for the ADRs whose Applies to is \
             prose."
        )
    );
}

#[test]
fn an_adr_in_force_binds_the_paths_its_applies_to_names() {
    let record = record(vec![
        adr(
            "docs/adr/FIX-plan.md",
            "🟢 accepted",
            "`docs/plan/` and `README.md`",
            "",
        ),
        adr("docs/adr/FIX-gone.md", "⚪ superseded", "`src/`", ""),
        adr(
            "docs/adr/draft-code.md",
            "🟡 proposed",
            "the code under `src/`",
            "",
        ),
        adr("docs/adr/FIX-graph.md", "🟢 accepted", "`e/graph.rs`", ""),
    ]);
    let paths = [
        "README.md",
        "README.md.bak",
        "docs/plan/x",
        "e/graph/hit.rs",
        "src/1",
        "src/2",
    ];
    let mut listing = changed(&paths);
    if let Listing::Changed { paths, .. } = &mut listing {
        paths.extend([b"src/3".to_vec(), b"src/4".to_vec()]);
    }
    // A Rust file names its module's directory; an ADR is named by its file.
    assert_eq!(
        plain(false, &listing, &record),
        "Binding ADRs sensor (abc..def): 8 path(s) changed; 3 ADR(s) in force name one of them. \
         Read these, and the index for the ADRs whose Applies to is prose:\n  \
         - FIX-plan (docs/adr/FIX-plan.md) — README.md docs/plan/x\n  \
         - draft-code (docs/adr/draft-code.md) — src/1 src/2 src/3, and 1 more\n  \
         - FIX-graph (docs/adr/FIX-graph.md) — e/graph/hit.rs\n"
    );
    // A named directory binds what an ADR names under it.
    let named = Listing::Named(vec![b"docs/".to_vec(), b"e".to_vec()]);
    assert_eq!(
        plain(false, &named, &record),
        "Binding ADRs sensor (named paths): 2 path(s) named; 2 ADR(s) in force name one of them. \
         Read these, and the index for the ADRs whose Applies to is prose:\n  \
         - FIX-plan (docs/adr/FIX-plan.md) — docs/\n  \
         - FIX-graph (docs/adr/FIX-graph.md) — e\n"
    );
}

#[test]
fn sections_print_the_prose_and_of_each_adr_listed_its_header_decision_and_enforcement() {
    let body = "## Context\n\nWhy.\n\n## Decision\n\nWe will.\n\n```md\n## Notes\n```\n\nAfter.\n\n\
                ## Enforcement\n\nA sensor.\n\n\n";
    let record = record(vec![
        adr("docs/adr/FIX-a-b.md", "🟢 accepted", "`README.md`", body),
        adr("docs/adr/FIX-c-d.md", "🟡 proposed", "every ADR", ""),
        adr("docs/adr/FIX-e-f.md", "🟢 accepted", "`tools/`", ""),
    ]);
    let listing = Listing::Named(vec![b"README.md".to_vec()]);
    let header = "# X: T\n\n- **Status:** 🟢 accepted\n- **Applies to:** `README.md`\n\n";
    assert_eq!(
        plain(true, &listing, &record),
        format!(
            "Binding ADRs sensor (named paths): 1 path(s) named; 1 ADR(s) in force name one of \
             them. Read these, and the ADRs whose Applies to is prose, below:\n  \
             - FIX-a-b (docs/adr/FIX-a-b.md) — README.md\n\n\
             The ADRs in force no path above decides, by their Applies to; match the prose against \
             the work:\n  - FIX-c-d: every ADR\n\n\
             === FIX-a-b (docs/adr/FIX-a-b.md): the header, the Decision, and the Enforcement ===\n\
             {header}## Decision\n\nWe will.\n\n```md\n## Notes\n```\n\nAfter.\n\n\n\
             ## Enforcement\n\nA sensor.\n"
        )
    );
    // The other ADRs in force name paths alone.
    let paths_alone = self::record(vec![
        adr("docs/adr/FIX-a-b.md", "🟢 accepted", "`README.md`", ""),
        adr("docs/adr/FIX-e-f.md", "🟢 accepted", "`x/`, `y`", ""),
        // Listed, its prose is not repeated among the ADRs whose Applies to is prose.
        adr(
            "docs/adr/FIX-g-h.md",
            "🟢 accepted",
            "`README.md` and the guide",
            "",
        ),
    ]);
    let report = plain(true, &listing, &paths_alone);
    assert!(
        report.contains(
            "\n\nEvery other ADR in force names paths alone, and none of them names one of the \
             work.\n\n=== FIX-a-b"
        ),
        "{report}"
    );
}

/// The first bound path that matches decides: one without checks binds and reads no diff, even
/// where a later one of the same ADR has checks; a later ADR that binds the path by its checks
/// reads it.
#[test]
fn the_first_bound_path_that_matches_decides_whether_the_diff_is_read() {
    let listing = changed(&["c.sh"]);
    let plain_first = record(vec![adr(
        "docs/adr/FIX-a-b.md",
        "🟢 accepted",
        "`c.sh` and the rule `t/a` of `c.sh`",
        "",
    )]);
    assert!(checked_paths(&listing, &plain_first).is_empty());
    let checks_first = record(vec![adr(
        "docs/adr/FIX-a-b.md",
        "🟢 accepted",
        "the rule `t/a` of `c.sh` and `c.sh`",
        "",
    )]);
    assert_eq!(checked_paths(&listing, &checks_first), [b"c.sh".to_vec()]);
    let later_by_checks = record(vec![
        adr("docs/adr/FIX-a-b.md", "🟢 accepted", "`c.sh`", ""),
        adr(
            "docs/adr/FIX-c-d.md",
            "🟢 accepted",
            "the rule `t/a` of `c.sh`",
            "",
        ),
    ]);
    assert_eq!(
        checked_paths(&listing, &later_by_checks),
        [b"c.sh".to_vec()]
    );
}

#[test]
fn a_file_named_with_checks_is_read_only_where_the_bash_runs_checked() {
    let record = record(vec![
        adr(
            "docs/adr/FIX-a-b.md",
            "🟢 accepted",
            "the rule `t/a` of `c.sh`",
            "",
        ),
        adr(
            "docs/adr/FIX-c-d.md",
            "🟢 accepted",
            "the rule `t/b` of `c.sh`",
            "",
        ),
        adr("docs/adr/FIX-e-f.md", "🟢 accepted", "`c.sh`", ""),
    ]);
    let listing = changed(&["c.sh", "d.sh"]);
    let asked = checked_paths(&listing, &record);
    let diffs: Diffs = asked
        .iter()
        .map(|path| {
            let diffed = Diffed {
                file: b"check_a() {  # t/a\n  :\n}\ncheck_b() {  # t/b\n  :\n}\n".to_vec(),
                diff: b"@@ -5 +5 @@\n".to_vec(),
            };
            (path.clone(), diffed)
        })
        .collect();
    let report = report(Form::Default, &listing, &record, &diffs).unwrap();
    let report = String::from_utf8(report).unwrap();
    assert!(!report.contains("FIX-a-b"), "{report}");
    assert!(report.contains("  - FIX-c-d (docs/adr/FIX-c-d.md) — c.sh\n"));
    assert!(report.contains("  - FIX-e-f (docs/adr/FIX-e-f.md) — c.sh\n"));
    assert_eq!(asked, [b"c.sh".to_vec()]);
    // Named, the file is not read.
    let named = Listing::Named(vec![b"c.sh".to_vec()]);
    assert!(plain(false, &named, &record).contains("3 ADR(s) in force"));
}

/// An ADR file with the status, the *Applies to*, and the *Supersedes* lines below them.
fn successor(path: &str, status: &str, applies: &str, supersedes: &str) -> Adr {
    Adr {
        path: path.as_bytes().to_vec(),
        text: format!(
            "# X: T\n\n- **Status:** {status}\n- **Applies to:** {applies}\n\
             - **Supersedes:** {supersedes}\n\n## Decision\n\nD.\n"
        )
        .into_bytes(),
        searched: true,
    }
}

/// The report lists, whatever paths the run asks about, each path of a predecessor's
/// *Applies to* that a proposed successor names neither itself nor by a directory above it, a
/// directory with its slash; the *Supersedes* field is read with its continuation lines, each
/// predecessor once, by the categories of the index. An accepted successor drops nothing.
#[test]
fn a_proposed_successor_lists_the_paths_it_drops() {
    let index = b"# ADRs\n\n## Categories\n\n- **FIX** \xe2\x80\x94 fixtures.\n".to_vec();
    let mut record = Record {
        index,
        ..record(vec![
            adr(
                "docs/adr/FIX-a-rule.md",
                "🟢 accepted",
                "`src/a.rs`, `src/b.rs`, `tools/`, and `docs/x/y.md`",
                "",
            ),
            adr("docs/adr/FIX-b-rule.md", "🟢 accepted", "`a` or `b c`", ""),
            successor(
                "docs/adr/FIX-c-rule.md",
                "🟡 proposed",
                "`src/a.rs` and `docs/x/`",
                "[FIX-a-rule](FIX-a-rule.md), and\n  FIX-b-rule, FIX-a-rule\n\nFIX-z-rule",
            ),
            successor("docs/adr/FIX-d-rule.md", "🟢 accepted", "`x`", "FIX-a-rule"),
        ])
    };
    // The predecessors the shell reads, each once; FIX-z-rule stands below the field.
    assert_eq!(
        superseded(&record),
        [
            b"docs/adr/FIX-a-rule.md".to_vec(),
            b"docs/adr/FIX-b-rule.md".to_vec()
        ]
    );
    for adr in &record.adrs[..2] {
        record.superseded.insert(adr.path.clone(), adr.text.clone());
    }
    let drops = "\nPaths a proposed ADR drops from the Applies to of an ADR it supersedes; judge each \
                 drop:\n  \
                 - src/b.rs — in the Applies to of FIX-a-rule, not of its successor FIX-c-rule\n  \
                 - tools/ — in the Applies to of FIX-a-rule, not of its successor FIX-c-rule\n  \
                 - a — in the Applies to of FIX-b-rule, not of its successor FIX-c-rule\n";
    let nothing =
        "Binding ADRs sensor: nothing to compare — no base given and no main to compare with.\n";
    assert_eq!(
        plain(false, &Listing::Nothing, &record),
        format!("{nothing}{drops}")
    );
    // The drops stand before what --sections prints.
    let report = plain(true, &changed(&["zzz"]), &record);
    assert!(
        report.contains(&format!(
            "{drops}\nEvery other ADR in force names paths alone"
        )),
        "{report}"
    );
    // Without the index, FIX is no category, and the field cites nothing.
    record.index.clear();
    assert!(superseded(&record).is_empty());
    assert_eq!(plain(false, &Listing::Nothing, &record), nothing);
}

/// An ADR of the working tree whose name `xargs` may split or stop at is not decided, since the
/// bash lists the successors through it; one at a head is.
#[test]
fn a_name_xargs_reads_otherwise_is_not_decided_in_the_working_tree() {
    for name in [
        "FIX-a b.md",
        "FIX-a\tb.md",
        "FIX-it's.md",
        "FIX-a\"b.md",
        "FIX-a\\b.md",
    ] {
        let mut record = record(vec![adr(
            &format!("docs/adr/{name}"),
            "🟢 accepted",
            "",
            "",
        )]);
        assert!(refuse_split_names(&record).is_ok(), "{name}");
        record.worktree = true;
        let refusal = refuse_split_names(&record).expect_err(name);
        assert_eq!(refusal.reason, "name");
    }
    // GNU xargs splits at no other space, such as a carriage return.
    for name in ["FIX-a-b.md", "FIX-a\rb.md", "FIX-a\x0bb.md"] {
        let mut record = record(vec![adr(
            &format!("docs/adr/{name}"),
            "🟢 accepted",
            "",
            "",
        )]);
        record.worktree = true;
        assert!(refuse_split_names(&record).is_ok(), "{name:?}");
    }
}

/// `--sections` prints an *Applies to* where a word stands outside its code spans
/// and the commas, `and`, and `or` of a list: a list joined by `or`, or a path with a space, is
/// none, and a wrapped field whose first line ends in `and` holds no word there.
#[test]
fn prose_holds_a_word_outside_the_code_spans() {
    assert!(!has_prose(b"`a/`, `b`, and `c` or `d`"));
    assert!(!has_prose(b"`pull request`"));
    assert!(!has_prose(b"`src/a.rs`, `src/b.rs`, and"));
    assert!(!has_prose(b""));
    assert!(has_prose(b"the code under `src/`"));
    assert!(has_prose(b"`a`; `b`"));
    assert!(has_prose(b"`a`, `b"));
    assert!(has_prose(b"`a`\r"));
    let record = record(vec![
        adr(
            "docs/adr/FIX-a-rule.md",
            "🟢 accepted",
            "`src/a.rs`, `src/b.rs`, and\n  the `plan-feature` skill",
            "",
        ),
        adr("docs/adr/FIX-b-rule.md", "🟢 accepted", "`a` or `b c`", ""),
        adr("docs/adr/FIX-c-rule.md", "🟡 proposed", "every ADR", ""),
    ]);
    let named = Listing::Named(vec![b"zzz".to_vec()]);
    let report = plain(true, &named, &record);
    let rows: Vec<&str> = report.lines().filter(|l| l.starts_with("  - ")).collect();
    assert_eq!(rows, ["  - FIX-c-rule: every ADR"]);
}

/// A successor `git grep` does not read, a symbolic link at a commit, drops nothing; and a
/// predecessor the shell did not read is refused, never read as empty.
#[test]
fn an_unsearched_successor_drops_nothing_and_an_unread_predecessor_is_refused() {
    let index = b"# ADRs\n\n## Categories\n\n- **FIX** \xe2\x80\x94 fixtures.\n".to_vec();
    let mut link = successor("docs/adr/FIX-l-rule.md", "🟡 proposed", "`x`", "FIX-a-rule");
    link.searched = false;
    let predecessor = adr("docs/adr/FIX-a-rule.md", "🟢 accepted", "`y`", "");
    let mut record = Record {
        index,
        ..record(vec![predecessor, link])
    };
    assert!(superseded(&record).is_empty());
    let nothing =
        "Binding ADRs sensor: nothing to compare — no base given and no main to compare with.\n";
    assert_eq!(plain(false, &Listing::Nothing, &record), nothing);
    record.adrs[1].searched = true;
    let refusal = report(Form::Default, &Listing::Nothing, &record, &Diffs::new())
        .expect_err("the predecessor is not read");
    assert_eq!(refusal.reason, "file");
}

/// `--compact` prints what `--sections` prints but an ADR listed, as its `=== <ID> ===` line, its
/// `We will` sentence on one line, and a line per numbered clause and bold bullet; an ADR of prose
/// as its title; and a last line that names `--adr`.
/// Verifies: API-binding-adrs-prints-compact
#[test]
fn compact_prints_the_decision_and_its_headings_and_the_titles_of_prose() {
    let body = "## Decision\n\nWe will have `a.b. c` print\nthe line. More.\n\n\
                1. **The option `--x`.** It takes.\n   - **indented:** no\n\
                2. **What it keeps:** all.\n\n**Out of scope:**\n\n- **a bullet** that binds\n\n\
                ## Enforcement\n\nA sensor.\n";
    let mut record = record(vec![
        adr("docs/adr/FIX-a-b.md", "🟢 accepted", "`README.md`", body),
        adr("docs/adr/FIX-c-d.md", "🟡 proposed", "every ADR", ""),
        adr("docs/adr/FIX-e-f.md", "🟢 accepted", "`tools/`", ""),
        adr(
            "docs/adr/FIX-g-h.md",
            "🟢 accepted",
            "`x`",
            "## Decision\n\nWe will not.\n",
        ),
    ]);
    record.adrs[1].text = b"# FIX-c-d: the title: of prose\n\n- **Status:** \xf0\x9f\x9f\xa1 \
        proposed\n- **Applies to:** every ADR\n"
        .to_vec();
    let listing = Listing::Named(vec![b"README.md".to_vec(), b"x".to_vec()]);
    let sections = plain(true, &listing, &record);
    let first = sections.lines().take(5).collect::<Vec<_>>().join("\n");
    assert_eq!(
        formed(Form::Compact, &listing, &record),
        format!(
            "{first}\n  - FIX-c-d: the title: of prose\n\n\
             === FIX-a-b ===\nWe will have `a.b. c` print the line.\n  §1 The option `--x`\n  \
             §2 What it keeps\n  - a bullet\n\n=== FIX-g-h ===\nWe will not.\n\n\
             Read an ADR's header, Decision, and Enforcement with: nuc sense binding-adrs --adr \
             <ID>\n"
        )
    );
    assert!(
        first.ends_with("match the prose against the work:"),
        "{first}"
    );
}

/// `--compact` keeps the first line and the drops of `--sections`, where no path is named too.
/// Verifies: API-binding-adrs-prints-compact
#[test]
fn compact_keeps_the_first_line_and_what_stands_before_the_adrs() {
    let record = record(vec![adr(
        "docs/adr/FIX-c-d.md",
        "🟢 accepted",
        "every ADR",
        "",
    )]);
    for listing in [Listing::Nothing, changed(&[])] {
        let sections = plain(true, &listing, &record);
        let compact = formed(Form::Compact, &listing, &record);
        let kept = sections.trim_end_matches("  - FIX-c-d: every ADR\n");
        assert_eq!(
            compact,
            format!(
                "{kept}  - FIX-c-d: T\n\nRead an ADR's header, Decision, and Enforcement with: \
                 nuc sense binding-adrs --adr <ID>\n"
            )
        );
    }
}

/// `--compact` with `--sections` is refused, and `--adr` beside any other argument; `--adr` alone
/// reads its IDs in the order named.
/// Verifies: API-binding-adrs-prints-compact
#[test]
fn compact_and_adr_parse_as_the_adr_decides() {
    let compact = parse(&["--compact", "--path", "a"]).unwrap();
    assert_eq!(compact.form, Form::Compact);
    assert_eq!(
        parse(&["--compact", "main", "work"]).unwrap().form,
        Form::Compact
    );
    assert_eq!(parse(&["--compact", "--sections"]), None);
    assert_eq!(parse(&["--sections", "--path", "a", "--compact"]), None);
    assert_eq!(
        parse(&["--adr", "B-x", "--adr", "A-y"]).unwrap().adrs,
        ["B-x", "A-y"]
    );
    for refused in [
        &["--adr"][..],
        &["--adr", ""],
        &["--adr", "--path"],
        &["--adr", "A-y", "--path", "a"],
        &["--path", "a", "--adr", "A-y"],
        &["--adr", "A-y", "--compact"],
        &["--adr", "A-y", "--sections"],
        &["--adr", "A-y", "main"],
        &["--adr", "A-y", "main", "work"],
    ] {
        assert_eq!(parse(refused), None, "{refused:?}");
    }
}

/// `--adr` prints of each ADR named what `--sections` prints of an ADR listed, in the order named.
/// Verifies: API-binding-adrs-prints-compact
#[test]
fn adr_prints_the_sections_of_each_named_in_order() {
    let a = adr(
        "docs/adr/FIX-a-b.md",
        "⚪ superseded",
        "`x`",
        "## Decision\n\nA.\n",
    );
    let c = adr(
        "docs/adr/FIX-c-d.md",
        "🟢 accepted",
        "prose",
        "## Enforcement\n\nC.\n",
    );
    let out = String::from_utf8(named_sections(&[c, a])).unwrap();
    let c_at = out
        .find("=== FIX-c-d (docs/adr/FIX-c-d.md): the header")
        .unwrap();
    let a_at = out
        .find("=== FIX-a-b (docs/adr/FIX-a-b.md): the header")
        .unwrap();
    assert!(c_at < a_at, "{out}");
    assert!(out.contains("## Decision\n\nA.\n"), "{out}");
}
