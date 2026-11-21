// SPDX-License-Identifier: MIT OR Apache-2.0
use super::findings;

/// One finding of the program's report, with these places.
fn reported(audit: &str, places: &str) -> String {
    format!(
        r#"[{{"ident":"{audit}","desc":"unpinned action reference","url":"https://docs.zizmor.sh/audits/#{audit}","locations":[{places}]}}]"#
    )
}

/// A place of a finding: its kind, its file, its row counted from 0, and
/// what the program notes at it.
fn place(kind: &str, file: &str, row: u32, noted: &str) -> String {
    format!(
        r#"{{"symbolic":{{"key":{{"Local":{{"verbatim_path":"{file}"}}}},"annotation":"{noted}","kind":"{kind}"}},"concrete":{{"location":{{"start_point":{{"row":{row},"column":8}}}}}}}}"#
    )
}

/// A finding of the program is placed at its primary place, under the
/// program's own code, with where to read of it as the fix.
///
/// Scenario: a report of one finding with three places, of which the second
/// is the primary one, on the row that the program counts as 9.
///
/// Expected behavior:
/// - the one finding is exactly the line below: the code `zizmor::` and the
///   audit, the primary place's file, line 10, what the audit says and what
///   the program notes there, and the page of the audit in the fix.
#[test]
fn a_finding_is_placed_at_its_primary_place_under_the_program_s_own_code() {
    let places = [
        place("Hidden", ".github/workflows/ci.yml", 4, "this step"),
        place(
            "Primary",
            ".github/workflows/ci.yml",
            9,
            "action is not pinned to a hash",
        ),
        place("Related", ".github/workflows/ci.yml", 2, "this job"),
    ]
    .join(",");

    let found: Vec<String> = findings(&reported("unpinned-uses", &places))
        .expect("the report reads")
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[zizmor::unpinned-uses] .github/workflows/ci.yml:10: Unpinned action reference: action is not pinned to a hash. — fix: Mend the workflow as https://docs.zizmor.sh/audits/#unpinned-uses says. No comment and no file of the tree switches this finding off."
        ]
    );
}

/// A finding with no primary place is at its first, and one with nothing
/// noted says what its audit says alone.
///
/// Scenario: a report of one finding with two places, neither of them
/// primary, the first on the row counted as 0 with nothing noted.
///
/// Expected behavior:
/// - the finding is at line 1 of the first place's file;
/// - its message is what the audit says, with no colon after it.
#[test]
fn a_finding_with_no_primary_place_is_at_its_first() {
    let places = [
        place("Related", ".github/dependabot.yml", 0, ""),
        place("Hidden", ".github/workflows/ci.yml", 7, "this step"),
    ]
    .join(",");

    let found = findings(&reported("dependabot-cooldown", &places)).expect("the report reads");

    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].path.as_str(), found[0].line),
        (".github/dependabot.yml", 1)
    );
    assert_eq!(found[0].message, "Unpinned action reference.");
}

/// A report with no finding is clean, and the findings of a report come by
/// file and line.
///
/// Scenario: an empty list; then a report of two findings, the later file
/// first.
///
/// Expected behavior:
/// - the empty list gives no finding;
/// - the two findings come with the earlier file first.
#[test]
fn a_report_with_no_finding_is_clean_and_findings_come_by_file_and_line() {
    let two = format!(
        "[{},{}]",
        reported(
            "unpinned-uses",
            &place("Primary", ".github/workflows/rules.yml", 3, "x")
        )
        .trim_matches(['[', ']']),
        reported(
            "unpinned-uses",
            &place("Primary", ".github/workflows/ci.yml", 8, "x")
        )
        .trim_matches(['[', ']']),
    );

    assert_eq!(findings("[]"), Ok(Vec::new()));
    let paths: Vec<(String, u32)> = findings(&two)
        .expect("the report reads")
        .into_iter()
        .map(|finding| (finding.path, finding.line))
        .collect();
    assert_eq!(
        paths,
        [
            (".github/workflows/ci.yml".to_owned(), 9),
            (".github/workflows/rules.yml".to_owned(), 4)
        ]
    );
}

/// A text that is not the program's report is refused whole, with what it
/// lacks.
///
/// Scenario: in turn, an empty text; an object; a finding with no audit; a
/// finding with no place; a finding whose place names no file of the tree;
/// and a finding whose place names no line.
///
/// Expected behavior:
/// - the empty text is refused as no JSON;
/// - each of the others is refused in the sentence beside it, which names
///   what is missing.
#[test]
fn a_text_that_is_not_the_program_s_report_is_refused_with_what_it_lacks() {
    assert!(findings("").is_err_and(|why| why.starts_with("It is not JSON: ")));
    let no_file = r#"{"symbolic":{"key":{"Remote":{}},"kind":"Primary"},"concrete":{"location":{"start_point":{"row":1}}}}"#;
    let no_line = r#"{"symbolic":{"key":{"Local":{"verbatim_path":"a.yml"}},"kind":"Primary"},"concrete":{}}"#;
    for (report, lacks) in [
        ("{}".to_owned(), "It is no list of findings."),
        (
            r#"[{"desc":"x","url":"y","locations":[]}]"#.to_owned(),
            "A finding states no `ident`.",
        ),
        (
            reported("unpinned-uses", ""),
            "The finding `unpinned-uses` names no place.",
        ),
        (
            reported("unpinned-uses", no_file),
            "The finding `unpinned-uses` names no file of the tree.",
        ),
        (
            reported("unpinned-uses", no_line),
            "The finding `unpinned-uses` names no line.",
        ),
    ] {
        assert_eq!(findings(&report), Err(lacks.to_owned()), "{report}");
    }
}
